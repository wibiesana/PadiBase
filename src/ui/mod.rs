use axum::{
    body::Body,
    extract::State,
    http::{header, HeaderMap, HeaderValue, Method, StatusCode, Uri},
    response::{IntoResponse, Response},
};
use rust_embed::Embed;
use tokio_util::io::ReaderStream;

use crate::core::app::AppState;
use crate::core::env::Env;

#[derive(Embed)]
#[folder = "src/ui/static/"]
struct Asset;

fn build_embedded_response(
    resolved: &str,
    content: rust_embed::EmbeddedFile,
    headers: &HeaderMap,
) -> Response {
    let etag = format!("\"{}\"", hex::encode(content.metadata.sha256_hash()));
    if let Some(inm) = headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()) {
        if inm.trim() == etag {
            return Response::builder()
                .status(StatusCode::NOT_MODIFIED)
                .header(
                    header::ETAG,
                    HeaderValue::from_str(&etag).unwrap_or(HeaderValue::from_static("")),
                )
                .body(Body::empty())
                .unwrap_or_else(|_| StatusCode::NOT_MODIFIED.into_response());
        }
    }

    let mime = mime_guess::from_path(resolved).first_or_octet_stream();
    let cache_control = if resolved.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else if resolved == "index.html"
        || resolved.ends_with(".js")
        || resolved.ends_with(".css")
    {
        "public, max-age=0, must-revalidate"
    } else {
        "public, max-age=86400"
    };
    let mut builder = Response::builder()
        .header(
            header::CONTENT_TYPE,
            HeaderValue::from_str(mime.as_ref())
                .unwrap_or(HeaderValue::from_static("text/html")),
        )
        .header(
            header::CACHE_CONTROL,
            HeaderValue::from_static(cache_control),
        );
    if let Ok(etag_val) = HeaderValue::from_str(&etag) {
        builder = builder.header(header::ETAG, etag_val);
    }
    if mime.essence_str() == "text/html" {
        // Strict CSP for Studio UI: same-origin scripts only (no inline/eval), no plugins, no framing.
        builder = builder.header(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(
                "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob: https:; font-src 'self' data:; connect-src 'self'; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'self'",
            ),
        );
    }
    builder
        .body(Body::from(content.data))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

pub async fn serve_admin_ui(
    headers: HeaderMap,
    path: axum::extract::Path<Option<String>>,
) -> impl IntoResponse {
    let file_path = path.0.unwrap_or_else(|| "index.html".to_string());
    let trimmed = file_path.trim_start_matches('/');
    let target = if trimmed.is_empty() {
        "index.html"
    } else {
        trimmed
    };

    // Reject path traversal segments, backslashes, or NUL bytes
    if target.contains("..") || target.contains('\\') || target.contains('\0') {
        return StatusCode::BAD_REQUEST.into_response();
    }

    // 1. In local development, prioritize live files from disk so UI updates are instant
    let is_dev = crate::core::env::Env::is_development();
    let base_dir = std::path::Path::new("src/ui/static");
    if is_dev {
        if let Ok(canon_base) = tokio::fs::canonicalize(base_dir).await {
            let candidate = canon_base.join(target);
            if let Ok(canon_file) = tokio::fs::canonicalize(&candidate).await {
                let is_file = tokio::fs::metadata(&canon_file)
                    .await
                    .map(|m| m.is_file())
                    .unwrap_or(false);
                if canon_file.starts_with(&canon_base) && is_file {
                    if let Ok(bytes) = tokio::fs::read(&canon_file).await {
                        let mime = mime_guess::from_path(target).first_or_octet_stream();
                        let builder = Response::builder()
                            .header(
                                header::CONTENT_TYPE,
                                HeaderValue::from_str(mime.as_ref())
                                    .unwrap_or(HeaderValue::from_static("text/html")),
                            )
                            .header(
                                header::CACHE_CONTROL,
                                HeaderValue::from_static("no-cache, no-store, must-revalidate"),
                            );
                        return builder
                            .body(Body::from(bytes))
                            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
                    }
                }
            }
        }
    }

    // 2. Check embedded assets (for production binary)
    if let Some(content) = Asset::get(target) {
        return build_embedded_response(target, content, &headers);
    }

    // 3. If target has a static asset file extension (e.g. .js, .css, .png, .svg) and wasn't found, return 404
    let is_asset_extension = target.contains('.')
        && !target.ends_with(".html")
        && !target.ends_with(".htm");

    if is_asset_extension {
        return StatusCode::NOT_FOUND.into_response();
    }

    // 4. SPA Fallback: for routes like /tables, /tables/:name, /monitor, /storage, /settings, serve index.html
    // Prioritize live disk file only in local development
    if is_dev {
        let disk_index = base_dir.join("index.html");
        if let Ok(bytes) = tokio::fs::read(&disk_index).await {
            let builder = Response::builder()
                .header(
                    header::CONTENT_TYPE,
                    HeaderValue::from_static("text/html; charset=utf-8"),
                )
                .header(
                    header::CACHE_CONTROL,
                    HeaderValue::from_static("no-cache, no-store, must-revalidate"),
                );
            return builder
                .body(Body::from(bytes))
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
        }
    }

    // Fallback to embedded index.html
    if let Some(content) = Asset::get("index.html") {
        return build_embedded_response("index.html", content, &headers);
    }

    StatusCode::NOT_FOUND.into_response()
}

fn is_safe_public_path(trimmed: &str) -> bool {
    if trimmed.contains("..") || trimmed.contains('\\') || trimmed.contains('\0') {
        return false;
    }
    for segment in trimmed.split('/') {
        if segment.starts_with('.') && segment != ".well-known" {
            return false;
        }
    }
    true
}

fn public_cache_control(rel_path: &str) -> &'static str {
    if rel_path.ends_with(".html") || rel_path.ends_with(".htm") {
        "public, max-age=0, must-revalidate"
    } else if rel_path.starts_with("assets/")
        || rel_path.starts_with("_app/")
        || rel_path.ends_with(".woff2")
        || rel_path.ends_with(".woff")
    {
        "public, max-age=31536000, immutable"
    } else {
        "public, max-age=86400"
    }
}

fn etag_matches(if_none_match: &str, etag: &str) -> bool {
    if if_none_match.trim() == "*" {
        return true;
    }
    if_none_match.split(',').any(|part| {
        let candidate = part.trim();
        let normalized = candidate.strip_prefix("W/").unwrap_or(candidate).trim();
        normalized == etag
    })
}

async fn stream_public_file(
    canon_file: &std::path::Path,
    rel_hint: &str,
    headers: &HeaderMap,
    is_head: bool,
) -> Option<Response> {
    let meta = tokio::fs::metadata(canon_file).await.ok()?;
    if !meta.is_file() {
        return None;
    }

    let len = meta.len();
    let mtime_nanos = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let etag = format!("\"{}-{}\"", len, mtime_nanos);
    let cache_control = public_cache_control(rel_hint);

    if let Some(inm) = headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()) {
        if etag_matches(inm, &etag) {
            return Some(
                Response::builder()
                    .status(StatusCode::NOT_MODIFIED)
                    .header(
                        header::ETAG,
                        HeaderValue::from_str(&etag).unwrap_or(HeaderValue::from_static("")),
                    )
                    .header(header::CACHE_CONTROL, HeaderValue::from_static(cache_control))
                    .body(Body::empty())
                    .unwrap_or_else(|_| StatusCode::NOT_MODIFIED.into_response()),
            );
        }
    }

    let mime = mime_guess::from_path(canon_file).first_or_octet_stream();
    let content_type = if mime.type_() == "text" && mime.subtype() == "html" {
        "text/html; charset=utf-8".to_string()
    } else {
        mime.to_string()
    };

    let mut builder = Response::builder()
        .header(
            header::CONTENT_TYPE,
            HeaderValue::from_str(&content_type)
                .unwrap_or(HeaderValue::from_static("application/octet-stream")),
        )
        .header(header::CONTENT_LENGTH, len)
        .header(header::CACHE_CONTROL, HeaderValue::from_static(cache_control));

    if let Ok(etag_val) = HeaderValue::from_str(&etag) {
        builder = builder.header(header::ETAG, etag_val);
    }

    if is_head {
        return Some(
            builder
                .body(Body::empty())
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()),
        );
    }

    let file = tokio::fs::File::open(canon_file).await.ok()?;
    let stream = ReaderStream::new(file);

    Some(
        builder
            .body(Body::from_stream(stream))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()),
    )
}

/// Serve a favicon from `padi_public` when `PADI_PUBLIC_ENABLED=true` (returning 404 if absent
/// so public sites never fall back to the Admin UI favicon); otherwise fall back to Admin UI favicon when enabled.
pub async fn serve_favicon(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    let name = uri.path().trim_start_matches('/');
    if Env::padi_public_enabled() {
        if method != Method::GET && method != Method::HEAD {
            return StatusCode::NOT_FOUND.into_response();
        }
        if !name.is_empty() && is_safe_public_path(name) {
            if let Ok(canon_base) = tokio::fs::canonicalize(&state.public_dir).await {
                let single = [name];
                let candidates: &[&str] = if name == "favicon.ico" {
                    &["favicon.ico", "favicon.svg", "favicon.png"]
                } else {
                    &single
                };
                for candidate in candidates {
                    if let Ok(canon_file) =
                        tokio::fs::canonicalize(canon_base.join(candidate)).await
                    {
                        if canon_file.starts_with(&canon_base) {
                            if let Some(resp) = stream_public_file(
                                &canon_file,
                                candidate,
                                &headers,
                                method == Method::HEAD,
                            )
                            .await
                            {
                                return resp;
                            }
                        }
                    }
                }
            }
        }
        return StatusCode::NOT_FOUND.into_response();
    }

    let ui_enabled_str = Env::get_or("ADMIN_UI_ENABLED", "true");
    let ui_disabled = matches!(
        ui_enabled_str.trim().to_ascii_lowercase().as_str(),
        "false" | "0" | "no" | "off"
    );
    if ui_disabled {
        return StatusCode::NOT_FOUND.into_response();
    }

    serve_admin_ui(headers, axum::extract::Path(Some("favicon.svg".to_string())))
        .await
        .into_response()
}

/// Serve static files and SPA fallback (`index.html`) from `PADI_PUBLIC_DIR` when `PADI_PUBLIC_ENABLED=true`.
pub async fn serve_padi_public(
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    if method != Method::GET && method != Method::HEAD {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !Env::padi_public_enabled() {
        return StatusCode::NOT_FOUND.into_response();
    }

    let is_head = method == Method::HEAD;
    let trimmed = uri.path().trim_start_matches('/');
    if trimmed == "api"
        || trimmed.starts_with("api/")
        || trimmed == "_padibase"
        || trimmed.starts_with("_padibase/")
        || trimmed == "dashboard"
        || trimmed.starts_with("dashboard/")
    {
        return StatusCode::NOT_FOUND.into_response();
    }

    if !is_safe_public_path(trimmed) {
        return StatusCode::BAD_REQUEST.into_response();
    }

    let Ok(canon_base) = tokio::fs::canonicalize(&state.public_dir).await else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let rel_target = if trimmed.is_empty() {
        "index.html"
    } else {
        trimmed
    };

    let candidate = canon_base.join(rel_target);
    if let Ok(canon_target) = tokio::fs::canonicalize(&candidate).await {
        if canon_target.starts_with(&canon_base) {
            let resolved = if tokio::fs::metadata(&canon_target)
                .await
                .map(|m| m.is_dir())
                .unwrap_or(false)
            {
                let dir_index = canon_target.join("index.html");
                tokio::fs::canonicalize(&dir_index).await.ok()
            } else {
                Some(canon_target)
            };

            if let Some(canon_file) = resolved {
                if canon_file.starts_with(&canon_base) {
                    let hint = if canon_file.ends_with("index.html") {
                        "index.html"
                    } else {
                        rel_target
                    };
                    if let Some(resp) =
                        stream_public_file(&canon_file, hint, &headers, is_head).await
                    {
                        return resp;
                    }
                }
            }
        }
    }

    // Missing static asset with a non-HTML extension should return 404 instead of index.html
    let last_segment = rel_target.rsplit('/').next().unwrap_or(rel_target);
    let is_asset_extension = last_segment.contains('.')
        && !last_segment.ends_with(".html")
        && !last_segment.ends_with(".htm");
    if is_asset_extension {
        return StatusCode::NOT_FOUND.into_response();
    }

    // SPA fallback to index.html
    let index_path = canon_base.join("index.html");
    if let Ok(canon_index) = tokio::fs::canonicalize(&index_path).await {
        if canon_index.starts_with(&canon_base) {
            if let Some(resp) =
                stream_public_file(&canon_index, "index.html", &headers, is_head).await
            {
                return resp;
            }
        }
    }

    StatusCode::NOT_FOUND.into_response()
}
