use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::core::app::AppState;
use crate::core::auth::{
    authenticate_headers, burn_dummy_verify, check_session, create_jwt_with_key,
    create_jwt_with_session, generate_token_key, hash_password, require_admin, verify_jwt,
    verify_password,
};
use crate::core::db::{get_collection_by_name_or_id, get_table_metadata, json_get_str, Val};
use crate::core::env::Env;
use crate::core::realtime::RealtimeMessage;
use crate::core::record::{create_record, get_record};
use crate::core::schema::{Collection, CollectionType};

#[derive(Deserialize)]
pub struct AuthRecordPasswordRequest {
    #[serde(default)]
    pub identity: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub collection: Option<String>,
    /// `false` = 1-day session, `true` = `JWT_REMEMBER_DAYS` (default 30), omitted = `JWT_EXPIRY_DAYS` (default 14).
    #[serde(default)]
    pub remember: Option<bool>,
    #[serde(rename = "mfaId", alias = "mfa_id", default)]
    pub mfa_id: Option<String>,
    /// Optional device/channel identifier for `single_per_device` session mode (e.g. "web", "android", "ios").
    #[serde(rename = "deviceType", alias = "device_type", default)]
    pub device_type: Option<String>,
}

#[derive(Deserialize)]
pub struct RegisterRecordRequest {
    pub email: String,
    pub password: String,
    #[serde(default, alias = "passwordConfirm")]
    pub password_confirm: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub collection: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Deserialize)]
pub struct ForgotPasswordRequest {
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub identity: String,
    #[serde(default)]
    pub collection: Option<String>,
}

#[derive(Deserialize)]
pub struct ResetPasswordRequest {
    pub token: String,
    #[serde(default, alias = "newPassword", alias = "new_password")]
    pub password: String,
    #[serde(default, alias = "passwordConfirm")]
    pub password_confirm: Option<String>,
    #[serde(default)]
    pub collection: Option<String>,
}

#[derive(Deserialize)]
pub struct ChangePasswordRequest {
    #[serde(alias = "oldPassword", alias = "current_password", alias = "currentPassword")]
    pub old_password: String,
    #[serde(alias = "newPassword", alias = "password")]
    pub new_password: String,
    #[serde(default, alias = "passwordConfirm")]
    pub password_confirm: Option<String>,
    #[serde(default)]
    pub collection: Option<String>,
}

#[derive(Deserialize, Default)]
pub struct RequestVerificationRequest {
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub identity: String,
    #[serde(default)]
    pub collection: Option<String>,
}

#[derive(Deserialize, Default)]
pub struct ConfirmVerificationRequest {
    pub token: String,
    #[serde(default)]
    pub collection: Option<String>,
}

#[derive(Deserialize, Default)]
pub struct ConfirmVerificationQuery {
    #[serde(default)]
    pub token: String,
}

fn default_manual_verify_true() -> bool {
    true
}

#[derive(Deserialize)]
pub struct ManualVerifyRequest {
    #[serde(default = "default_manual_verify_true")]
    pub verified: bool,
}

async fn resolve_auth_collection(
    state: &AppState,
    collection_name: &str,
) -> Result<Collection, (StatusCode, Json<Value>)> {
    let col = get_collection_by_name_or_id(&state.db, collection_name)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(json!({ "code": 404, "message": "Collection not found." })),
            )
        })?;

    if col.collection_type != CollectionType::Auth {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Collection is not an auth collection." })),
        ));
    }

    Ok(col)
}

fn normalize_device_channel(body_val: Option<&str>, headers: &HeaderMap) -> String {
    let raw = body_val
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            headers
                .get("x-device-type")
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty())
        })
        .unwrap_or("web");
    let clean: String = raw
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(32)
        .collect();
    if clean.is_empty() {
        "web".to_string()
    } else {
        clean
    }
}

async fn upsert_auth_session_channel(
    pool: &crate::core::db::DbPool,
    collection_id: &str,
    record_id: &str,
    channel: &str,
    token_key: &str,
) -> anyhow::Result<()> {
    let now_iso = chrono::Utc::now().to_rfc3339();
    let sql = if pool.is_mysql() {
        "INSERT INTO `_auth_sessions` (`collection_id`, `record_id`, `channel`, `token_key`, `updated_at`) VALUES (?, ?, ?, ?, ?) ON DUPLICATE KEY UPDATE `token_key` = VALUES(`token_key`), `updated_at` = VALUES(`updated_at`);"
    } else {
        "INSERT INTO `_auth_sessions` (`collection_id`, `record_id`, `channel`, `token_key`, `updated_at`) VALUES (?, ?, ?, ?, ?) ON CONFLICT(`collection_id`, `record_id`, `channel`) DO UPDATE SET `token_key` = excluded.`token_key`, `updated_at` = excluded.`updated_at`;"
    };
    pool.execute(
        sql,
        &[
            Val::from(collection_id),
            Val::from(record_id),
            Val::from(channel),
            Val::from(token_key),
            Val::from(now_iso),
        ],
    )
    .await?;
    Ok(())
}

async fn delete_auth_session_channel(
    pool: &crate::core::db::DbPool,
    collection_id: &str,
    record_id: &str,
    channel: &str,
) {
    let _ = pool
        .execute(
            "DELETE FROM `_auth_sessions` WHERE `collection_id` = ? AND `record_id` = ? AND `channel` = ?;",
            &[Val::from(collection_id), Val::from(record_id), Val::from(channel)],
        )
        .await;
}

async fn delete_all_auth_sessions(
    pool: &crate::core::db::DbPool,
    collection_id: &str,
    record_id: &str,
) {
    let _ = pool
        .execute(
            "DELETE FROM `_auth_sessions` WHERE `collection_id` = ? AND `record_id` = ?;",
            &[Val::from(collection_id), Val::from(record_id)],
        )
        .await;
}

/// Login endpoint: `POST /api/collections/{collection}/auth-with-password`
pub async fn auth_with_password(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<AuthRecordPasswordRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let channel = normalize_device_channel(payload.device_type.as_deref(), &headers);
    handle_auth_with_password(state, &collection_name, payload, channel).await
}

/// Shortcut login endpoint: `POST /api/auth/login` (defaults to `users` collection)
pub async fn auth_with_password_default(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<AuthRecordPasswordRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col_name = payload
        .collection
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "users".to_string());
    let channel = normalize_device_channel(payload.device_type.as_deref(), &headers);
    handle_auth_with_password(state, &col_name, payload, channel).await
}

async fn issue_auth_session(
    state: &AppState,
    col: &Collection,
    row: &Value,
    remember: Option<bool>,
    device_channel: &str,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let meta = get_table_metadata(&state.db, &col.name).await.ok();
    let pk_col = meta
        .as_ref()
        .map(|m| m.pk_column.as_str())
        .unwrap_or("id");
    let id = {
        let v = json_get_str(row, pk_col);
        if !v.is_empty() { v } else { json_get_str(row, "id") }
    };
    let pk_val = if meta.as_ref().map(|m| m.pk_is_int).unwrap_or(false) {
        id.parse::<i64>()
            .map(Val::Int)
            .unwrap_or_else(|_| Val::from(&id))
    } else {
        Val::from(&id)
    };
    let email = json_get_str(row, "email");
    let raw_role = json_get_str(row, "role");
    let role = if !raw_role.trim().is_empty() {
        raw_role.trim().to_string()
    } else {
        "user".to_string()
    };

    let status = json_get_str(row, "status");
    if !status.trim().is_empty()
        && !status.eq_ignore_ascii_case("active")
        && !status.eq_ignore_ascii_case("1")
        && !status.eq_ignore_ascii_case("true")
    {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "code": 403,
                "message": format!("Account is currently '{}' and cannot sign in.", status.trim())
            })),
        ));
    }

    let session_mode =
        crate::core::schema::normalize_session_mode(&col.effective_auth_options().session_mode);

    let mut token_key = json_get_str(row, "tokenKey");
    let mut jwt_channel: Option<&str> = None;

    if session_mode == "single_per_device" {
        let channel_tk = generate_token_key();
        if let Err(e) = upsert_auth_session_channel(&state.db, &col.id, &id, device_channel, &channel_tk).await {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": format!("Failed to store device session: {}", e) })),
            ));
        }
        // Still update last_login_at if present on the auth table
        if let Some(ref m) = meta {
            if let Some(col_meta) = m.columns.iter().find(|c| c.name.eq_ignore_ascii_case("last_login_at")) {
                let dt = col_meta.data_type.to_lowercase();
                let val = if dt.contains("int") {
                    Val::Int(chrono::Utc::now().timestamp())
                } else if dt.contains("date") || dt.contains("time") {
                    Val::from(chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string())
                } else {
                    Val::from(chrono::Utc::now().to_rfc3339())
                };
                let update_sql = format!(
                    "UPDATE `{}` SET `last_login_at` = ? WHERE `{}` = ?;",
                    col.name, m.pk_column
                );
                let _ = state.db.execute(&update_sql, &[val, pk_val]).await;
            }
        }
        token_key = channel_tk;
        jwt_channel = Some(device_channel);
    } else if let Some(ref m) = meta {
        let mut set_clauses: Vec<&'static str> = Vec::new();
        let mut params: Vec<Val> = Vec::new();

        if let Some(col_meta) = m.columns.iter().find(|c| c.name.eq_ignore_ascii_case("last_login_at")) {
            let dt = col_meta.data_type.to_lowercase();
            let val = if dt.contains("int") {
                Val::Int(chrono::Utc::now().timestamp())
            } else if dt.contains("date") || dt.contains("time") {
                Val::from(chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string())
            } else {
                Val::from(chrono::Utc::now().to_rfc3339())
            };
            set_clauses.push("`last_login_at` = ?");
            params.push(val);
        }

        let must_rotate = session_mode == "single" || token_key.is_empty();
        if must_rotate && m.has_column("tokenKey") {
            let generated = generate_token_key();
            set_clauses.push("`tokenKey` = ?");
            params.push(Val::from(generated.clone()));
            token_key = generated;
        }

        if !set_clauses.is_empty() {
            params.push(pk_val);
            let update_sql = format!(
                "UPDATE `{}` SET {} WHERE `{}` = ?;",
                col.name,
                set_clauses.join(", "),
                m.pk_column
            );
            let _ = state.db.execute(&update_sql, &params).await;
        }
    }

    let token = create_jwt_with_session(
        &id,
        &email,
        &role,
        Some(col.id.clone()),
        crate::core::auth::user_token_days(remember),
        Some(&token_key),
        jwt_channel,
    )
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    if session_mode == "single" {
        crate::core::auth::invalidate_session_cache(&id);
    }
    crate::core::auth::prime_session_cache_channel(
        Some(&col.id),
        &id,
        jwt_channel,
        if token_key.is_empty() { None } else { Some(token_key) },
    );

    let record = get_record(&state.db, col, &id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": "Failed to load record." })),
            )
        })?;

    Ok(Json(json!({
        "token": token,
        "record": record
    })))
}

fn is_record_verified(row: &Value) -> bool {
    match row.get("verified") {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0) != 0,
        Some(Value::String(s)) => {
            let t = s.trim();
            t == "1" || t.eq_ignore_ascii_case("true")
        }
        _ => false,
    }
}

static LAST_MFA_CLEANUP_TS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
static LAST_OTP_CLEANUP_TS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

async fn finalize_auth_or_mfa(
    state: &AppState,
    col: &Collection,
    row: &Value,
    method: &str,
    mfa_id: Option<&str>,
    remember: Option<bool>,
    device_channel: &str,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let opts = col.effective_auth_options();
    if opts.require_email_verification
        && !method.eq_ignore_ascii_case("oauth2")
        && !method.eq_ignore_ascii_case("otp")
        && !is_record_verified(row)
    {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "code": 403,
                "message": "Email address is not verified. Please verify your email before signing in.",
                "verificationRequired": true,
            })),
        ));
    }
    let provided_mfa_id = mfa_id.map(str::trim).unwrap_or("");
    if !opts.mfa.enabled
        || (opts.mfa.skip_for_oauth2
            && method.eq_ignore_ascii_case("oauth2")
            && provided_mfa_id.is_empty())
    {
        return issue_auth_session(state, col, row, remember, device_channel).await;
    }

    // Validate account status before issuing an MFA challenge or completing sign-in.
    let status = json_get_str(row, "status");
    if !status.trim().is_empty()
        && !status.eq_ignore_ascii_case("active")
        && !status.eq_ignore_ascii_case("1")
        && !status.eq_ignore_ascii_case("true")
    {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "code": 403,
                "message": format!("Account is currently '{}' and cannot sign in.", status.trim())
            })),
        ));
    }

    let record_id = json_get_str(row, "id");
    let now_ts = chrono::Utc::now().timestamp();
    let duration = opts.mfa.duration.clamp(60, 7200);

    if provided_mfa_id.is_empty() {
        // Factor 1 succeeded: create a short-lived MFA session and require a second distinct method.
        if now_ts.saturating_sub(LAST_MFA_CLEANUP_TS.load(std::sync::atomic::Ordering::Relaxed)) >= 60 {
            LAST_MFA_CLEANUP_TS.store(now_ts, std::sync::atomic::Ordering::Relaxed);
            let _ = state
                .db
                .execute("DELETE FROM `_mfas` WHERE `expires_at` < ?;", &[Val::Int(now_ts)])
                .await;
        }

        let new_mfa_id = crate::core::schema::generate_id();
        let expires_at = now_ts + duration as i64;
        let now_iso = chrono::Utc::now().to_rfc3339();
        state
            .db
            .execute(
                "INSERT INTO `_mfas` (`id`, `collection_id`, `record_id`, `method`, `expires_at`, `created`) VALUES (?, ?, ?, ?, ?, ?);",
                &[
                    Val::from(&new_mfa_id),
                    Val::from(&col.id),
                    Val::from(&record_id),
                    Val::from(method),
                    Val::Int(expires_at),
                    Val::from(&now_iso),
                ],
            )
            .await
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "code": 500, "message": e.to_string() })),
                )
            })?;

        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "code": 401,
                "message": "Multi-factor authentication is required. Complete a second distinct auth method with this mfaId.",
                "mfaId": new_mfa_id,
                "expiresIn": duration,
                "firstMethod": method,
            })),
        ));
    }

    // Factor 2: verify the MFA session exists, is unexpired, matches this user, and uses a different method.
    let mfa_row = state
        .db
        .fetch_optional(
            "SELECT `id`, `record_id`, `method`, `expires_at` FROM `_mfas` WHERE `id` = ? AND `collection_id` = ? LIMIT 1;",
            &[Val::from(provided_mfa_id), Val::from(&col.id)],
        )
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    let Some(mfa_row) = mfa_row else {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "code": 401, "message": "Invalid or expired MFA session." })),
        ));
    };

    let expires_at = mfa_row
        .get("expires_at")
        .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok())))
        .unwrap_or(0);
    if now_ts > expires_at {
        let _ = state
            .db
            .execute("DELETE FROM `_mfas` WHERE `id` = ?;", &[Val::from(provided_mfa_id)])
            .await;
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "code": 401, "message": "MFA session has expired. Please start sign-in again." })),
        ));
    }

    let mfa_record_id = json_get_str(&mfa_row, "record_id");
    if mfa_record_id != record_id {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "code": 401, "message": "MFA session does not match this account." })),
        ));
    }

    let mfa_method = json_get_str(&mfa_row, "method");
    if mfa_method.eq_ignore_ascii_case(method) {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "code": 401, "message": "Second authentication step must use a different auth method." })),
        ));
    }

    // Single-use MFA session: consume before issuing JWT.
    let _ = state
        .db
        .execute("DELETE FROM `_mfas` WHERE `id` = ?;", &[Val::from(provided_mfa_id)])
        .await;

    issue_auth_session(state, col, row, remember, device_channel).await
}

fn is_sensitive_identity_col(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "password"
            | "passwordhash"
            | "password_hash"
            | "tokenkey"
            | "token_key"
            | "remember_token"
            | "reset_token"
    )
}

fn is_safe_ident(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn generate_numeric_otp(length: usize) -> String {
    let target_len = length.clamp(4, 8);
    let mut digits = String::with_capacity(target_len);
    while digits.len() < target_len {
        let u = uuid::Uuid::new_v4();
        for &b in u.as_bytes() {
            if b < 250 {
                digits.push((b'0' + (b % 10)) as char);
                if digits.len() == target_len {
                    break;
                }
            }
        }
    }
    digits
}

fn hash_otp_code(otp_id: &str, otp_code: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(otp_id.as_bytes());
    hasher.update(b":");
    hasher.update(otp_code.as_bytes());
    hex::encode(hasher.finalize())
}

fn eq_ct(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

async fn handle_auth_with_password(
    state: AppState,
    collection_name: &str,
    payload: AuthRecordPasswordRequest,
    device_channel: String,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let col = resolve_auth_collection(&state, collection_name).await?;
    let auth_opts = col.effective_auth_options();

    if !auth_opts.password.enabled {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "code": 403,
                "message": "Password authentication is disabled for this table."
            })),
        ));
    }

    let login_id = if !payload.identity.trim().is_empty() {
        payload.identity.trim()
    } else if !payload.email.trim().is_empty() {
        payload.email.trim()
    } else {
        payload.username.trim()
    };

    if login_id.is_empty() || payload.password.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Identity/email and password are required." })),
        ));
    }

    // Build lookup query dynamically from configured identityFields (validated against table metadata).
    // Always prioritize exact `email` match when `email` is allowed, so nobody can hijack/lock out an
    // address by registering it as another identity field.
    let meta = get_table_metadata(&state.db, &col.name).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    let mut allowed_cols: Vec<String> = Vec::new();
    for field in &auth_opts.password.identity_fields {
        let trimmed = field.trim();
        if trimmed.is_empty() || !is_safe_ident(trimmed) || is_sensitive_identity_col(trimmed) {
            continue;
        }
        if let Some(canonical) = meta.columns.iter().find(|c| c.name.eq_ignore_ascii_case(trimmed)) {
            if !allowed_cols.iter().any(|c| c.eq_ignore_ascii_case(&canonical.name)) {
                allowed_cols.push(canonical.name.clone());
            }
        }
    }

    if allowed_cols.is_empty() {
        for fallback in ["email", "username"] {
            if let Some(canonical) = meta.columns.iter().find(|c| c.name.eq_ignore_ascii_case(fallback)) {
                if !allowed_cols.iter().any(|c| c.eq_ignore_ascii_case(&canonical.name)) {
                    allowed_cols.push(canonical.name.clone());
                }
            }
        }
    }

    if allowed_cols.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "code": 400,
                "message": "No valid identity columns configured for this auth table."
            })),
        ));
    }

    let where_clauses: Vec<String> = allowed_cols.iter().map(|c| format!("`{}` = ?", c)).collect();
    let mut params: Vec<Val> = allowed_cols.iter().map(|_| Val::from(login_id)).collect();
    let email_col = allowed_cols
        .iter()
        .find(|c| c.eq_ignore_ascii_case("email"))
        .cloned();
    let order_clause = if let Some(ref ec) = email_col {
        params.push(Val::from(login_id));
        format!(" ORDER BY CASE WHEN `{}` = ? THEN 0 ELSE 1 END", ec)
    } else {
        String::new()
    };

    let sql = format!(
        "SELECT * FROM `{}` WHERE {}{} LIMIT 1;",
        col.name,
        where_clauses.join(" OR "),
        order_clause
    );
    let row = match state
        .db
        .fetch_optional(&sql, &params)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })? {
        Some(r) => r,
        None => {
            burn_dummy_verify(&payload.password);
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": "Invalid credentials." })),
            ));
        }
    };

    let password_hash = {
        let h = json_get_str(&row, "passwordHash");
        if !h.is_empty() {
            h
        } else {
            json_get_str(&row, "password")
        }
    };

    if !verify_password(&payload.password, &password_hash) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Invalid credentials." })),
        ));
    }

    finalize_auth_or_mfa(&state, &col, &row, "password", payload.mfa_id.as_deref(), payload.remember, &device_channel).await
}

/// Register endpoint: `POST /api/collections/{collection}/register`
pub async fn register(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<RegisterRecordRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_register(state, &collection_name, headers, payload).await
}

/// Shortcut register endpoint: `POST /api/auth/register` (defaults to `users` collection)
pub async fn register_default(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<RegisterRecordRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col_name = payload
        .collection
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "users".to_string());
    handle_register(state, &col_name, headers, payload).await
}

async fn handle_register(
    state: AppState,
    collection_name: &str,
    headers: HeaderMap,
    payload: RegisterRecordRequest,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let col = resolve_auth_collection(&state, collection_name).await?;
    // Public registration endpoint: intentionally separate from `POST /api/{table}` (`createRule`)
    // so apps can lock down direct record creation while keeping user sign-up open.
    // Non-admin callers are always restricted to `role = "user"` with privileged fields stripped below.
    let auth = authenticate_headers(&headers).ok().flatten();
    let is_admin = auth.as_ref().map(|c| c.is_admin()).unwrap_or(false);
    let auth_opts = col.effective_auth_options();
    if !auth_opts.allow_register && !is_admin {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "code": 403,
                "message": "Public registration is disabled for this table."
            })),
        ));
    }

    let email = payload.email.trim().to_string();
    if email.is_empty() || !email.contains('@') {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "A valid email address is required." })),
        ));
    }

    if payload.password.len() < 6 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Password must be at least 6 characters." })),
        ));
    }

    if let Some(ref confirm) = payload.password_confirm {
        if confirm != &payload.password {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": "Password confirmation does not match." })),
            ));
        }
    }

    // Check if email already exists
    let check_sql = format!("SELECT `id` FROM `{}` WHERE `email` = ? LIMIT 1;", col.name);
    if let Ok(Some(_)) = state
        .db
        .fetch_optional(&check_sql, &[Val::from(&email)])
        .await
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Email is already registered." })),
        ));
    }

    // Check if username already exists (when explicitly provided)
    if let Some(ref uname) = payload.username {
        let clean_uname = uname.trim();
        if !clean_uname.is_empty() {
            let check_uname_sql = format!(
                "SELECT `id` FROM `{}` WHERE `username` = ? LIMIT 1;",
                col.name
            );
            if let Ok(Some(_)) = state
                .db
                .fetch_optional(&check_uname_sql, &[Val::from(clean_uname)])
                .await
            {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "code": 400, "message": "Username is already taken." })),
                ));
            }
        }
    }

    let mut data = payload.extra;
    data.insert("email".to_string(), Value::String(email.clone()));
    data.insert("password".to_string(), Value::String(payload.password));
    if let Some(uname) = payload.username {
        if !uname.trim().is_empty() {
            data.insert("username".to_string(), Value::String(uname.trim().to_string()));
        }
    }
    if let Some(name) = payload.name {
        data.insert("name".to_string(), Value::String(name));
    }

    // Prevent non-admin users from escalating their own role or forging internal auth columns during public registration
    let is_admin = auth.as_ref().map(|c| c.is_admin()).unwrap_or(false);
    let initial_token_key = generate_token_key();
    strip_privileged_fields_ci(&mut data, is_admin, &["passwordHash", "remember_token", "last_login_at", "tokenKey"]);
    data.insert(
        "tokenKey".to_string(),
        Value::String(initial_token_key.clone()),
    );
    if !is_admin {
        data.insert("role".to_string(), Value::String("user".to_string()));
    } else if let Some(role_str) = data.get("role").and_then(|v| v.as_str()) {
        let trimmed = role_str.trim();
        if !trimmed.is_empty() {
            let valid_roles = crate::core::db::get_available_roles(&state.db).await;
            if !valid_roles.iter().any(|r| r.eq_ignore_ascii_case(trimmed)) {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(json!({
                        "code": 400,
                        "message": format!(
                            "Role '{}' is not available. Available roles are: {}",
                            trimmed,
                            valid_roles.join(", ")
                        )
                    })),
                ));
            }
        }
    }

    let record = create_record(&state.db, &col, data).await.map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": e.to_string() })),
        )
    })?;

    let role = record
        .data
        .get("role")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("user")
        .to_string();

    let auth_opts = col.effective_auth_options();
    let must_verify = auth_opts.require_email_verification && !is_admin;

    if col.realtime {
        if let Ok(val) = serde_json::to_value(&record) {
            state.realtime.broadcast(RealtimeMessage::new("create", &col.name, val));
        }
    }

    if must_verify {
        let verify_token = create_jwt_with_key(
            &record.id,
            &email,
            "verification",
            Some(col.id.clone()),
            7,
            Some(&initial_token_key),
        )
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": format!("Failed to generate verification token: {}", e) })),
            )
        })?;

        let (_app_name, app_url) = crate::core::email::get_app_meta(&state.db).await;
        let verify_url = format!(
            "{}/api/auth/confirm-verification?token={}",
            app_url.trim_end_matches('/'),
            verify_token
        );

        if !email.is_empty() && email.contains('@') {
            let recipient_email = email.clone();
            let token_str = verify_token.clone();
            let verify_url_str = verify_url.clone();
            let db_clone = state.db.clone();
            tokio::spawn(async move {
                let config = crate::core::email::get_smtp_config(&db_clone).await;
                if config.enabled && config.events.verification {
                    let (app_name, app_url) = crate::core::email::get_app_meta(&db_clone).await;
                    let (subject, html) = crate::core::email::render_verification_email(
                        config.templates.verification.as_ref(),
                        &recipient_email,
                        &token_str,
                        &verify_url_str,
                        &app_name,
                        &app_url,
                    );
                    let _ = crate::core::email::send_email_with_config(&config, &recipient_email, &subject, &html).await;
                }
            });
        }

        return Ok((
            StatusCode::CREATED,
            Json(json!({
                "verificationRequired": true,
                "message": "Account created. Please check your email to verify your account before signing in.",
                "record": record
            })),
        ));
    }

    let token = create_jwt_with_key(
        &record.id,
        &email,
        &role,
        Some(col.id.clone()),
        crate::core::auth::user_token_days(None),
        Some(&initial_token_key),
    )
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    // Asynchronously send welcome email to newly registered user if enabled for this auth table
    let should_send_welcome = auth_opts.send_welcome_email;
    let user_name = record
        .data
        .get("name")
        .or_else(|| record.data.get("username"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let reg_email = email.clone();
    let col_name_str = col.name.clone();
    let db_clone = state.db.clone();
    tokio::spawn(async move {
        let config = crate::core::email::get_smtp_config(&db_clone).await;
        if config.enabled && (should_send_welcome || config.events.welcome) {
            let (app_name, app_url) = crate::core::email::get_app_meta(&db_clone).await;
            let (subject, html) = crate::core::email::render_welcome_email(
                config.templates.welcome.as_ref(),
                &user_name,
                &reg_email,
                &col_name_str,
                &app_name,
                &app_url,
            );
            let _ = crate::core::email::send_email_with_config(&config, &reg_email, &subject, &html).await;
        }
    });

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "token": token,
            "record": record
        })),
    ))
}

/// Forgot password endpoint: `POST /api/collections/{collection}/forgot-password`
pub async fn forgot_password(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Json(payload): Json<ForgotPasswordRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_forgot_password(state, &collection_name, payload).await
}

/// Shortcut forgot password endpoint: `POST /api/auth/forgot-password` (defaults to `users` collection)
pub async fn forgot_password_default(
    State(state): State<AppState>,
    Json(payload): Json<ForgotPasswordRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col_name = payload
        .collection
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "users".to_string());
    handle_forgot_password(state, &col_name, payload).await
}

async fn handle_forgot_password(
    state: AppState,
    collection_name: &str,
    payload: ForgotPasswordRequest,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let col = resolve_auth_collection(&state, collection_name).await?;
    let identity = if !payload.email.trim().is_empty() {
        payload.email.trim()
    } else {
        payload.identity.trim()
    };

    if identity.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Email or identity is required." })),
        ));
    }

    let find_sql = format!(
        "SELECT * FROM `{}` WHERE `email` = ? OR `username` = ? ORDER BY CASE WHEN `email` = ? THEN 0 ELSE 1 END LIMIT 1;",
        col.name
    );
    let row = state
        .db
        .fetch_optional(&find_sql, &[Val::from(identity), Val::from(identity), Val::from(identity)])
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;
    let Some(row) = row else {
        // Production: never reveal whether an account exists (user enumeration).
        if Env::is_production() {
            return Ok(Json(json!({
                "message": "If the account exists, password reset instructions have been sent."
            })));
        }
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "code": 404, "message": "Account with that email/identity was not found." })),
        ));
    };

    let user_id = json_get_str(&row, "id");
    let email = json_get_str(&row, "email");
    let reset_token = generate_token_key();
    let expires_at = chrono::Utc::now().timestamp() + 3600;
    let stored_reset_val = format!("reset:{}:{}", expires_at, reset_token);
    let now_iso = chrono::Utc::now().to_rfc3339();

    let meta = get_table_metadata(&state.db, &col.name).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    let mut set_parts = Vec::new();
    let mut params = Vec::new();

    if meta.has_column("remember_token") {
        set_parts.push("`remember_token` = ?");
        params.push(Val::from(&stored_reset_val));
    }
    if meta.has_updated {
        set_parts.push("`updated` = ?");
        params.push(Val::from(&now_iso));
    }

    if !set_parts.is_empty() {
        params.push(Val::from(&user_id));
        let update_sql = format!(
            "UPDATE `{}` SET {} WHERE `{}` = ?;",
            col.name,
            set_parts.join(", "),
            meta.pk_column
        );
        state.db.execute(&update_sql, &params).await.map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;
    }

    // Asynchronously dispatch password reset email containing the token if enabled in settings
    if !email.is_empty() && email.contains('@') {
        let recipient_email = email.clone();
        let token_str = reset_token.clone();
        let db_clone = state.db.clone();
        tokio::spawn(async move {
            let config = crate::core::email::get_smtp_config(&db_clone).await;
            if config.enabled && config.events.forgot_password {
                let (app_name, app_url) = crate::core::email::get_app_meta(&db_clone).await;
                let (subject, html) = crate::core::email::render_forgot_password_email(
                    config.templates.forgot_password.as_ref(),
                    &recipient_email,
                    &token_str,
                    &app_name,
                    &app_url,
                );
                let _ = crate::core::email::send_email_with_config(&config, &recipient_email, &subject, &html).await;
            }
        });
    }

    if !crate::core::auth::dev_secrets_visible() {
        return Ok(Json(json!({
            "message": "If the account exists, password reset instructions have been sent."
        })));
    }

    Ok(Json(json!({
        "message": "Password reset token generated successfully.",
        "email": email,
        "reset_token": reset_token
    })))
}

/// Reset password endpoint: `POST /api/collections/{collection}/reset-password`
pub async fn reset_password(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Json(payload): Json<ResetPasswordRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_reset_password(state, &collection_name, payload).await
}

/// Shortcut reset password endpoint: `POST /api/auth/reset-password` (defaults to `users` collection)
pub async fn reset_password_default(
    State(state): State<AppState>,
    Json(payload): Json<ResetPasswordRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col_name = payload
        .collection
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "users".to_string());
    handle_reset_password(state, &col_name, payload).await
}

async fn handle_reset_password(
    state: AppState,
    collection_name: &str,
    payload: ResetPasswordRequest,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let col = resolve_auth_collection(&state, collection_name).await?;

    let token = payload.token.trim();
    if token.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Reset token is required." })),
        ));
    }

    // Reset tokens are generated hex strings. Rejecting anything else also keeps LIKE
    // wildcards (`%`, `_`) out of the lookup pattern below.
    if token.len() > 128 || !token.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Invalid or expired password reset token." })),
        ));
    }

    if payload.password.len() < 6 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "New password must be at least 6 characters." })),
        ));
    }

    if let Some(ref confirm) = payload.password_confirm {
        if confirm != &payload.password {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": "Password confirmation does not match." })),
            ));
        }
    }

    let meta = get_table_metadata(&state.db, &col.name).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    if !meta.has_column("remember_token") {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Password reset is not supported for this collection." })),
        ));
    }

    let like_pattern = format!("reset:%:{}", token);
    let find_sql = format!(
        "SELECT * FROM `{}` WHERE `remember_token` LIKE ? LIMIT 1;",
        col.name
    );
    let find_params = vec![Val::from(&like_pattern)];

    let row = state
        .db
        .fetch_optional(&find_sql, &find_params)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": "Invalid or expired password reset token." })),
            )
        })?;

    let stored_rt = json_get_str(&row, "remember_token");
    let token_valid = stored_rt
        .strip_prefix("reset:")
        .and_then(|rest| rest.split_once(':'))
        .and_then(|(exp_str, tok)| {
            let exp = exp_str.parse::<i64>().ok()?;
            Some(tok == token && chrono::Utc::now().timestamp() <= exp)
        })
        .unwrap_or(false);

    if !token_valid {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Invalid or expired password reset token." })),
        ));
    }

    let user_id = json_get_str(&row, &meta.pk_column);
    let new_hash = hash_password(&payload.password).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;
    let rotated_token_key = generate_token_key();
    let now_iso = chrono::Utc::now().to_rfc3339();

    let mut set_parts = Vec::new();
    let mut params = Vec::new();

    if meta.has_column("passwordHash") {
        set_parts.push("`passwordHash` = ?");
        params.push(Val::from(&new_hash));
    }
    if meta.has_column("password") {
        set_parts.push("`password` = ?");
        params.push(Val::from(&new_hash));
    }
    if meta.has_column("tokenKey") {
        set_parts.push("`tokenKey` = ?");
        params.push(Val::from(&rotated_token_key));
    }
    if meta.has_column("remember_token") {
        set_parts.push("`remember_token` = ?");
        params.push(Val::Null);
    }
    if meta.has_updated {
        set_parts.push("`updated` = ?");
        params.push(Val::from(&now_iso));
    }

    params.push(Val::from(&user_id));
    let update_sql = format!(
        "UPDATE `{}` SET {} WHERE `{}` = ?;",
        col.name,
        set_parts.join(", "),
        meta.pk_column
    );
    state.db.execute(&update_sql, &params).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;
    delete_all_auth_sessions(&state.db, &col.id, &user_id).await;
    crate::core::auth::invalidate_session_cache(&user_id);

    // Asynchronously send notification that password was successfully reset if enabled in settings
    let notify_email = json_get_str(&row, "email");
    if !notify_email.is_empty() && notify_email.contains('@') {
        let db_clone = state.db.clone();
        tokio::spawn(async move {
            let config = crate::core::email::get_smtp_config(&db_clone).await;
            if config.enabled && config.events.password_changed {
                let (app_name, app_url) = crate::core::email::get_app_meta(&db_clone).await;
                let (subject, html) = crate::core::email::render_password_changed_email(
                    config.templates.password_changed.as_ref(),
                    &notify_email,
                    &app_name,
                    &app_url,
                );
                let _ = crate::core::email::send_email_with_config(&config, &notify_email, &subject, &html).await;
            }
        });
    }

    Ok(Json(json!({
        "message": "Password has been reset successfully."
    })))
}

/// Change password for currently logged-in user: `POST /api/collections/{collection}/change-password`
pub async fn change_password(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<ChangePasswordRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_change_password(state, &collection_name, headers, payload).await
}

/// Shortcut change password endpoint: `POST /api/auth/change-password`
pub async fn change_password_default(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<ChangePasswordRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col_name = payload
        .collection
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "users".to_string());
    handle_change_password(state, &col_name, headers, payload).await
}

async fn handle_change_password(
    state: AppState,
    collection_name: &str,
    headers: HeaderMap,
    payload: ChangePasswordRequest,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let claims = authenticate_headers(&headers)?.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "code": 401, "message": "Authentication required." })),
        )
    })?;
    check_session(&state, &headers).await?;

    let col = resolve_auth_collection(&state, collection_name).await?;
    verify_collection_claim(&claims, &col)?;

    if payload.new_password.len() < 6 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "New password must be at least 6 characters." })),
        ));
    }

    if let Some(ref confirm) = payload.password_confirm {
        if confirm != &payload.new_password {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": "Password confirmation does not match." })),
            ));
        }
    }

    let meta = get_table_metadata(&state.db, &col.name).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    let find_sql = format!(
        "SELECT * FROM `{}` WHERE `{}` = ? LIMIT 1;",
        col.name, meta.pk_column
    );
    let row = state
        .db
        .fetch_optional(&find_sql, &[Val::from(&claims.sub)])
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(json!({ "code": 404, "message": "Authenticated user record not found." })),
            )
        })?;

    let current_hash = {
        let h = json_get_str(&row, "passwordHash");
        if !h.is_empty() {
            h
        } else {
            json_get_str(&row, "password")
        }
    };

    if !verify_password(&payload.old_password, &current_hash) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Current password is incorrect." })),
        ));
    }

    let new_hash = hash_password(&payload.new_password).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;
    let rotated_token_key = generate_token_key();
    let now_iso = chrono::Utc::now().to_rfc3339();

    let mut set_parts = Vec::new();
    let mut params = Vec::new();

    if meta.has_column("passwordHash") {
        set_parts.push("`passwordHash` = ?");
        params.push(Val::from(&new_hash));
    }
    if meta.has_column("password") {
        set_parts.push("`password` = ?");
        params.push(Val::from(&new_hash));
    }
    if meta.has_column("tokenKey") {
        set_parts.push("`tokenKey` = ?");
        params.push(Val::from(&rotated_token_key));
    }
    if meta.has_updated {
        set_parts.push("`updated` = ?");
        params.push(Val::from(&now_iso));
    }

    params.push(Val::from(&claims.sub));
    let update_sql = format!(
        "UPDATE `{}` SET {} WHERE `{}` = ?;",
        col.name,
        set_parts.join(", "),
        meta.pk_column
    );
    state.db.execute(&update_sql, &params).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;
    delete_all_auth_sessions(&state.db, &col.id, &claims.sub).await;
    crate::core::auth::invalidate_session_cache(&claims.sub);
    crate::core::auth::prime_session_cache(
        Some(&col.id),
        &claims.sub,
        Some(rotated_token_key.clone()),
    );

    let new_token = create_jwt_with_key(
        &claims.sub,
        &claims.email,
        &claims.role,
        Some(col.id.clone()),
        crate::core::auth::refreshed_token_days(&claims),
        Some(&rotated_token_key),
    )
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    // Asynchronously send notification that password was updated if enabled in settings
    if !claims.email.is_empty() && claims.email.contains('@') {
        let notify_email = claims.email.clone();
        let db_clone = state.db.clone();
        tokio::spawn(async move {
            let config = crate::core::email::get_smtp_config(&db_clone).await;
            if config.enabled && config.events.password_changed {
                let (app_name, app_url) = crate::core::email::get_app_meta(&db_clone).await;
                let (subject, html) = crate::core::email::render_password_changed_email(
                    config.templates.password_changed.as_ref(),
                    &notify_email,
                    &app_name,
                    &app_url,
                );
                let _ = crate::core::email::send_email_with_config(&config, &notify_email, &subject, &html).await;
            }
        });
    }

    Ok(Json(json!({
        "message": "Password updated successfully.",
        "token": new_token
    })))
}

/// Get current user profile & refresh token: `GET/POST /api/collections/{collection}/auth-refresh` or `/me`
pub async fn auth_refresh(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_auth_refresh(state, Some(collection_name), headers).await
}

/// Shortcut current user profile & refresh token: `GET /api/auth/me` or `POST /api/auth/refresh`
pub async fn auth_refresh_default(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_auth_refresh(state, None, headers).await
}

async fn handle_auth_refresh(
    state: AppState,
    collection_override: Option<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let claims = authenticate_headers(&headers)?.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "code": 401, "message": "Authentication required." })),
        )
    })?;
    check_session(&state, &headers).await?;

    let col_lookup = collection_override
        .or_else(|| claims.collection_id.clone())
        .unwrap_or_else(|| "users".to_string());

    let col = resolve_auth_collection(&state, &col_lookup).await?;
    verify_collection_claim(&claims, &col)?;

    let record = get_record(&state.db, &col, &claims.sub)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(json!({ "code": 404, "message": "Authenticated user record not found." })),
            )
        })?;

    let status_str = match record.data.get("status") {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => if *b { "true".to_string() } else { "false".to_string() },
        _ => "active".to_string(),
    };
    if !status_str.is_empty()
        && !status_str.eq_ignore_ascii_case("active")
        && status_str != "1"
        && !status_str.eq_ignore_ascii_case("true")
    {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "code": 403,
                "message": format!("Account is currently '{}'.", status_str)
            })),
        ));
    }

    let email = record
        .data
        .get("email")
        .and_then(|v| v.as_str())
        .unwrap_or(&claims.email)
        .to_string();
    let role = record
        .data
        .get("role")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(&claims.role)
        .to_string();

    let token = create_jwt_with_session(
        &record.id,
        &email,
        &role,
        Some(col.id.clone()),
        crate::core::auth::refreshed_token_days(&claims),
        claims.tk.as_deref(),
        claims.ch.as_deref(),
    )
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    Ok(Json(json!({
        "token": token,
        "record": record
    })))
}

/// Logout endpoint: `POST /api/{collection}/logout` (rotates tokenKey & invalidates session)
pub async fn logout(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_logout(state, Some(collection_name), headers).await
}

/// Shortcut logout endpoint: `POST /api/auth/logout`
pub async fn logout_default(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_logout(state, None, headers).await
}

async fn handle_logout(
    state: AppState,
    collection_override: Option<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if let Some(claims) = authenticate_headers(&headers)? {
        if let Some(ref ch) = claims.ch {
            crate::core::auth::invalidate_session_cache_channel(
                claims.collection_id.as_deref(),
                &claims.sub,
                ch,
            );
            if let Some(ref cid) = claims.collection_id {
                delete_auth_session_channel(&state.db, cid, &claims.sub, ch).await;
            }
            return Ok(Json(json!({
                "success": true,
                "message": "Logged out successfully."
            })));
        }

        crate::core::auth::invalidate_session_cache(&claims.sub);
        let col_lookup = collection_override
            .or_else(|| claims.collection_id.clone())
            .unwrap_or_else(|| "users".to_string());

        if let Ok(col) = resolve_auth_collection(&state, &col_lookup).await {
            if verify_collection_claim(&claims, &col).is_err() {
                return Ok(Json(json!({
                    "success": true,
                    "message": "Logged out successfully."
                })));
            }
            if let Ok(meta) = get_table_metadata(&state.db, &col.name).await {
                if meta.has_column("tokenKey") {
                    let rotated = generate_token_key();
                    let sql = format!(
                        "UPDATE `{}` SET `tokenKey` = ? WHERE `{}` = ?;",
                        col.name, meta.pk_column
                    );
                    let _ = state
                        .db
                        .execute(&sql, &[Val::from(&rotated), Val::from(&claims.sub)])
                        .await;
                }
            }
        }
    }

    Ok(Json(json!({
        "success": true,
        "message": "Logged out successfully."
    })))
}

/// Update current user's profile: `PATCH / PUT /api/{collection}/me`
pub async fn update_profile(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<Map<String, Value>>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_update_profile(state, Some(collection_name), headers, payload).await
}

/// Shortcut update current user's profile: `PATCH / PUT /api/auth/me` or `/api/auth/profile`
pub async fn update_profile_default(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<Map<String, Value>>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_update_profile(state, None, headers, payload).await
}

async fn handle_update_profile(
    state: AppState,
    collection_override: Option<String>,
    headers: HeaderMap,
    mut payload: Map<String, Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let claims = authenticate_headers(&headers)?.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "code": 401, "message": "Authentication required." })),
        )
    })?;
    check_session(&state, &headers).await?;

    let col_lookup = collection_override
        .or_else(|| claims.collection_id.clone())
        .unwrap_or_else(|| "users".to_string());
    let col = resolve_auth_collection(&state, &col_lookup).await?;
    verify_collection_claim(&claims, &col)?;

    // Prevent non-admin users from escalating their own role, status, or verification state
    strip_privileged_fields_ci(
        &mut payload,
        claims.is_admin(),
        &["id", "tokenKey", "passwordHash", "password", "remember_token", "last_login_at"],
    );

    let record = crate::core::record::update_record(&state.db, &col, &claims.sub, payload)
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": format!("Failed to update profile: {}", e) })),
            )
        })?;

    if col.realtime {
        if let Ok(val) = serde_json::to_value(&record) {
            state.realtime.broadcast(RealtimeMessage::new("update", &col.name, val));
        }
    }

    Ok(Json(json!({
        "record": record,
        "message": "Profile updated successfully."
    })))
}

// =========================================================================
// EMAIL VERIFICATION (REQUEST, CONFIRM, MANUAL SUPERADMIN VERIFICATION)
// =========================================================================

/// Request email verification: `POST /api/{collection}/request-verification`
pub async fn request_verification(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Json(payload): Json<RequestVerificationRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_request_verification(state, &collection_name, payload).await
}

/// Shortcut request verification: `POST /api/auth/request-verification`
pub async fn request_verification_default(
    State(state): State<AppState>,
    Json(payload): Json<RequestVerificationRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col_name = payload
        .collection
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "users".to_string());
    handle_request_verification(state, &col_name, payload).await
}

async fn handle_request_verification(
    state: AppState,
    collection_name: &str,
    payload: RequestVerificationRequest,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let col = resolve_auth_collection(&state, collection_name).await?;
    let identity = if !payload.email.trim().is_empty() {
        payload.email.trim()
    } else {
        payload.identity.trim()
    };

    if identity.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Email or identity is required." })),
        ));
    }

    let find_sql = format!(
        "SELECT * FROM `{}` WHERE `email` = ? OR `username` = ? ORDER BY CASE WHEN `email` = ? THEN 0 ELSE 1 END LIMIT 1;",
        col.name
    );
    let row = state
        .db
        .fetch_optional(&find_sql, &[Val::from(identity), Val::from(identity), Val::from(identity)])
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;
    let Some(row) = row else {
        // Production: never reveal whether an account exists (user enumeration).
        if Env::is_production() {
            return Ok(Json(json!({
                "message": "If the account exists and is not verified, verification instructions have been sent to your email."
            })));
        }
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "code": 404, "message": "Account with that email/identity was not found." })),
        ));
    };

    let user_id = json_get_str(&row, "id");
    let email = json_get_str(&row, "email");
    let token_key = json_get_str(&row, "tokenKey");

    // Check if already verified
    let already_verified = row
        .get("verified")
        .map(|v| match v {
            Value::Bool(b) => *b,
            Value::Number(n) => n.as_i64().unwrap_or(0) == 1,
            Value::String(s) => s == "1" || s.eq_ignore_ascii_case("true"),
            _ => false,
        })
        .unwrap_or(false);

    if already_verified {
        return Ok(Json(json!({
            "message": "This account is already verified.",
            "email": email,
            "verified": true
        })));
    }

    // Generate verification JWT token valid for 7 days
    let verify_token = create_jwt_with_key(
        &user_id,
        &email,
        "verification",
        Some(col.id.clone()),
        7,
        Some(&token_key),
    )
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": format!("Failed to generate verification token: {}", e) })),
        )
    })?;

    let (_app_name, app_url) = crate::core::email::get_app_meta(&state.db).await;
    let base_url = app_url.trim_end_matches('/');
    let verify_url = format!("{}/api/auth/confirm-verification?token={}", base_url, verify_token);

    // Asynchronously dispatch verification email if SMTP enabled
    if !email.is_empty() && email.contains('@') {
        let recipient_email = email.clone();
        let token_str = verify_token.clone();
        let verify_url_str = verify_url.clone();
        let db_clone = state.db.clone();
        tokio::spawn(async move {
            let config = crate::core::email::get_smtp_config(&db_clone).await;
            if config.enabled && config.events.verification {
                let (app_name, app_url) = crate::core::email::get_app_meta(&db_clone).await;
                let (subject, html) = crate::core::email::render_verification_email(
                    config.templates.verification.as_ref(),
                    &recipient_email,
                    &token_str,
                    &verify_url_str,
                    &app_name,
                    &app_url,
                );
                let _ = crate::core::email::send_email_with_config(&config, &recipient_email, &subject, &html).await;
            }
        });
    }

    if !crate::core::auth::dev_secrets_visible() {
        return Ok(Json(json!({
            "message": "If the account exists and is not verified, verification instructions have been sent to your email."
        })));
    }

    Ok(Json(json!({
        "message": "Verification instructions generated and sent successfully.",
        "email": email,
        "token": verify_token,
        "verify_url": verify_url
    })))
}

/// Confirm verification via POST API: `POST /api/{collection}/confirm-verification`
pub async fn confirm_verification(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Json(payload): Json<ConfirmVerificationRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_confirm_verification(state, Some(&collection_name), &payload.token).await
}

/// Shortcut confirm verification via POST API: `POST /api/auth/confirm-verification`
pub async fn confirm_verification_default(
    State(state): State<AppState>,
    Json(payload): Json<ConfirmVerificationRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_confirm_verification(state, payload.collection.as_deref(), &payload.token).await
}

/// Direct click verification from email in web browser: `GET /api/auth/confirm-verification?token=...`
pub async fn confirm_verification_get(
    State(state): State<AppState>,
    Query(query): Query<ConfirmVerificationQuery>,
) -> impl IntoResponse {
    let (app_name, app_url) = crate::core::email::get_app_meta(&state.db).await;
    let token = query.token.trim();
    if token.is_empty() {
        return Html(render_verification_result_page(
            false,
            "Verification Token Missing",
            "No verification token was provided in the request link. Please check your verification email.",
            &app_name,
            &app_url,
        ));
    }

    match handle_confirm_verification(state, None, token).await {
        Ok(json_res) => {
            let email = json_res.0.get("email").and_then(|v| v.as_str()).unwrap_or("");
            let msg = if !email.is_empty() {
                format!(
                    "Your email address (<strong>{}</strong>) has been successfully verified! You may now sign in and access all features.",
                    crate::core::email::escape_html(email)
                )
            } else {
                "Your account email has been successfully verified! You may now sign in and access all features.".to_string()
            };
            Html(render_verification_result_page(
                true,
                "Email Successfully Verified! 🎉",
                &msg,
                &app_name,
                &app_url,
            ))
        }
        Err((_, err_json)) => {
            let err_msg = err_json.0.get("message").and_then(|v| v.as_str()).unwrap_or("Failed to verify account.");
            let escaped_err = crate::core::email::escape_html(err_msg);
            Html(render_verification_result_page(
                false,
                "Verification Failed",
                &escaped_err,
                &app_name,
                &app_url,
            ))
        }
    }
}

async fn handle_confirm_verification(
    state: AppState,
    collection_hint: Option<&str>,
    token: &str,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let claims = verify_jwt(token).map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": format!("Invalid or expired verification token: {}", e) })),
        )
    })?;

    if claims.role != "verification" {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Invalid token type. Verification token required." })),
        ));
    }

    let col_name = collection_hint
        .or_else(|| claims.collection_id.as_deref())
        .unwrap_or("users");

    let col = resolve_auth_collection(&state, col_name).await?;
    verify_collection_claim(&claims, &col)?;
    let meta = get_table_metadata(&state.db, &col.name).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    // Find the record by id (sub)
    let find_sql = format!("SELECT * FROM `{}` WHERE `{}` = ? LIMIT 1;", col.name, meta.pk_column);
    let row = state
        .db
        .fetch_optional(&find_sql, &[Val::from(&claims.sub)])
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(json!({ "code": 404, "message": "User record was not found." })),
            )
        })?;

    if let Some(ref expected_tk) = claims.tk {
        if meta.has_column("tokenKey") {
            let actual_tk = json_get_str(&row, "tokenKey");
            if !actual_tk.is_empty() && &actual_tk != expected_tk {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "code": 400, "message": "Verification token is no longer valid." })),
                ));
            }
        }
    }

    let now_iso = chrono::Utc::now().to_rfc3339();
    let now_epoch_ms = chrono::Utc::now().timestamp_millis();

    let mut set_clauses = vec!["`verified` = 1".to_string()];
    let mut params = Vec::new();

    if meta.has_column("email_verified_at") {
        set_clauses.push("`email_verified_at` = ?".to_string());
        params.push(Val::from(now_epoch_ms));
    }
    if meta.has_updated {
        set_clauses.push("`updated` = ?".to_string());
        params.push(Val::from(&now_iso));
    }
    if meta.has_updated_at {
        set_clauses.push("`updated_at` = ?".to_string());
        params.push(Val::from(&now_iso));
    }

    params.push(Val::from(&claims.sub));
    let update_sql = format!(
        "UPDATE `{}` SET {} WHERE `{}` = ?;",
        col.name,
        set_clauses.join(", "),
        meta.pk_column
    );

    state.db.execute(&update_sql, &params).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": format!("Failed to update verification status: {}", e) })),
        )
    })?;

    // Fetch updated record
    let updated_record = get_record(&state.db, &col, &claims.sub).await.ok().flatten();

    if col.realtime {
        if let Some(ref rec) = updated_record {
            if let Ok(val) = serde_json::to_value(rec) {
                state.realtime.broadcast(RealtimeMessage::new("update", &col.name, val));
            }
        }
    }

    Ok(Json(json!({
        "code": 200,
        "message": "Account email successfully verified.",
        "id": claims.sub,
        "email": claims.email,
        "verified": true,
        "record": updated_record
    })))
}

/// Manual verify or unverify user by superadmin:
/// `POST /api/{collection}/records/{id}/verify` or `POST /api/admins/users/{id}/verify`
pub async fn manual_verify_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((collection_name, id)): Path<(String, String)>,
    Json(payload): Json<ManualVerifyRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    require_admin(&state, &headers).await?;
    handle_manual_verify_user(state, &collection_name, &id, payload.verified).await
}

/// Shortcut manual verify for `users` collection by superadmin: `POST /api/admins/users/{id}/verify`
pub async fn manual_verify_user_default(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(payload): Json<ManualVerifyRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    require_admin(&state, &headers).await?;
    handle_manual_verify_user(state, "users", &id, payload.verified).await
}

async fn handle_manual_verify_user(
    state: AppState,
    collection_name: &str,
    id: &str,
    verified: bool,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let col = resolve_auth_collection(&state, collection_name).await?;
    let meta = get_table_metadata(&state.db, &col.name).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    // Check user exists
    let find_sql = format!("SELECT * FROM `{}` WHERE `{}` = ? LIMIT 1;", col.name, meta.pk_column);
    let row = state
        .db
        .fetch_optional(&find_sql, &[Val::from(id)])
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(json!({ "code": 404, "message": "User not found." })),
            )
        })?;

    let email = json_get_str(&row, "email");
    let now_iso = chrono::Utc::now().to_rfc3339();
    let now_epoch_ms = chrono::Utc::now().timestamp_millis();

    let mut set_clauses = vec![format!("`verified` = {}", if verified { 1 } else { 0 })];
    let mut params = Vec::new();

    if meta.has_column("email_verified_at") {
        if verified {
            set_clauses.push("`email_verified_at` = ?".to_string());
            params.push(Val::from(now_epoch_ms));
        } else {
            set_clauses.push("`email_verified_at` = NULL".to_string());
        }
    }
    if meta.has_updated {
        set_clauses.push("`updated` = ?".to_string());
        params.push(Val::from(&now_iso));
    }
    if meta.has_updated_at {
        set_clauses.push("`updated_at` = ?".to_string());
        params.push(Val::from(&now_iso));
    }

    params.push(Val::from(id));
    let update_sql = format!(
        "UPDATE `{}` SET {} WHERE `{}` = ?;",
        col.name,
        set_clauses.join(", "),
        meta.pk_column
    );

    state.db.execute(&update_sql, &params).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": format!("Failed to update user verification: {}", e) })),
        )
    })?;

    let updated_record = get_record(&state.db, &col, id).await.ok().flatten();
    if col.realtime {
        if let Some(ref rec) = updated_record {
            if let Ok(val) = serde_json::to_value(rec) {
                state.realtime.broadcast(RealtimeMessage::new("update", &col.name, val));
            }
        }
    }

    Ok(Json(json!({
        "code": 200,
        "message": if verified { "User verified successfully by administrator." } else { "User verification removed." },
        "id": id,
        "email": email,
        "verified": verified,
        "record": updated_record
    })))
}

/// Send verification email triggered manually by superadmin:
/// `POST /api/{collection}/records/{id}/send-verification` or `POST /api/admins/users/{id}/send-verification`
pub async fn admin_send_verification_email(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((collection_name, id)): Path<(String, String)>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    require_admin(&state, &headers).await?;
    handle_admin_send_verification(state, &collection_name, &id).await
}

/// Shortcut send verification email by superadmin for `users` collection
pub async fn admin_send_verification_email_default(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    require_admin(&state, &headers).await?;
    handle_admin_send_verification(state, "users", &id).await
}

async fn handle_admin_send_verification(
    state: AppState,
    collection_name: &str,
    id: &str,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let col = resolve_auth_collection(&state, collection_name).await?;
    let meta = get_table_metadata(&state.db, &col.name).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    let find_sql = format!("SELECT * FROM `{}` WHERE `{}` = ? LIMIT 1;", col.name, meta.pk_column);
    let row = state
        .db
        .fetch_optional(&find_sql, &[Val::from(id)])
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(json!({ "code": 404, "message": "User not found." })),
            )
        })?;

    let email = json_get_str(&row, "email");
    if email.is_empty() || !email.contains('@') {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "User does not have a valid email address." })),
        ));
    }

    let token_key = json_get_str(&row, "tokenKey");
    let verify_token = create_jwt_with_key(
        id,
        &email,
        "verification",
        Some(col.id.clone()),
        7,
        Some(&token_key),
    )
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": format!("Failed to generate verification token: {}", e) })),
        )
    })?;

    let (app_name, app_url) = crate::core::email::get_app_meta(&state.db).await;
    let base_url = app_url.trim_end_matches('/');
    let verify_url = format!("{}/api/auth/confirm-verification?token={}", base_url, verify_token);

    // Send email via SMTP
    let config = crate::core::email::get_smtp_config(&state.db).await;
    let (subject, html) = crate::core::email::render_verification_email(
        config.templates.verification.as_ref(),
        &email,
        &verify_token,
        &verify_url,
        &app_name,
        &app_url,
    );
    let email_sent = if config.enabled {
        crate::core::email::send_email_with_config(&config, &email, &subject, &html).await.is_ok()
    } else {
        false
    };

    Ok(Json(json!({
        "code": 200,
        "message": if email_sent {
            format!("Verification email dispatched successfully to {}.", email)
        } else {
            format!("Verification link generated. (SMTP is disabled or not configured; link: {})", verify_url)
        },
        "email": email,
        "email_sent": email_sent,
        "token": verify_token,
        "verify_url": verify_url
    })))
}

fn verify_collection_claim(
    claims: &crate::core::auth::Claims,
    col: &crate::core::schema::Collection,
) -> Result<(), (StatusCode, Json<Value>)> {
    if claims.is_admin() {
        return Ok(());
    }
    if claims.collection_id.as_deref() == Some(col.id.as_str()) {
        return Ok(());
    }
    Err((
        StatusCode::FORBIDDEN,
        Json(json!({
            "code": 403,
            "message": "Token does not belong to this auth collection."
        })),
    ))
}

pub(crate) fn strip_privileged_fields_ci(
    map: &mut Map<String, Value>,
    is_admin: bool,
    always_strip: &[&str],
) {
    map.retain(|k, _| {
        if always_strip.iter().any(|s| k.eq_ignore_ascii_case(s)) {
            return false;
        }
        if !is_admin
            && (k.eq_ignore_ascii_case("role")
                || k.eq_ignore_ascii_case("status")
                || k.eq_ignore_ascii_case("verified")
                || k.eq_ignore_ascii_case("email_verified_at")
                || k.eq_ignore_ascii_case("password_hash")
                || k.eq_ignore_ascii_case("passwordHash")
                || k.eq_ignore_ascii_case("token_key")
                || k.eq_ignore_ascii_case("tokenKey")
                || k.eq_ignore_ascii_case("reset_token")
                || k.eq_ignore_ascii_case("remember_token")
                || k.eq_ignore_ascii_case("last_login_at")
                || k.eq_ignore_ascii_case("created_by")
                || k.eq_ignore_ascii_case("updated_by"))
        {
            return false;
        }
        true
    });
}

fn render_verification_result_page(
    success: bool,
    title: &str,
    description_html: &str,
    app_name: &str,
    app_url: &str,
) -> String {
    let title = crate::core::email::escape_html(title);
    let app_name = crate::core::email::escape_html(app_name);
    let safe_url = if app_url.starts_with("http://") || app_url.starts_with("https://") {
        crate::core::email::escape_html(app_url)
    } else {
        "#".to_string()
    };
    let description = description_html;
    let app_url = safe_url;
    let icon_bg = if success { "#ecfdf5" } else { "#fff1f2" };
    let icon_svg = if success {
        r#"<svg style="width: 48px; height: 48px; color: #10b981;" fill="none" stroke="currentColor" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M5 13l4 4L19 7"></path></svg>"#
    } else {
        r#"<svg style="width: 48px; height: 48px; color: #f43f5e;" fill="none" stroke="currentColor" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M6 18L18 6M6 6l12 12"></path></svg>"#
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{title} - {app_name}</title>
  <style>
    body {{
      margin: 0;
      padding: 0;
      background-color: #f8fafc;
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
      color: #1e293b;
      display: flex;
      align-items: center;
      justify-content: center;
      min-height: 100vh;
    }}
    .card {{
      background: #ffffff;
      border: 1px solid #e2e8f0;
      border-radius: 24px;
      box-shadow: 0 10px 25px -5px rgba(0, 0, 0, 0.05), 0 8px 10px -6px rgba(0, 0, 0, 0.01);
      max-width: 480px;
      width: 90%;
      margin: 20px;
      padding: 40px 32px;
      text-align: center;
      box-sizing: border-box;
    }}
    .icon-wrapper {{
      width: 80px;
      height: 80px;
      margin: 0 auto 24px;
      border-radius: 50%;
      background-color: {icon_bg};
      display: flex;
      align-items: center;
      justify-content: center;
    }}
    h1 {{
      font-size: 24px;
      font-weight: 800;
      margin: 0 0 12px;
      color: #0f172a;
    }}
    p {{
      font-size: 14px;
      line-height: 1.6;
      color: #64748b;
      margin: 0 0 32px;
    }}
    .btn {{
      display: inline-block;
      background-color: #059669;
      color: #ffffff;
      font-weight: 700;
      font-size: 14px;
      text-decoration: none;
      padding: 12px 28px;
      border-radius: 12px;
      transition: background-color 0.15s ease;
    }}
    .btn:hover {{
      background-color: #047857;
    }}
    .footer {{
      margin-top: 32px;
      font-size: 12px;
      color: #94a3b8;
    }}
  </style>
</head>
<body>
  <div class="card">
    <div class="icon-wrapper">
      {icon_svg}
    </div>
    <h1>{title}</h1>
    <p>{description}</p>
    <div>
      <a href="{app_url}" class="btn">Return to {app_name} &rarr;</a>
    </div>
    <div class="footer">
      Powered by {app_name}
    </div>
  </div>
</body>
</html>"#
    )
}

#[derive(Deserialize)]
pub struct RequestOtpRequest {
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub identity: String,
    #[serde(default)]
    pub collection: Option<String>,
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
pub struct AuthWithOtpRequest {
    #[serde(alias = "otp_id", default)]
    pub otpId: String,
    #[serde(default)]
    pub password: String,
    #[serde(alias = "otp_code", default)]
    pub code: String,
    #[serde(alias = "mfa_id", default)]
    pub mfaId: Option<String>,
    #[serde(default)]
    pub remember: Option<bool>,
    #[serde(default)]
    pub collection: Option<String>,
    #[serde(rename = "deviceType", alias = "device_type", default)]
    pub device_type: Option<String>,
}

/// Auth methods discovery: `GET /api/collections/{collection}/auth-methods`
pub async fn auth_methods(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_auth_methods(state, &collection_name).await
}

/// Shortcut auth methods discovery: `GET /api/auth/methods` (defaults to `users` collection)
pub async fn auth_methods_default(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_auth_methods(state, "users").await
}

async fn handle_auth_methods(
    state: AppState,
    collection_name: &str,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let col = resolve_auth_collection(&state, collection_name).await?;
    let opts = col.effective_auth_options();

    let public_providers: Vec<Value> = opts
        .oauth2
        .providers
        .iter()
        .filter(|p| !p.name.trim().is_empty() && !p.client_id.trim().is_empty())
        .map(crate::core::oauth2::public_provider_json)
        .collect();

    Ok(Json(json!({
        "allowRegister": opts.allow_register,
        "requireEmailVerification": opts.require_email_verification,
        "sessionMode": crate::core::schema::normalize_session_mode(&opts.session_mode),
        "password": {
            "enabled": opts.password.enabled,
            "identityFields": opts.password.identity_fields,
        },
        "otp": {
            "enabled": opts.otp.enabled,
            "duration": opts.otp.duration.clamp(30, 3600),
            "length": opts.otp.length.clamp(4, 8),
        },
        "totp": {
            "enabled": opts.totp.enabled,
            "issuer": if opts.totp.issuer.trim().is_empty() {
                "PadiBase".to_string()
            } else {
                opts.totp.issuer.trim().to_string()
            },
        },
        "oauth2": {
            "enabled": opts.oauth2.enabled,
            "providers": public_providers,
        },
        "mfa": {
            "enabled": opts.mfa.enabled,
            "duration": opts.mfa.duration.clamp(60, 7200),
            "skipForOAuth2": opts.mfa.skip_for_oauth2,
        },
    })))
}

/// Request OTP code via email: `POST /api/collections/{collection}/request-otp`
pub async fn request_otp(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Json(payload): Json<RequestOtpRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_request_otp(state, &collection_name, payload).await
}

/// Shortcut request OTP code: `POST /api/auth/request-otp` (defaults to `users` collection)
pub async fn request_otp_default(
    State(state): State<AppState>,
    Json(payload): Json<RequestOtpRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col_name = payload
        .collection
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "users".to_string());
    handle_request_otp(state, &col_name, payload).await
}

async fn handle_request_otp(
    state: AppState,
    collection_name: &str,
    payload: RequestOtpRequest,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let col = resolve_auth_collection(&state, collection_name).await?;
    let opts = col.effective_auth_options();

    if !opts.otp.enabled {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "code": 403,
                "message": "OTP authentication is disabled for this table."
            })),
        ));
    }

    let email_or_id = if !payload.email.trim().is_empty() {
        payload.email.trim()
    } else {
        payload.identity.trim()
    };

    if email_or_id.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Email or identity is required." })),
        ));
    }

    let duration = opts.otp.duration.clamp(30, 3600);
    let length = opts.otp.length.clamp(4, 8);
    let find_sql = format!(
        "SELECT * FROM `{}` WHERE `email` = ? LIMIT 1;",
        col.name
    );
    let row = state
        .db
        .fetch_optional(&find_sql, &[Val::from(email_or_id)])
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    let Some(row) = row else {
        if Env::is_production() {
            return Ok(Json(json!({
                "otpId": crate::core::schema::generate_id(),
                "expiresIn": duration,
                "message": "If the account exists, a one-time password has been sent."
            })));
        }
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "code": 404, "message": "Account with that email was not found." })),
        ));
    };

    let record_id = json_get_str(&row, "id");
    let recipient_email = json_get_str(&row, "email");
    let otp_id = crate::core::schema::generate_id();
    let otp_code = generate_numeric_otp(length);
    let code_hash = hash_otp_code(&otp_id, &otp_code);
    let now_ts = chrono::Utc::now().timestamp();
    let expires_at = now_ts + duration as i64;
    let now_iso = chrono::Utc::now().to_rfc3339();

    // Opportunistically clean up expired OTP rows (throttled to at most once per 60s)
    if now_ts.saturating_sub(LAST_OTP_CLEANUP_TS.load(std::sync::atomic::Ordering::Relaxed)) >= 60 {
        LAST_OTP_CLEANUP_TS.store(now_ts, std::sync::atomic::Ordering::Relaxed);
        let _ = state
            .db
            .execute("DELETE FROM `_otps` WHERE `expires_at` < ?;", &[Val::Int(now_ts)])
            .await;
    }

    state
        .db
        .execute(
            "INSERT INTO `_otps` (`id`, `collection_id`, `record_id`, `code_hash`, `attempts`, `expires_at`, `created`) VALUES (?, ?, ?, ?, ?, ?, ?);",
            &[
                Val::from(&otp_id),
                Val::from(&col.id),
                Val::from(&record_id),
                Val::from(&code_hash),
                Val::Int(0),
                Val::Int(expires_at),
                Val::from(&now_iso),
            ],
        )
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    if !recipient_email.is_empty() && recipient_email.contains('@') {
        let email_clone = recipient_email.clone();
        let code_clone = otp_code.clone();
        let db_clone = state.db.clone();
        tokio::spawn(async move {
            let config = crate::core::email::get_smtp_config(&db_clone).await;
            if config.enabled && config.events.otp {
                let (app_name, app_url) = crate::core::email::get_app_meta(&db_clone).await;
                let (subject, html) = crate::core::email::render_otp_email(
                    config.templates.otp.as_ref(),
                    &email_clone,
                    &code_clone,
                    duration,
                    &app_name,
                    &app_url,
                );
                let _ = crate::core::email::send_email_with_config(
                    &config,
                    &email_clone,
                    &subject,
                    &html,
                )
                .await;
            }
        });
    }

    if crate::core::auth::dev_secrets_visible() {
        return Ok(Json(json!({
            "otpId": otp_id,
            "expiresIn": duration,
            "otpCode": otp_code,
            "message": "OTP generated successfully."
        })));
    }

    Ok(Json(json!({
        "otpId": otp_id,
        "expiresIn": duration,
        "message": "If the account exists, a one-time password has been sent."
    })))
}

/// Authenticate with OTP code: `POST /api/collections/{collection}/auth-with-otp`
pub async fn auth_with_otp(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<AuthWithOtpRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let channel = normalize_device_channel(payload.device_type.as_deref(), &headers);
    handle_auth_with_otp(state, &collection_name, payload, channel).await
}

/// Shortcut authenticate with OTP: `POST /api/auth/auth-with-otp` (defaults to `users` collection)
pub async fn auth_with_otp_default(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<AuthWithOtpRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col_name = payload
        .collection
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "users".to_string());
    let channel = normalize_device_channel(payload.device_type.as_deref(), &headers);
    handle_auth_with_otp(state, &col_name, payload, channel).await
}

async fn handle_auth_with_otp(
    state: AppState,
    collection_name: &str,
    payload: AuthWithOtpRequest,
    device_channel: String,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let col = resolve_auth_collection(&state, collection_name).await?;
    let opts = col.effective_auth_options();

    if !opts.otp.enabled {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "code": 403,
                "message": "OTP authentication is disabled for this table."
            })),
        ));
    }

    let otp_id = payload.otpId.trim();
    let code = if !payload.password.trim().is_empty() {
        payload.password.trim()
    } else {
        payload.code.trim()
    };
    if otp_id.is_empty() || code.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "otpId and OTP code are required." })),
        ));
    }

    let otp_row = state
        .db
        .fetch_optional(
            "SELECT `id`, `record_id`, `code_hash`, `attempts`, `expires_at` FROM `_otps` WHERE `id` = ? AND `collection_id` = ? LIMIT 1;",
            &[Val::from(otp_id), Val::from(&col.id)],
        )
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    let Some(otp_row) = otp_row else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Invalid or expired OTP code." })),
        ));
    };

    let now_ts = chrono::Utc::now().timestamp();
    let expires_at = otp_row
        .get("expires_at")
        .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok())))
        .unwrap_or(0);
    let attempts = otp_row
        .get("attempts")
        .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok())))
        .unwrap_or(0);

    if now_ts > expires_at || attempts >= 5 {
        let _ = state
            .db
            .execute("DELETE FROM `_otps` WHERE `id` = ?;", &[Val::from(otp_id)])
            .await;
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Invalid or expired OTP code." })),
        ));
    }

    let stored_hash = json_get_str(&otp_row, "code_hash");
    let expected_hash = hash_otp_code(otp_id, code);
    if !eq_ct(stored_hash.as_bytes(), expected_hash.as_bytes()) {
        if attempts + 1 >= 5 {
            let _ = state
                .db
                .execute("DELETE FROM `_otps` WHERE `id` = ?;", &[Val::from(otp_id)])
                .await;
        } else {
            let _ = state
                .db
                .execute(
                    "UPDATE `_otps` SET `attempts` = ? WHERE `id` = ?;",
                    &[Val::Int(attempts + 1), Val::from(otp_id)],
                )
                .await;
        }
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Invalid or expired OTP code." })),
        ));
    }

    // Single-use OTP: remove before issuing session
    let _ = state
        .db
        .execute("DELETE FROM `_otps` WHERE `id` = ?;", &[Val::from(otp_id)])
        .await;

    let record_id = json_get_str(&otp_row, "record_id");
    let meta = get_table_metadata(&state.db, &col.name).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;
    let user_sql = format!(
        "SELECT * FROM `{}` WHERE `{}` = ? LIMIT 1;",
        col.name, meta.pk_column
    );
    let user_row = state
        .db
        .fetch_optional(&user_sql, &[Val::from(&record_id)])
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": "Account no longer exists." })),
            )
        })?;

    finalize_auth_or_mfa(&state, &col, &user_row, "otp", payload.mfaId.as_deref(), payload.remember, &device_channel).await
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
pub struct AuthWithOAuth2Request {
    pub provider: String,
    pub code: String,
    #[serde(alias = "code_verifier", default)]
    pub codeVerifier: Option<String>,
    #[serde(
        alias = "redirect_url",
        alias = "redirectUri",
        alias = "redirect_uri",
        default
    )]
    pub redirectUrl: String,
    #[serde(alias = "mfa_id", default)]
    pub mfaId: Option<String>,
    #[serde(default)]
    pub remember: Option<bool>,
    #[serde(default)]
    pub collection: Option<String>,
    #[serde(alias = "create_data", default)]
    pub createData: Option<Map<String, Value>>,
    #[serde(rename = "deviceType", alias = "device_type", default)]
    pub device_type: Option<String>,
}

/// Authenticate with OAuth2 authorization code: `POST /api/collections/{collection}/auth-with-oauth2`
pub async fn auth_with_oauth2(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<AuthWithOAuth2Request>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let channel = normalize_device_channel(payload.device_type.as_deref(), &headers);
    handle_auth_with_oauth2(state, &collection_name, payload, channel).await
}

/// Shortcut authenticate with OAuth2: `POST /api/auth/auth-with-oauth2` (defaults to `users` collection)
pub async fn auth_with_oauth2_default(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<AuthWithOAuth2Request>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col_name = payload
        .collection
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "users".to_string());
    let channel = normalize_device_channel(payload.device_type.as_deref(), &headers);
    handle_auth_with_oauth2(state, &col_name, payload, channel).await
}

async fn insert_external_auth_link(
    db: &crate::core::db::DbPool,
    collection_id: &str,
    record_id: &str,
    provider: &str,
    provider_id: &str,
) -> Result<(), (StatusCode, Json<Value>)> {
    let link_id = crate::core::schema::generate_id();
    let now_iso = chrono::Utc::now().to_rfc3339();
    db.execute(
        "INSERT INTO `_external_auths` (`id`, `collection_id`, `record_id`, `provider`, `provider_id`, `created`, `updated`) VALUES (?, ?, ?, ?, ?, ?, ?);",
        &[
            Val::from(&link_id),
            Val::from(collection_id),
            Val::from(record_id),
            Val::from(provider),
            Val::from(provider_id),
            Val::from(&now_iso),
            Val::from(&now_iso),
        ],
    )
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;
    Ok(())
}

async fn handle_auth_with_oauth2(
    state: AppState,
    collection_name: &str,
    payload: AuthWithOAuth2Request,
    device_channel: String,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let col = resolve_auth_collection(&state, collection_name).await?;
    let opts = col.effective_auth_options();

    if !opts.oauth2.enabled {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "code": 403,
                "message": "OAuth2 authentication is disabled for this table."
            })),
        ));
    }

    let provider_name = payload.provider.trim();
    let code = payload.code.trim();
    let redirect_url = payload.redirectUrl.trim();
    if provider_name.is_empty() || code.is_empty() || redirect_url.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "code": 400,
                "message": "provider, code, and redirectUrl are required."
            })),
        ));
    }

    let cfg = opts
        .oauth2
        .providers
        .iter()
        .find(|p| p.name.trim().eq_ignore_ascii_case(provider_name))
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "code": 400,
                    "message": format!("OAuth2 provider '{}' is not configured.", provider_name)
                })),
            )
        })?;

    let resolved = crate::core::oauth2::resolve_provider(cfg);
    if resolved.client_id.is_empty() || resolved.client_secret.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "code": 400,
                "message": format!("OAuth2 provider '{}' is missing clientId or clientSecret.", resolved.name)
            })),
        ));
    }

    let user_info = crate::core::oauth2::exchange_code_and_fetch_user(
        &resolved,
        code,
        redirect_url,
        payload.codeVerifier.as_deref(),
    )
    .await
    .map_err(|msg| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": msg })),
        )
    })?;

    let meta = get_table_metadata(&state.db, &col.name).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    let mut resolved_user_row: Option<Value> = None;
    let mut is_new = false;

    // Case A: Look up existing link in `_external_auths`
    let existing_link = state
        .db
        .fetch_optional(
            "SELECT `id`, `record_id` FROM `_external_auths` WHERE `collection_id` = ? AND `provider` = ? AND `provider_id` = ? LIMIT 1;",
            &[
                Val::from(&col.id),
                Val::from(&resolved.name),
                Val::from(&user_info.provider_id),
            ],
        )
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    if let Some(link_row) = existing_link {
        let link_id = json_get_str(&link_row, "id");
        let record_id = json_get_str(&link_row, "record_id");
        let user_sql = format!(
            "SELECT * FROM `{}` WHERE `{}` = ? LIMIT 1;",
            col.name, meta.pk_column
        );
        if let Some(u) = state
            .db
            .fetch_optional(&user_sql, &[Val::from(&record_id)])
            .await
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "code": 500, "message": e.to_string() })),
                )
            })?
        {
            resolved_user_row = Some(u);
        } else {
            // Stale link pointing to deleted user record
            let _ = state
                .db
                .execute(
                    "DELETE FROM `_external_auths` WHERE `id` = ?;",
                    &[Val::from(&link_id)],
                )
                .await;
        }
    }

    // Case B: Link to an existing account with matching verified email
    if resolved_user_row.is_none() && user_info.email_verified && !user_info.email.is_empty() {
        let find_email_sql = format!(
            "SELECT * FROM `{}` WHERE `email` = ? LIMIT 1;",
            col.name
        );
        if let Some(u) = state
            .db
            .fetch_optional(&find_email_sql, &[Val::from(&user_info.email)])
            .await
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "code": 500, "message": e.to_string() })),
                )
            })?
        {
            let record_id = json_get_str(&u, &meta.pk_column);
            insert_external_auth_link(
                &state.db,
                &col.id,
                &record_id,
                &resolved.name,
                &user_info.provider_id,
            )
            .await?;
            resolved_user_row = Some(u);
        }
    }

    // Case C: Create a brand-new user record and link it
    let user_row = match resolved_user_row {
        Some(u) => u,
        None => {
            let mut data = payload.createData.unwrap_or_default();
            strip_privileged_fields_ci(
                &mut data,
                false,
                &[
                    "passwordHash",
                    "remember_token",
                    "last_login_at",
                    "tokenKey",
                    "role",
                    "status",
                    "email_verified_at",
                ],
            );

            let email = if !user_info.email.is_empty() {
                user_info.email.clone()
            } else {
                format!("{}_{}@oauth.local", resolved.name, user_info.provider_id)
            };

            data.insert("email".to_string(), Value::String(email));
            data.insert("password".to_string(), Value::String(generate_token_key()));
            data.insert("tokenKey".to_string(), Value::String(generate_token_key()));
            if meta.has_column("role") {
                data.insert("role".to_string(), Value::String("user".to_string()));
            }
            if meta.has_column("status") {
                data.insert("status".to_string(), Value::String("active".to_string()));
            }
            if meta.has_column("name") && !user_info.name.is_empty() {
                data.insert("name".to_string(), Value::String(user_info.name.clone()));
            }
            if meta.has_column("avatar") && !user_info.avatar_url.is_empty() {
                data.insert(
                    "avatar".to_string(),
                    Value::String(user_info.avatar_url.clone()),
                );
            }
            if meta.has_column("username") && !user_info.username.is_empty() {
                let check_uname_sql = format!(
                    "SELECT `id` FROM `{}` WHERE `username` = ? LIMIT 1;",
                    col.name
                );
                let taken = state
                    .db
                    .fetch_optional(&check_uname_sql, &[Val::from(&user_info.username)])
                    .await
                    .ok()
                    .flatten()
                    .is_some();
                if !taken {
                    data.insert(
                        "username".to_string(),
                        Value::String(user_info.username.clone()),
                    );
                }
            }
            if meta.has_column("email_verified_at") && user_info.email_verified {
                data.insert(
                    "email_verified_at".to_string(),
                    Value::from(chrono::Utc::now().timestamp()),
                );
            }

            let created = create_record(&state.db, &col, data).await.map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "code": 400, "message": e.to_string() })),
                )
            })?;

            insert_external_auth_link(
                &state.db,
                &col.id,
                &created.id,
                &resolved.name,
                &user_info.provider_id,
            )
            .await?;

            is_new = true;
            let user_sql = format!(
                "SELECT * FROM `{}` WHERE `{}` = ? LIMIT 1;",
                col.name, meta.pk_column
            );
            state
                .db
                .fetch_optional(&user_sql, &[Val::from(&created.id)])
                .await
                .map_err(|e| {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "code": 500, "message": e.to_string() })),
                    )
                })?
                .ok_or_else(|| {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "code": 500, "message": "Failed to load newly created OAuth2 user." })),
                    )
                })?
        }
    };

    let Json(mut session_val) =
        finalize_auth_or_mfa(&state, &col, &user_row, "oauth2", payload.mfaId.as_deref(), payload.remember, &device_channel).await?;
    if let Some(obj) = session_val.as_object_mut() {
        obj.insert(
            "meta".to_string(),
            json!({
                "id": user_info.provider_id,
                "provider": resolved.name,
                "email": user_info.email,
                "name": user_info.name,
                "avatarUrl": user_info.avatar_url,
                "isNew": is_new,
                "rawUser": user_info.raw_user,
            }),
        );
    }
    Ok(Json(session_val))
}

#[derive(Deserialize)]
pub struct TotpCodeRequest {
    #[serde(alias = "password", default)]
    pub code: String,
}

#[derive(Deserialize)]
pub struct TotpDisableRequest {
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
pub struct AuthWithTotpRequest {
    #[serde(alias = "mfa_id", default)]
    pub mfaId: Option<String>,
    #[serde(default)]
    pub identity: String,
    #[serde(default)]
    pub email: String,
    #[serde(alias = "password", default)]
    pub code: String,
    #[serde(default)]
    pub remember: Option<bool>,
    #[serde(default)]
    pub collection: Option<String>,
    #[serde(rename = "deviceType", alias = "device_type", default)]
    pub device_type: Option<String>,
}

async fn require_authenticated_auth_user(
    state: &AppState,
    collection_name: &str,
    headers: &HeaderMap,
) -> Result<(Collection, String, String), (StatusCode, Json<Value>)> {
    let claims = authenticate_headers(headers)?.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "code": 401, "message": "Authentication required." })),
        )
    })?;
    check_session(state, headers).await?;
    let col = resolve_auth_collection(state, collection_name).await?;
    verify_collection_claim(&claims, &col)?;
    Ok((col, claims.sub, claims.email))
}

/// Check TOTP enrollment status: `GET /api/collections/{collection}/totp/status`
pub async fn totp_status(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_totp_status(state, &collection_name, headers).await
}

pub async fn totp_status_default(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_totp_status(state, "users", headers).await
}

async fn handle_totp_status(
    state: AppState,
    collection_name: &str,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let (col, user_id, _email) =
        require_authenticated_auth_user(&state, collection_name, &headers).await?;
    let opts = col.effective_auth_options();

    let row = state
        .db
        .fetch_optional(
            "SELECT `verified` FROM `_totp_secrets` WHERE `collection_id` = ? AND `record_id` = ? LIMIT 1;",
            &[Val::from(&col.id), Val::from(&user_id)],
        )
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    let verified = row
        .as_ref()
        .and_then(|r| r.get("verified"))
        .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok())))
        .unwrap_or(0)
        != 0;

    Ok(Json(json!({
        "available": opts.totp.enabled,
        "enabled": verified,
    })))
}

/// Start Google Authenticator / TOTP enrollment: `POST /api/collections/{collection}/totp/setup`
pub async fn totp_setup(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_totp_setup(state, &collection_name, headers).await
}

pub async fn totp_setup_default(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_totp_setup(state, "users", headers).await
}

async fn handle_totp_setup(
    state: AppState,
    collection_name: &str,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let (col, user_id, email) =
        require_authenticated_auth_user(&state, collection_name, &headers).await?;
    let opts = col.effective_auth_options();

    if !opts.totp.enabled {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "code": 403,
                "message": "Authenticator App (TOTP) is disabled for this table."
            })),
        ));
    }

    let existing = state
        .db
        .fetch_optional(
            "SELECT `id`, `verified` FROM `_totp_secrets` WHERE `collection_id` = ? AND `record_id` = ? LIMIT 1;",
            &[Val::from(&col.id), Val::from(&user_id)],
        )
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    if let Some(row) = existing {
        let verified = row
            .get("verified")
            .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok())))
            .unwrap_or(0)
            != 0;
        if verified {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "code": 400,
                    "message": "Authenticator app is already enabled. Disable it first to reconfigure."
                })),
            ));
        }
        // Remove previous unverified setup attempt
        let _ = state
            .db
            .execute(
                "DELETE FROM `_totp_secrets` WHERE `collection_id` = ? AND `record_id` = ? AND `verified` = 0;",
                &[Val::from(&col.id), Val::from(&user_id)],
            )
            .await;
    }

    let secret = crate::core::totp::generate_base32_secret();
    let issuer = if opts.totp.issuer.trim().is_empty() {
        "PadiBase".to_string()
    } else {
        opts.totp.issuer.trim().to_string()
    };
    let account = if !email.trim().is_empty() {
        email.trim().to_string()
    } else {
        user_id.clone()
    };
    let otpauth_url = crate::core::totp::build_otpauth_uri(&issuer, &account, &secret);
    let id = crate::core::schema::generate_id();
    let now_iso = chrono::Utc::now().to_rfc3339();

    state
        .db
        .execute(
            "INSERT INTO `_totp_secrets` (`id`, `collection_id`, `record_id`, `secret`, `verified`, `last_used_step`, `created`, `updated`) VALUES (?, ?, ?, ?, 0, 0, ?, ?);",
            &[
                Val::from(&id),
                Val::from(&col.id),
                Val::from(&user_id),
                Val::from(&secret),
                Val::from(&now_iso),
                Val::from(&now_iso),
            ],
        )
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    Ok(Json(json!({
        "secret": secret,
        "otpauthUrl": otpauth_url,
        "issuer": issuer,
        "account": account,
    })))
}

/// Confirm TOTP enrollment with first 6-digit code: `POST /api/collections/{collection}/totp/confirm`
pub async fn totp_confirm(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<TotpCodeRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_totp_confirm(state, &collection_name, headers, payload).await
}

pub async fn totp_confirm_default(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<TotpCodeRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_totp_confirm(state, "users", headers, payload).await
}

async fn handle_totp_confirm(
    state: AppState,
    collection_name: &str,
    headers: HeaderMap,
    payload: TotpCodeRequest,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let (col, user_id, _email) =
        require_authenticated_auth_user(&state, collection_name, &headers).await?;
    let opts = col.effective_auth_options();

    if !opts.totp.enabled {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "code": 403,
                "message": "Authenticator App (TOTP) is disabled for this table."
            })),
        ));
    }

    let row = state
        .db
        .fetch_optional(
            "SELECT `id`, `secret`, `verified` FROM `_totp_secrets` WHERE `collection_id` = ? AND `record_id` = ? LIMIT 1;",
            &[Val::from(&col.id), Val::from(&user_id)],
        )
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": "No pending TOTP setup found. Call /totp/setup first." })),
            )
        })?;

    let id = json_get_str(&row, "id");
    let secret = json_get_str(&row, "secret");
    let now_unix = chrono::Utc::now().timestamp().max(0) as u64;
    let Some(matched_step) = crate::core::totp::verify_totp(&secret, &payload.code, now_unix, 0)
    else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Invalid 6-digit authenticator code." })),
        ));
    };

    let now_iso = chrono::Utc::now().to_rfc3339();
    state
        .db
        .execute(
            "UPDATE `_totp_secrets` SET `verified` = 1, `last_used_step` = ?, `updated` = ? WHERE `id` = ?;",
            &[Val::Int(matched_step as i64), Val::from(&now_iso), Val::from(&id)],
        )
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    Ok(Json(json!({
        "enabled": true,
        "message": "Authenticator app enabled successfully."
    })))
}

/// Disable TOTP for current user (requires valid TOTP code OR current password): `POST /api/collections/{collection}/totp/disable`
pub async fn totp_disable(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<TotpDisableRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_totp_disable(state, &collection_name, headers, payload).await
}

pub async fn totp_disable_default(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<TotpDisableRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    handle_totp_disable(state, "users", headers, payload).await
}

async fn handle_totp_disable(
    state: AppState,
    collection_name: &str,
    headers: HeaderMap,
    payload: TotpDisableRequest,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let (col, user_id, _email) =
        require_authenticated_auth_user(&state, collection_name, &headers).await?;

    let code_opt = payload.code.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let pass_opt = payload.password.as_deref().filter(|s| !s.is_empty());
    if code_opt.is_none() && pass_opt.is_none() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "code": 400,
                "message": "Provide either a valid authenticator code or your current password to disable TOTP."
            })),
        ));
    }

    let mut authorized = false;

    if let Some(code) = code_opt {
        if let Some(row) = state
            .db
            .fetch_optional(
                "SELECT `secret`, `last_used_step` FROM `_totp_secrets` WHERE `collection_id` = ? AND `record_id` = ? AND `verified` = 1 LIMIT 1;",
                &[Val::from(&col.id), Val::from(&user_id)],
            )
            .await
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "code": 500, "message": e.to_string() })),
                )
            })?
        {
            let secret = json_get_str(&row, "secret");
            let last_step = row
                .get("last_used_step")
                .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok())))
                .unwrap_or(0);
            let now_unix = chrono::Utc::now().timestamp().max(0) as u64;
            if crate::core::totp::verify_totp(&secret, code, now_unix, last_step).is_some() {
                authorized = true;
            }
        }
    }

    if !authorized {
        if let Some(password) = pass_opt {
            let meta = get_table_metadata(&state.db, &col.name).await.map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "code": 500, "message": e.to_string() })),
                )
            })?;
            let sql = format!(
                "SELECT * FROM `{}` WHERE `{}` = ? LIMIT 1;",
                col.name, meta.pk_column
            );
            if let Some(user_row) = state
                .db
                .fetch_optional(&sql, &[Val::from(&user_id)])
                .await
                .map_err(|e| {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "code": 500, "message": e.to_string() })),
                    )
                })?
            {
                let hash = {
                    let h = json_get_str(&user_row, "passwordHash");
                    if !h.is_empty() {
                        h
                    } else {
                        json_get_str(&user_row, "password")
                    }
                };
                if verify_password(password, &hash) {
                    authorized = true;
                }
            }
        }
    }

    if !authorized {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "code": 401, "message": "Invalid authenticator code or password." })),
        ));
    }

    state
        .db
        .execute(
            "DELETE FROM `_totp_secrets` WHERE `collection_id` = ? AND `record_id` = ?;",
            &[Val::from(&col.id), Val::from(&user_id)],
        )
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    Ok(Json(json!({
        "enabled": false,
        "message": "Authenticator app disabled."
    })))
}

/// Authenticate with Google Authenticator / TOTP code (standalone or MFA step 2): `POST /api/collections/{collection}/auth-with-totp`
pub async fn auth_with_totp(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<AuthWithTotpRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let channel = normalize_device_channel(payload.device_type.as_deref(), &headers);
    handle_auth_with_totp(state, &collection_name, payload, channel).await
}

pub async fn auth_with_totp_default(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<AuthWithTotpRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col_name = payload
        .collection
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "users".to_string());
    let channel = normalize_device_channel(payload.device_type.as_deref(), &headers);
    handle_auth_with_totp(state, &col_name, payload, channel).await
}

async fn handle_auth_with_totp(
    state: AppState,
    collection_name: &str,
    payload: AuthWithTotpRequest,
    device_channel: String,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let col = resolve_auth_collection(&state, collection_name).await?;
    let opts = col.effective_auth_options();

    if !opts.totp.enabled {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "code": 403,
                "message": "Authenticator App (TOTP) is disabled for this table."
            })),
        ));
    }

    let code = payload.code.trim();
    if code.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "6-digit authenticator code is required." })),
        ));
    }

    let meta = get_table_metadata(&state.db, &col.name).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    let mfa_id_trimmed = payload.mfaId.as_deref().map(str::trim).unwrap_or("");
    let user_row = if !mfa_id_trimmed.is_empty() {
        let mfa_row = state
            .db
            .fetch_optional(
                "SELECT `record_id` FROM `_mfas` WHERE `id` = ? AND `collection_id` = ? LIMIT 1;",
                &[Val::from(mfa_id_trimmed), Val::from(&col.id)],
            )
            .await
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "code": 500, "message": e.to_string() })),
                )
            })?
            .ok_or_else(|| {
                (
                    StatusCode::UNAUTHORIZED,
                    Json(json!({ "code": 401, "message": "Invalid or expired MFA session." })),
                )
            })?;
        let record_id = json_get_str(&mfa_row, "record_id");
        let sql = format!(
            "SELECT * FROM `{}` WHERE `{}` = ? LIMIT 1;",
            col.name, meta.pk_column
        );
        state
            .db
            .fetch_optional(&sql, &[Val::from(&record_id)])
            .await
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "code": 500, "message": e.to_string() })),
                )
            })?
    } else {
        let login_id = if !payload.identity.trim().is_empty() {
            payload.identity.trim()
        } else {
            payload.email.trim()
        };
        if login_id.is_empty() {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": "identity/email or mfaId is required." })),
            ));
        }
        let sql = if meta.has_column("username") {
            format!(
                "SELECT * FROM `{}` WHERE `email` = ? OR `username` = ? ORDER BY CASE WHEN `email` = ? THEN 0 ELSE 1 END LIMIT 1;",
                col.name
            )
        } else {
            format!("SELECT * FROM `{}` WHERE `email` = ? LIMIT 1;", col.name)
        };
        let params: Vec<Val> = if meta.has_column("username") {
            vec![Val::from(login_id), Val::from(login_id), Val::from(login_id)]
        } else {
            vec![Val::from(login_id)]
        };
        state
            .db
            .fetch_optional(&sql, &params)
            .await
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "code": 500, "message": e.to_string() })),
                )
            })?
    };

    let Some(user_row) = user_row else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Invalid authenticator code or account." })),
        ));
    };

    let record_id = json_get_str(&user_row, &meta.pk_column);
    let totp_row = state
        .db
        .fetch_optional(
            "SELECT `id`, `secret`, `last_used_step` FROM `_totp_secrets` WHERE `collection_id` = ? AND `record_id` = ? AND `verified` = 1 LIMIT 1;",
            &[Val::from(&col.id), Val::from(&record_id)],
        )
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    let Some(totp_row) = totp_row else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Authenticator app is not enabled for this account." })),
        ));
    };

    let totp_id = json_get_str(&totp_row, "id");
    let secret = json_get_str(&totp_row, "secret");
    let last_step = totp_row
        .get("last_used_step")
        .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok())))
        .unwrap_or(0);
    let now_unix = chrono::Utc::now().timestamp().max(0) as u64;

    let Some(matched_step) = crate::core::totp::verify_totp(&secret, code, now_unix, last_step)
    else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Invalid or already used authenticator code." })),
        ));
    };

    let now_iso = chrono::Utc::now().to_rfc3339();
    state
        .db
        .execute(
            "UPDATE `_totp_secrets` SET `last_used_step` = ?, `updated` = ? WHERE `id` = ?;",
            &[
                Val::Int(matched_step as i64),
                Val::from(&now_iso),
                Val::from(&totp_id),
            ],
        )
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    finalize_auth_or_mfa(&state, &col, &user_row, "totp", payload.mfaId.as_deref(), payload.remember, &device_channel).await
}
