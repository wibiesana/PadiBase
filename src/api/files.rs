use axum::{
    body::Body,
    extract::{Multipart, Path, State},
    http::{header, HeaderName, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use mime_guess::from_path;
use serde_json::json;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use tokio_util::io::ReaderStream;
use uuid::Uuid;

use crate::core::app::AppState;
use crate::core::auth::{
    authenticate_with_query_token, evaluate_rule_expression, require_admin, Claims,
};
use crate::core::db::get_system_settings;
use crate::core::env::Env;
use crate::core::storage_s3::S3Client;

type ApiError = (StatusCode, Json<serde_json::Value>);

/// Maximum size of a single uploaded file (`MAX_UPLOAD_MB`, default 50 MiB).
pub fn max_file_bytes() -> usize {
    Env::get_int("MAX_UPLOAD_MB", 50).max(1) as usize * 1024 * 1024
}

fn err(status: StatusCode, msg: impl Into<String>) -> ApiError {
    (
        status,
        Json(json!({ "code": status.as_u16(), "message": msg.into() })),
    )
}

fn internal(context: &str, e: impl std::fmt::Display) -> ApiError {
    tracing::error!("{}: {}", context, e);
    err(StatusCode::INTERNAL_SERVER_ERROR, format!("{}.", context))
}

const MAX_STORAGE_PATH_DEPTH: usize = 16;

/// A path segment may only contain `[A-Za-z0-9._-]`, never starts with `.`, and has no `..`.
/// This rejects separators, drive letters (`C:`), NUL bytes and every traversal trick.
pub(crate) fn is_safe_segment(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 255
        && !s.starts_with('.')
        && !s.contains("..")
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
}

/// Validates a relative storage path such as `chapter-1/page_01.jpg`.
/// Allows a single optional leading `/`, rejects trailing slashes, backslashes,
/// empty segments (`//`), depths above `MAX_STORAGE_PATH_DEPTH`, and any unsafe segment.
pub(crate) fn parse_safe_relative_path(raw: &str) -> Result<Vec<String>, ApiError> {
    let trimmed = raw.strip_prefix('/').unwrap_or(raw);
    if trimmed.is_empty() || trimmed.ends_with('/') || trimmed.contains('\\') {
        return Err(invalid_path());
    }
    let segments: Vec<String> = trimmed.split('/').map(String::from).collect();
    if segments.is_empty() || segments.len() > MAX_STORAGE_PATH_DEPTH {
        return Err(invalid_path());
    }
    if !segments.iter().all(|s| is_safe_segment(s)) {
        return Err(invalid_path());
    }
    Ok(segments)
}

/// Validates an optional folder prefix query parameter (`?folder=chapter-1`).
/// Empty or omitted values map to the bucket root (`Ok(vec![])`).
pub(crate) fn parse_optional_folder(raw: Option<&str>) -> Result<Vec<String>, ApiError> {
    let Some(s) = raw else {
        return Ok(Vec::new());
    };
    let trimmed = s.trim().trim_matches('/');
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    parse_safe_relative_path(trimmed)
}

fn join_path_segments(base: &std::path::Path, segments: &[String]) -> std::path::PathBuf {
    let mut path = base.to_path_buf();
    for seg in segments {
        path.push(seg);
    }
    path
}

async fn read_field_bytes(
    field: &mut axum::extract::multipart::Field<'_>,
    max_bytes: usize,
) -> Result<Vec<u8>, ApiError> {
    let mut buf = Vec::new();
    while let Some(chunk) = field
        .chunk()
        .await
        .map_err(|e| internal("Failed to read uploaded stream", e))?
    {
        if buf.len().saturating_add(chunk.len()) > max_bytes {
            return Err(err(
                StatusCode::PAYLOAD_TOO_LARGE,
                format!("File exceeds the maximum size of {} MB.", max_bytes / 1024 / 1024),
            ));
        }
        buf.extend_from_slice(&chunk);
    }
    Ok(buf)
}

fn build_file_response(
    body: Body,
    filename: &str,
    is_download: bool,
    is_public: bool,
) -> Result<Response, ApiError> {
    let guessed = from_path(filename).first_or_octet_stream();
    let active = is_active_content(guessed.as_ref());
    let content_type = if active {
        "application/octet-stream".to_string()
    } else {
        guessed.to_string()
    };
    let disposition = if is_download || active {
        format!("attachment; filename=\"{}\"", filename)
    } else {
        format!("inline; filename=\"{}\"", filename)
    };
    let cache_control = if is_public {
        HeaderValue::from_static("public, max-age=3600, stale-while-revalidate=86400")
    } else {
        HeaderValue::from_static("private, no-store")
    };

    Response::builder()
        .header(
            header::CONTENT_TYPE,
            HeaderValue::from_str(&content_type)
                .unwrap_or(HeaderValue::from_static("application/octet-stream")),
        )
        .header(
            header::CONTENT_DISPOSITION,
            HeaderValue::from_str(&disposition).unwrap_or(HeaderValue::from_static("attachment")),
        )
        .header(header::CACHE_CONTROL, cache_control)
        .header(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"))
        .header(
            HeaderName::from_static("content-security-policy"),
            HeaderValue::from_static("default-src 'none'; sandbox"),
        )
        .body(body)
        .map_err(|e| internal("Failed to build response", e))
}

async fn stream_field_to_file(
    field: &mut axum::extract::multipart::Field<'_>,
    dest: &std::path::Path,
    max_bytes: usize,
) -> Result<usize, ApiError> {
    let tmp_name = format!(
        ".tmp_{}_{}",
        Uuid::new_v4().simple(),
        dest.file_name().and_then(|n| n.to_str()).unwrap_or("upload")
    );
    let tmp_path = dest.with_file_name(tmp_name);
    let mut file = File::create(&tmp_path)
        .await
        .map_err(|e| internal("Failed to create upload file", e))?;

    let mut total: usize = 0;
    loop {
        match field.chunk().await {
            Ok(Some(chunk)) => {
                total = total.saturating_add(chunk.len());
                if total > max_bytes {
                    drop(file);
                    let _ = tokio::fs::remove_file(&tmp_path).await;
                    return Err(err(
                        StatusCode::PAYLOAD_TOO_LARGE,
                        format!("File exceeds the maximum size of {} MB.", max_bytes / 1024 / 1024),
                    ));
                }
                if let Err(e) = file.write_all(&chunk).await {
                    drop(file);
                    let _ = tokio::fs::remove_file(&tmp_path).await;
                    return Err(internal("Failed to write upload file", e));
                }
            }
            Ok(None) => break,
            Err(e) => {
                drop(file);
                let _ = tokio::fs::remove_file(&tmp_path).await;
                return Err(err(
                    StatusCode::BAD_REQUEST,
                    format!("Failed to read file bytes: {}", e),
                ));
            }
        }
    }

    if let Err(e) = file.flush().await {
        drop(file);
        let _ = tokio::fs::remove_file(&tmp_path).await;
        return Err(internal("Failed to flush upload file", e));
    }
    drop(file);

    if let Err(e) = tokio::fs::rename(&tmp_path, dest).await {
        let _ = tokio::fs::remove_file(&tmp_path).await;
        return Err(internal("Failed to save file", e));
    }

    record_uploaded_bytes(total as u64);
    Ok(total)
}

fn invalid_path() -> ApiError {
    err(StatusCode::BAD_REQUEST, "Invalid file path.")
}

static STORAGE_QUOTA_CACHE: std::sync::LazyLock<
    std::sync::Mutex<Option<(std::path::PathBuf, u64, std::time::Instant)>>,
> = std::sync::LazyLock::new(|| std::sync::Mutex::new(None));
const STORAGE_QUOTA_CACHE_TTL: std::time::Duration = std::time::Duration::from_secs(10);

pub(crate) fn record_uploaded_bytes(bytes: u64) {
    if bytes == 0 {
        return;
    }
    if let Ok(mut guard) = STORAGE_QUOTA_CACHE.lock() {
        if let Some((_, ref mut used, _)) = *guard {
            *used = used.saturating_add(bytes);
        }
    }
}

/// Optional total-storage quota for the local driver (`STORAGE_MAX_TOTAL_MB`, 0 = unlimited).
/// Protects the disk from being filled by (self-registered) authenticated users.
/// Cached briefly in RAM (10s TTL) to avoid recursively walking `storage/` on every upload.
pub(crate) async fn enforce_storage_quota(state: &AppState) -> Result<(), ApiError> {
    let limit_mb = Env::get_int("STORAGE_MAX_TOTAL_MB", 0);
    if limit_mb <= 0 {
        return Ok(());
    }
    let limit = limit_mb as u64 * 1024 * 1024;
    let root = state.storage_dir.clone();

    let cached_used = STORAGE_QUOTA_CACHE
        .lock()
        .ok()
        .and_then(|guard| {
            guard.as_ref().and_then(|(cached_root, used, at)| {
                if cached_root == &root && at.elapsed() < STORAGE_QUOTA_CACHE_TTL {
                    Some(*used)
                } else {
                    None
                }
            })
        });

    let used = match cached_used {
        Some(u) => u,
        None => {
            let walk_root = root.clone();
            let computed = tokio::task::spawn_blocking(move || {
                fn walk(dir: &std::path::Path, acc: &mut u64) {
                    if let Ok(rd) = std::fs::read_dir(dir) {
                        for e in rd.flatten() {
                            if let Ok(ft) = e.file_type() {
                                if ft.is_dir() {
                                    walk(&e.path(), acc);
                                } else if ft.is_file() {
                                    *acc += e.metadata().map(|m| m.len()).unwrap_or(0);
                                }
                            }
                        }
                    }
                }
                let mut total = 0u64;
                walk(&walk_root, &mut total);
                total
            })
            .await
            .unwrap_or(0);

            if let Ok(mut guard) = STORAGE_QUOTA_CACHE.lock() {
                *guard = Some((root, computed, std::time::Instant::now()));
            }
            computed
        }
    };

    if used >= limit {
        return Err(err(
            StatusCode::INSUFFICIENT_STORAGE,
            "Storage quota exceeded.",
        ));
    }
    Ok(())
}

/// Generate a safe, unique filename preventing directory traversal
pub fn sanitize_filename(original: &str) -> String {
    let clean_name = std::path::Path::new(original)
        .file_name()
        .and_then(|f| f.to_str())
        .unwrap_or("file");

    let mut filtered: String = clean_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();

    // Keep names short (the tail keeps the extension) and never hidden / dot-only
    if filtered.len() > 100 {
        filtered = filtered[filtered.len() - 100..].to_string();
    }
    let filtered = filtered.trim_start_matches('.').to_string();

    let prefix = &Uuid::new_v4().simple().to_string()[..8];
    if filtered.is_empty() {
        format!("{}_attachment", prefix)
    } else {
        format!("{}_{}", prefix, filtered)
    }
}

/// Content types a browser would execute / render with scripting enabled.
fn is_active_content(mime: &str) -> bool {
    let m = mime.to_ascii_lowercase();
    m.contains("html")
        || m.contains("svg")
        || m.contains("xml")
        || m.contains("javascript")
        || m.contains("ecmascript")
}

/// Evaluates per-bucket storage access rules from system settings (`storage_rules[bucket][action]`).
/// Returns `Ok(true)` if the action is publicly accessible, `Ok(false)` if authorized via token/admin.
async fn check_storage_rule(
    state: &AppState,
    bucket: &str,
    action: &str,
    auth: Option<&Claims>,
) -> Result<bool, ApiError> {
    let settings = get_system_settings(&state.db)
        .await
        .unwrap_or_else(|_| json!({}));

    let bucket_lower = bucket.trim().to_ascii_lowercase();
    let configured_rule = settings
        .get("storage_rules")
        .and_then(|r| r.as_object())
        .and_then(|obj| {
            obj.iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(&bucket_lower))
                .map(|(_, v)| v)
        })
        .and_then(|b| b.get(action))
        .and_then(|v| v.as_str())
        .map(str::trim);

    let default_rule = if action == "view" {
        "public"
    } else {
        "@request.auth.id != \"\""
    };

    let rule = match configured_rule {
        Some(r) if !r.is_empty() => r,
        _ => default_rule,
    };

    if rule.eq_ignore_ascii_case("public")
        || rule == "*"
        || rule.eq_ignore_ascii_case("anyone")
        || rule.eq_ignore_ascii_case("allow_all")
    {
        return Ok(true);
    }

    if let Some(c) = auth {
        if c.is_admin() {
            return Ok(false);
        }
    }

    if rule.eq_ignore_ascii_case("admin") || rule.eq_ignore_ascii_case("locked") {
        return Err(err(
            StatusCode::FORBIDDEN,
            "Only administrators are allowed for this storage action.",
        ));
    }

    let claims = auth.ok_or_else(|| {
        err(
            StatusCode::UNAUTHORIZED,
            "Authentication required for this storage action.",
        )
    })?;

    if !evaluate_rule_expression(rule, Some(claims), None) {
        return Err(err(
            StatusCode::FORBIDDEN,
            "Access denied by bucket storage rule.",
        ));
    }

    Ok(false)
}

#[derive(Debug, Default, serde::Deserialize)]
pub struct StorageUploadQuery {
    pub folder: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
pub struct StorageListQuery {
    pub collection: Option<String>,
    pub bucket: Option<String>,
    pub folder: Option<String>,
    pub search: Option<String>,
    #[serde(rename = "type")]
    pub file_type: Option<String>,
    pub page: Option<usize>,
    pub limit: Option<usize>,
}

fn matches_type_filter(mime: &str, filter: &str) -> bool {
    let m = mime.to_lowercase();
    match filter {
        "image" => m.starts_with("image/"),
        "pdf" => m.contains("pdf") || m.contains("document"),
        "media" => m.starts_with("video/") || m.starts_with("audio/"),
        "other" => {
            !m.starts_with("image/")
                && !m.contains("pdf")
                && !m.contains("document")
                && !m.starts_with("video/")
                && !m.starts_with("audio/")
        }
        _ => true,
    }
}

/// Upload one or more standalone files directly into a storage bucket (`POST /api/storage/{bucket}`),
/// optionally nested inside a subfolder (`?folder=sub/path`).
/// Returns the public/relative URL and key so the client can store the link in any table column.
pub async fn upload_to_bucket(
    State(state): State<AppState>,
    Path(bucket): Path<String>,
    axum::extract::Query(query): axum::extract::Query<StorageUploadQuery>,
    headers: axum::http::HeaderMap,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, ApiError> {
    let bucket = bucket.trim().to_ascii_lowercase();
    if !is_safe_segment(&bucket) {
        return Err(invalid_path());
    }
    let folder_segments = parse_optional_folder(query.folder.as_deref())?;
    let folder_prefix = folder_segments.join("/");

    let auth = authenticate_with_query_token(&state, &headers, None).await?;
    check_storage_rule(&state, &bucket, "upload", auth.as_ref()).await?;

    let s3_client = S3Client::from_env();
    let bucket_dir = state.storage_dir.join(&bucket);
    let target_dir = join_path_segments(&bucket_dir, &folder_segments);
    if s3_client.is_none() {
        enforce_storage_quota(&state).await?;
        tokio::fs::create_dir_all(&target_dir)
            .await
            .map_err(|e| internal("Failed to create storage bucket directory", e))?;
    }

    let max_bytes = max_file_bytes();
    let mut uploaded_files = Vec::new();

    while let Some(mut field) = multipart
        .next_field()
        .await
        .map_err(|e| err(StatusCode::BAD_REQUEST, format!("Invalid multipart body: {}", e)))?
    {
        let field_name = field.name().unwrap_or("file").to_string();
        let file_name = field.file_name().map(String::from);

        if let Some(orig_name) = file_name {
            if orig_name.trim().is_empty() {
                continue;
            }
            let safe_name = sanitize_filename(&orig_name);
            let rel_path = if folder_prefix.is_empty() {
                safe_name.clone()
            } else {
                format!("{}/{}", folder_prefix, safe_name)
            };
            let key = format!("{}/{}", bucket, rel_path);
            let mime = from_path(&safe_name).first_or_octet_stream().to_string();

            let size = if let Some(ref s3) = s3_client {
                let bytes = read_field_bytes(&mut field, max_bytes).await?;
                let sz = bytes.len();
                let s3_mime = if is_active_content(&mime) {
                    "application/octet-stream"
                } else {
                    mime.as_str()
                };
                s3.put_object(&key, &bytes, s3_mime)
                    .await
                    .map_err(|e| internal("Failed to upload file to S3", e))?;
                sz
            } else {
                let dest = target_dir.join(&safe_name);
                stream_field_to_file(&mut field, &dest, max_bytes).await?
            };

            let file_url = format!("/api/storage/{}/{}", bucket, rel_path);

            uploaded_files.push(json!({
                "field": field_name,
                "bucket": bucket,
                "folder": folder_prefix,
                "filename": safe_name,
                "original_name": orig_name,
                "key": key,
                "path": file_url,
                "url": file_url,
                "size": size,
                "mime": mime,
            }));
        }
    }

    if uploaded_files.is_empty() {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "No files provided in multipart request.",
        ));
    }

    let primary = uploaded_files[0].clone();

    Ok((
        StatusCode::OK,
        Json(json!({
            "message": "File(s) uploaded to storage successfully.",
            "bucket": bucket,
            "folder": folder_prefix,
            "filename": primary["filename"],
            "original_name": primary["original_name"],
            "key": primary["key"],
            "path": primary["path"],
            "url": primary["url"],
            "size": primary["size"],
            "mime": primary["mime"],
            "uploaded": uploaded_files,
        })),
    ))
}

/// Download / serve a standalone file from a storage bucket (`GET /api/storage/{bucket}/{*path}`)
pub async fn get_storage_file(
    State(state): State<AppState>,
    Path((bucket, raw_path)): Path<(String, String)>,
    axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String, String>>,
    headers: axum::http::HeaderMap,
) -> Result<Response, ApiError> {
    let bucket = bucket.trim().to_ascii_lowercase();
    if !is_safe_segment(&bucket) {
        return Err(invalid_path());
    }
    let segments = parse_safe_relative_path(&raw_path)?;
    let rel_path = segments.join("/");
    let leaf_filename = segments.last().map(String::as_str).unwrap_or("file");

    let auth =
        authenticate_with_query_token(&state, &headers, query.get("token").map(String::as_str))
            .await?;
    let is_public = check_storage_rule(&state, &bucket, "view", auth.as_ref()).await?;

    let is_download = query
        .get("download")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);

    if let Some(s3) = S3Client::from_env() {
        let key = format!("{}/{}", bucket, rel_path);
        let obj = s3
            .get_object_stream(&key)
            .await
            .map_err(|e| internal("Failed to fetch storage file from S3", e))?;
        let Some((body, _, _)) = obj else {
            return Err(err(StatusCode::NOT_FOUND, "File not found."));
        };
        return build_file_response(body, leaf_filename, is_download, is_public);
    }

    let file_path = join_path_segments(&state.storage_dir.join(&bucket), &segments);

    let canonical = tokio::fs::canonicalize(&file_path)
        .await
        .map_err(|_| err(StatusCode::NOT_FOUND, "File not found."))?;
    let storage_root = tokio::fs::canonicalize(&state.storage_dir)
        .await
        .map_err(|e| internal("Storage directory unavailable", e))?;
    if !canonical.starts_with(&storage_root) || !canonical.is_file() {
        return Err(err(StatusCode::NOT_FOUND, "File not found."));
    }

    let file = File::open(&canonical)
        .await
        .map_err(|e| internal("Failed to open file", e))?;

    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);

    build_file_response(body, leaf_filename, is_download, is_public)
}

/// Delete a standalone file from a storage bucket (`DELETE /api/storage/{bucket}/{*path}`)
pub async fn delete_storage_file(
    State(state): State<AppState>,
    Path((bucket, raw_path)): Path<(String, String)>,
    headers: axum::http::HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    let bucket = bucket.trim().to_ascii_lowercase();
    if !is_safe_segment(&bucket) {
        return Err(invalid_path());
    }
    let segments = parse_safe_relative_path(&raw_path)?;
    let rel_path = segments.join("/");

    let auth = authenticate_with_query_token(&state, &headers, None).await?;
    check_storage_rule(&state, &bucket, "delete", auth.as_ref()).await?;

    if let Some(s3) = S3Client::from_env() {
        let key = format!("{}/{}", bucket, rel_path);
        s3.delete_object(&key)
            .await
            .map_err(|e| internal("Failed to delete storage file from S3", e))?;
    } else {
        let file_path = join_path_segments(&state.storage_dir.join(&bucket), &segments);
        if tokio::fs::try_exists(&file_path).await.unwrap_or(false) {
            let storage_root = tokio::fs::canonicalize(&state.storage_dir)
                .await
                .map_err(|e| internal("Storage directory unavailable", e))?;
            let canonical = tokio::fs::canonicalize(&file_path)
                .await
                .map_err(|_| err(StatusCode::NOT_FOUND, "File not found."))?;
            if !canonical.starts_with(&storage_root) || !canonical.is_file() {
                return Err(err(StatusCode::FORBIDDEN, "Invalid storage file path."));
            }
            tokio::fs::remove_file(&canonical)
                .await
                .map_err(|e| internal("Failed to delete storage file", e))?;
        }
    }

    Ok(Json(json!({
        "success": true,
        "message": format!("File '{}' deleted from bucket '{}' successfully.", rel_path, bucket)
    })))
}

#[derive(serde::Deserialize)]
pub struct CreateBucketPayload {
    pub name: Option<String>,
    pub bucket: Option<String>,
}

/// Create a new storage bucket directory (`POST /api/storage/buckets`)
pub async fn create_bucket(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    axum::extract::Json(payload): axum::extract::Json<CreateBucketPayload>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&state, &headers).await?;

    let bucket_name = payload.name.or(payload.bucket).unwrap_or_default().trim().to_lowercase();
    if bucket_name.is_empty() {
        return Err(err(StatusCode::BAD_REQUEST, "Bucket name is required."));
    }

    if !is_safe_segment(&bucket_name) {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "Invalid bucket name. Use lowercase letters, numbers, dashes, or underscores.",
        ));
    }

    if let Some(s3) = S3Client::from_env() {
        s3.put_object(&format!("{}/.keep", bucket_name), &[], "application/octet-stream")
            .await
            .map_err(|e| internal("Failed to create S3 bucket prefix", e))?;
        return Ok((
            StatusCode::CREATED,
            Json(json!({
                "success": true,
                "message": format!("Bucket '{}' created in S3 successfully.", bucket_name),
                "bucket": bucket_name
            })),
        ));
    }

    let bucket_dir = state.storage_dir.join(&bucket_name);
    if tokio::fs::try_exists(&bucket_dir).await.unwrap_or(false) {
        return Err(err(StatusCode::CONFLICT, format!("Bucket '{}' already exists.", bucket_name)));
    }

    tokio::fs::create_dir_all(&bucket_dir)
        .await
        .map_err(|e| internal("Failed to create storage bucket directory", e))?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "success": true,
            "message": format!("Bucket '{}' created successfully.", bucket_name),
            "bucket": bucket_name
        })),
    ))
}

/// Create bucket by path parameter (`POST /api/storage/buckets/{bucket}`)
pub async fn create_bucket_by_path(
    state: State<AppState>,
    headers: axum::http::HeaderMap,
    Path(bucket): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    create_bucket(
        state,
        headers,
        Json(CreateBucketPayload {
            name: Some(bucket),
            bucket: None,
        }),
    )
    .await
}

/// Delete an entire storage bucket directory (`DELETE /api/storage/buckets/{bucket}`)
pub async fn delete_bucket(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path(bucket): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&state, &headers).await?;

    let bucket = bucket.trim().to_lowercase();
    if !is_safe_segment(&bucket) {
        return Err(err(StatusCode::BAD_REQUEST, "Invalid bucket name."));
    }

    if let Some(s3) = S3Client::from_env() {
        let objs = s3
            .list_objects(Some(&bucket))
            .await
            .map_err(|e| internal("Failed to list S3 bucket objects", e))?;
        for obj in objs {
            let _ = s3.delete_object(&obj.key).await;
        }
        return Ok(Json(json!({
            "success": true,
            "message": format!("Bucket '{}' deleted from S3 successfully.", bucket)
        })));
    }

    let bucket_dir = state.storage_dir.join(&bucket);
    if !tokio::fs::try_exists(&bucket_dir).await.unwrap_or(false) {
        return Err(err(StatusCode::NOT_FOUND, format!("Bucket '{}' does not exist.", bucket)));
    }
    let storage_root = tokio::fs::canonicalize(&state.storage_dir)
        .await
        .map_err(|e| internal("Storage directory unavailable", e))?;
    let canonical = tokio::fs::canonicalize(&bucket_dir)
        .await
        .map_err(|_| err(StatusCode::NOT_FOUND, format!("Bucket '{}' does not exist.", bucket)))?;
    if !canonical.starts_with(&storage_root) || canonical == storage_root || !canonical.is_dir() {
        return Err(err(StatusCode::FORBIDDEN, "Invalid storage bucket path."));
    }

    tokio::fs::remove_dir_all(&canonical)
        .await
        .map_err(|e| internal("Failed to delete storage bucket directory", e))?;

    Ok(Json(json!({
        "success": true,
        "message": format!("Bucket '{}' deleted successfully.", bucket)
    })))
}

/// List all storage buckets and files across collections with aggregates
pub async fn list_storage(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    axum::extract::Query(query): axum::extract::Query<StorageListQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let auth = authenticate_with_query_token(&state, &headers, None).await?;
    if let Some(ref b) = query.bucket {
        let trimmed = b.trim().to_ascii_lowercase();
        if !trimmed.is_empty() && trimmed != "__all__" {
            if !is_safe_segment(&trimmed) {
                return Err(invalid_path());
            }
            check_storage_rule(&state, &trimmed, "list", auth.as_ref()).await?;
        } else {
            let Some(ref claims) = auth else {
                return Err(err(StatusCode::UNAUTHORIZED, "Authentication required."));
            };
            if !claims.is_admin() {
                return Err(err(StatusCode::FORBIDDEN, "Superuser privileges required to list all buckets."));
            }
        }
    } else {
        let Some(ref claims) = auth else {
            return Err(err(StatusCode::UNAUTHORIZED, "Authentication required."));
        };
        if !claims.is_admin() {
            return Err(err(StatusCode::FORBIDDEN, "Superuser privileges required to list all buckets."));
        }
    }

    let raw_col = query
        .bucket
        .as_deref()
        .or(query.collection.as_deref())
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let target_col = if raw_col == "__all__" {
        String::new()
    } else {
        raw_col
    };
    let target_folder = parse_optional_folder(query.folder.as_deref())?.join("/");
    let search_q = query.search.as_deref().unwrap_or("").trim().to_lowercase();
    let type_filter = query
        .file_type
        .as_deref()
        .unwrap_or("all")
        .trim()
        .to_lowercase();

    let (buckets_map, mut filtered_files, total_files, total_bytes) = if let Some(s3) = S3Client::from_env() {
        let prefix = if target_col.is_empty() {
            None
        } else if target_folder.is_empty() {
            Some(format!("{}/", target_col))
        } else {
            Some(format!("{}/{}/", target_col, target_folder))
        };
        let objects = s3
            .list_objects(prefix.as_deref())
            .await
            .map_err(|e| internal("Failed to list S3 objects", e))?;
        let mut buckets: std::collections::HashMap<String, (usize, u64)> = std::collections::HashMap::new();
        let mut files = Vec::new();
        let mut tot_files: usize = 0;
        let mut tot_bytes: u64 = 0;

        for obj in objects {
            let parts: Vec<&str> = obj.key.split('/').collect();
            if parts.len() < 2 {
                continue;
            }
            let bucket_name = parts[0].to_string();
            if !is_safe_segment(&bucket_name) {
                continue;
            }
            buckets.entry(bucket_name.clone()).or_insert((0, 0));
            let file_name = *parts.last().unwrap_or(&"");
            if file_name == ".keep" {
                continue;
            }
            let rel_parts = &parts[1..];
            if rel_parts.len() > MAX_STORAGE_PATH_DEPTH
                || !rel_parts.iter().all(|seg| is_safe_segment(seg))
            {
                continue;
            }

            let stat = buckets.entry(bucket_name.clone()).or_insert((0, 0));
            stat.0 += 1;
            stat.1 += obj.size;
            tot_files += 1;
            tot_bytes += obj.size;

            let folder = if rel_parts.len() > 1 {
                rel_parts[..rel_parts.len() - 1].join("/")
            } else {
                String::new()
            };
            if !target_folder.is_empty()
                && folder != target_folder
                && !folder.starts_with(&format!("{}/", target_folder))
            {
                continue;
            }

            let rel_path = rel_parts.join("/");
            let mime = from_path(file_name).first_or_octet_stream().to_string();
            if !matches_type_filter(&mime, &type_filter) {
                continue;
            }
            if !search_q.is_empty()
                && !rel_path.to_lowercase().contains(&search_q)
                && !bucket_name.to_lowercase().contains(&search_q)
            {
                continue;
            }

            let modified = chrono::DateTime::parse_from_rfc3339(&obj.last_modified)
                .map(|dt| dt.timestamp_millis())
                .unwrap_or(0);

            files.push(json!({
                "name": rel_path,
                "folder": folder,
                "bucket": bucket_name,
                "collection": bucket_name,
                "key": obj.key,
                "size": obj.size,
                "mime": mime,
                "modified_at": modified,
                "url": format!("/api/storage/{}/{}", bucket_name, rel_path),
            }));
        }
        (buckets, files, tot_files, tot_bytes)
    } else {
        let storage_dir = state.storage_dir.clone();
        let target_col_clone = target_col.clone();
        let target_folder_clone = target_folder.clone();
        let search_q_clone = search_q.clone();
        let type_filter_clone = type_filter.clone();
        tokio::task::spawn_blocking(move || {
            #[allow(clippy::too_many_arguments)]
            fn walk_bucket(
                dir: &std::path::Path,
                col_name: &str,
                rel_prefix: &str,
                depth: usize,
                target_folder: &str,
                search_q: &str,
                type_filter: &str,
                buckets: &mut std::collections::HashMap<String, (usize, u64)>,
                files: &mut Vec<serde_json::Value>,
                tot_files: &mut usize,
                tot_bytes: &mut u64,
            ) {
                if depth > MAX_STORAGE_PATH_DEPTH {
                    return;
                }
                let Ok(entries) = std::fs::read_dir(dir) else {
                    return;
                };
                for entry in entries.flatten() {
                    let entry_name = entry.file_name().to_string_lossy().to_string();
                    if !is_safe_segment(&entry_name) {
                        continue;
                    }
                    let Ok(ft) = entry.file_type() else {
                        continue;
                    };
                    if ft.is_symlink() {
                        continue;
                    }
                    let entry_path = entry.path();
                    if ft.is_dir() {
                        let next_prefix = if rel_prefix.is_empty() {
                            entry_name
                        } else {
                            format!("{}/{}", rel_prefix, entry_name)
                        };
                        walk_bucket(
                            &entry_path,
                            col_name,
                            &next_prefix,
                            depth + 1,
                            target_folder,
                            search_q,
                            type_filter,
                            buckets,
                            files,
                            tot_files,
                            tot_bytes,
                        );
                        continue;
                    }
                    if !ft.is_file() {
                        continue;
                    }

                    let rel_path = if rel_prefix.is_empty() {
                        entry_name.clone()
                    } else {
                        format!("{}/{}", rel_prefix, entry_name)
                    };
                    let mime = from_path(&entry_name).first_or_octet_stream().to_string();
                    let matches_folder = target_folder.is_empty()
                        || rel_prefix == target_folder
                        || rel_prefix.starts_with(&format!("{}/", target_folder));
                    let matches_search = search_q.is_empty()
                        || rel_path.to_lowercase().contains(search_q)
                        || col_name.to_lowercase().contains(search_q);
                    let matches_type = matches_type_filter(&mime, type_filter);

                    if let Ok(metadata) = entry.metadata() {
                        let size = metadata.len();
                        let stat = buckets.entry(col_name.to_string()).or_insert((0, 0));
                        stat.0 += 1;
                        stat.1 += size;
                        *tot_files += 1;
                        *tot_bytes += size;

                        if !matches_folder || !matches_search || !matches_type {
                            continue;
                        }

                        let modified = metadata
                            .modified()
                            .ok()
                            .and_then(|t| {
                                let duration = t.duration_since(std::time::UNIX_EPOCH).ok()?;
                                Some(duration.as_millis() as i64)
                            })
                            .unwrap_or(0);

                        let url = format!("/api/storage/{}/{}", col_name, rel_path);

                        files.push(json!({
                            "name": rel_path,
                            "folder": rel_prefix,
                            "bucket": col_name,
                            "collection": col_name,
                            "key": format!("{}/{}", col_name, rel_path),
                            "size": size,
                            "mime": mime,
                            "modified_at": modified,
                            "url": url,
                        }));
                    }
                }
            }

            let mut buckets: std::collections::HashMap<String, (usize, u64)> = std::collections::HashMap::new();
            let mut files = Vec::new();
            let mut tot_files: usize = 0;
            let mut tot_bytes: u64 = 0;

            let search_dirs = vec![
                storage_dir.clone(),
                std::path::PathBuf::from("./padi_data/storage"),
                std::path::PathBuf::from("padi_data/storage"),
            ];

            let actual_dir = search_dirs.into_iter().find(|d| d.exists()).unwrap_or(storage_dir);

            if let Ok(col_entries) = std::fs::read_dir(&actual_dir) {
                for col_entry in col_entries.flatten() {
                    let col_name = col_entry.file_name().to_string_lossy().to_string();
                    if !is_safe_segment(&col_name) {
                        continue;
                    }
                    let col_path = col_entry.path();
                    if !col_path.is_dir() {
                        continue;
                    }

                    buckets.entry(col_name.clone()).or_insert((0, 0));

                    // Skip scanning files in other buckets when a specific bucket is selected
                    if !target_col_clone.is_empty() && col_name.to_lowercase() != target_col_clone {
                        continue;
                    }

                    walk_bucket(
                        &col_path,
                        &col_name,
                        "",
                        1,
                        &target_folder_clone,
                        &search_q_clone,
                        &type_filter_clone,
                        &mut buckets,
                        &mut files,
                        &mut tot_files,
                        &mut tot_bytes,
                    );
                }
            }
            (buckets, files, tot_files, tot_bytes)
        })
        .await
        .map_err(|e| internal("Failed to inspect storage directory", e))?
    };

    // Sort files by modified_at desc
    filtered_files.sort_by(|a, b| {
        let ma = a.get("modified_at").and_then(|v| v.as_i64()).unwrap_or(0);
        let mb = b.get("modified_at").and_then(|v| v.as_i64()).unwrap_or(0);
        mb.cmp(&ma)
    });

    let filtered_total = filtered_files.len();
    let limit = query.limit.unwrap_or(60).clamp(1, 500);
    let total_pages = filtered_total.div_ceil(limit).max(1);
    let page = query.page.unwrap_or(1).clamp(1, total_pages);
    let paginated_files: Vec<serde_json::Value> = filtered_files
        .into_iter()
        .skip((page - 1) * limit)
        .take(limit)
        .collect();

    let mut buckets: Vec<serde_json::Value> = buckets_map
        .into_iter()
        .map(|(name, (count, size))| {
            json!({
                "name": name,
                "file_count": count,
                "total_bytes": size,
            })
        })
        .collect();
    buckets.sort_by(|a, b| {
        let na = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let nb = b.get("name").and_then(|v| v.as_str()).unwrap_or("");
        na.cmp(nb)
    });

    Ok(Json(json!({
        "total_files": total_files,
        "total_bytes": total_bytes,
        "filtered_total": filtered_total,
        "page": page,
        "limit": limit,
        "total_pages": total_pages,
        "buckets": buckets,
        "files": paginated_files,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_safe_relative_path_accepts_valid_paths() {
        assert_eq!(
            parse_safe_relative_path("cover.png").unwrap(),
            vec!["cover.png"]
        );
        assert_eq!(
            parse_safe_relative_path("chapter-1/page_01.jpg").unwrap(),
            vec!["chapter-1", "page_01.jpg"]
        );
        assert_eq!(
            parse_safe_relative_path("/a/b/c/file.webp").unwrap(),
            vec!["a", "b", "c", "file.webp"]
        );
    }

    #[test]
    fn parse_safe_relative_path_rejects_unsafe_paths() {
        assert!(parse_safe_relative_path("").is_err());
        assert!(parse_safe_relative_path("/").is_err());
        assert!(parse_safe_relative_path("chapter-1/").is_err());
        assert!(parse_safe_relative_path("../secret").is_err());
        assert!(parse_safe_relative_path("chapter-1/../secret").is_err());
        assert!(parse_safe_relative_path("chapter-1/..").is_err());
        assert!(parse_safe_relative_path(".env").is_err());
        assert!(parse_safe_relative_path("chapter-1/.hidden/a.jpg").is_err());
        assert!(parse_safe_relative_path("chapter-1\\a.jpg").is_err());
        assert!(parse_safe_relative_path("chapter-1//a.jpg").is_err());

        let too_deep = vec!["d"; MAX_STORAGE_PATH_DEPTH + 1].join("/");
        assert!(parse_safe_relative_path(&too_deep).is_err());
    }

    #[test]
    fn parse_optional_folder_handles_root_and_nested() {
        assert_eq!(parse_optional_folder(None).unwrap(), Vec::<String>::new());
        assert_eq!(parse_optional_folder(Some("")).unwrap(), Vec::<String>::new());
        assert_eq!(parse_optional_folder(Some("  /  ")).unwrap(), Vec::<String>::new());
        assert_eq!(
            parse_optional_folder(Some("/chapter-1/sub/")).unwrap(),
            vec!["chapter-1", "sub"]
        );
        assert!(parse_optional_folder(Some("../escape")).is_err());
        assert!(parse_optional_folder(Some("a\\b")).is_err());
    }
}
