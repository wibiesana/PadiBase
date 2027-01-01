use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::core::app::AppState;
use crate::core::auth::{burn_dummy_verify, create_jwt_with_key, require_admin, verify_password};
use crate::core::db::{get_system_settings, json_get_i64, json_get_str, save_system_settings, Val};

#[derive(Deserialize)]
pub struct AuthWithPasswordRequest {
    pub identity: String,
    pub password: String,
    /// `false` = short 1-day session, `true`/omitted = `ADMIN_JWT_EXPIRY_DAYS` (default 7).
    #[serde(default)]
    pub remember: Option<bool>,
}

#[derive(Serialize)]
pub struct AdminResponse {
    pub id: String,
    pub email: String,
    pub created: String,
    pub updated: String,
}

pub async fn auth_with_password(
    State(state): State<AppState>,
    Json(payload): Json<AuthWithPasswordRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let admin = match state
        .get_admin_by_email(payload.identity.trim())
        .await
        .map_err(|e| {
            tracing::error!("admin lookup failed: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": "Internal server error." })),
            )
        })? {
        Some(a) => a,
        None => {
            // Equalise timing with the "wrong password" path (anti user-enumeration)
            burn_dummy_verify(&payload.password);
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": "Failed to authenticate." })),
            ));
        }
    };

    if !verify_password(&payload.password, &admin.password_hash) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Failed to authenticate." })),
        ));
    }

    let token = create_jwt_with_key(
        &admin.id,
        &admin.email,
        "admin",
        None,
        crate::core::auth::admin_token_days(payload.remember),
        Some(&admin.token_key),
    )
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;
    crate::core::auth::prime_session_cache(None, &admin.id, Some(admin.token_key.clone()));

    Ok(Json(json!({
        "token": token,
        "admin": AdminResponse {
            id: admin.id,
            email: admin.email,
            created: admin.created,
            updated: admin.updated,
        }
    })))
}

pub async fn has_admins(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let has = state.has_admins().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    Ok(Json(json!({ "hasAdmins": has })))
}

pub async fn list_admins(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    require_admin(&state, &headers).await?;
    let rows = state
        .db
        .fetch_all(
            "SELECT `id`, `email`, `created`, `updated` FROM `_admins` ORDER BY `created` DESC",
            &[],
        )
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    let admins: Vec<AdminResponse> = rows
        .into_iter()
        .map(|r| AdminResponse {
            id: json_get_str(&r, "id"),
            email: json_get_str(&r, "email"),
            created: json_get_str(&r, "created"),
            updated: json_get_str(&r, "updated"),
        })
        .collect();

    Ok(Json(json!({
        "items": admins,
        "totalItems": admins.len()
    })))
}

#[derive(Deserialize)]
pub struct CreateAdminRequest {
    pub email: String,
    pub password: String,
}

pub async fn create_admin(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateAdminRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    // First-run bootstrap: the very first admin may be created anonymously.
    // Once any admin exists, a valid superuser token is mandatory.
    let has_any = state.has_admins().await.map_err(|e| {
        tracing::error!("has_admins failed: {}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": "Internal server error." })),
        )
    })?;
    if has_any {
        require_admin(&state, &headers).await?;
    }
    let email_ok = {
        let e = payload.email.trim();
        e.len() <= 254 && e.contains('@') && !e.contains(char::is_whitespace)
    };
    if !email_ok {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "A valid email address is required." })),
        ));
    }
    if payload.password.len() < 8 || payload.password.len() > 1024 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Password must be at least 8 characters long." })),
        ));
    }

    let admin = state
        .create_admin(&payload.email, &payload.password)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    // Asynchronously notify newly registered administrator via email if enabled in settings
    let db_clone = state.db.clone();
    let admin_email = admin.email.clone();
    tokio::spawn(async move {
        let config = crate::core::email::get_smtp_config(&db_clone).await;
        if config.enabled && config.events.admin_created {
            let target_email = {
                let custom = config.events.admin_created_to.trim();
                if custom.contains('@') {
                    custom.to_string()
                } else {
                    admin_email.clone()
                }
            };
            let (app_name, app_url) = crate::core::email::get_app_meta(&db_clone).await;
            let (subject, html) = crate::core::email::render_admin_created_email(
                config.templates.admin_created.as_ref(),
                &admin_email,
                &app_name,
                &app_url,
            );
            let _ = crate::core::email::send_email_with_config(&config, &target_email, &subject, &html).await;
        }
    });

    Ok((
        StatusCode::CREATED,
        Json(AdminResponse {
            id: admin.id,
            email: admin.email,
            created: admin.created,
            updated: admin.updated,
        }),
    ))
}

pub async fn delete_admin(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    require_admin(&state, &headers).await?;
    let count_row = state
        .db
        .fetch_one("SELECT COUNT(*) as `total` FROM `_admins`", &[])
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;
    let total = json_get_i64(&count_row, "total");
    if total <= 1 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Cannot delete the last remaining superuser account." })),
        ));
    }

    state
        .db
        .execute("DELETE FROM `_admins` WHERE `id` = ?", &[Val::from(&id)])
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    crate::core::auth::invalidate_session_cache(&id);

    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let settings = get_system_settings(&state.db).await.map_err(|e| {
        tracing::error!("load settings failed: {}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": "Internal server error." })),
        )
    })?;

    // Superusers get everything (SMTP credentials + read-only runtime_env included); anonymous callers only
    // receive non-sensitive public metadata.
    if require_admin(&state, &headers).await.is_ok() {
        use crate::core::env::Env;
        let is_truthy = |key: &str, default_val: bool| -> bool {
            match Env::get(key) {
                Some(v) => {
                    let s = v.trim().to_ascii_lowercase();
                    if s.is_empty() {
                        default_val
                    } else {
                        matches!(s.as_str(), "true" | "1" | "yes" | "on")
                    }
                }
                None => default_val,
            }
        };
        let smtp = crate::core::email::get_smtp_config(&state.db).await;
        let s3_active = crate::core::storage_s3::S3Client::from_env().is_some();
        let mut out = settings;
        if let Some(obj) = out.as_object_mut() {
            obj.remove("smtp");
            let mut runtime_env = serde_json::Map::new();
            for (k, v) in [
                ("app_env", json!(Env::get_or("APP_ENV", "development"))),
                ("app_host", json!(Env::get_or("APP_HOST", "127.0.0.1"))),
                ("app_port", json!(Env::get_or("APP_PORT", "8085"))),
                ("app_debug", json!(Env::is_debug())),
                ("response_format", json!(Env::get_or("RESPONSE_FORMAT", "full"))),
                ("auto_load_relations", json!(Env::auto_load_relations())),
                ("db_driver", json!(state.db.driver_name())),
                ("admin_ui_enabled", json!(is_truthy("ADMIN_UI_ENABLED", true))),
                ("admin_allowed_ips", json!(Env::get_or("ADMIN_ALLOWED_IPS", ""))),
                ("padi_public_enabled", json!(Env::padi_public_enabled())),
                ("padi_public_dir", json!(state.public_dir.to_string_lossy().to_string())),
                ("cors_allowed_origins", json!(Env::get_or("CORS_ALLOWED_ORIGINS", "*"))),
                ("security_headers", json!(is_truthy("SECURITY_HEADERS", true))),
                ("rate_limit_per_minute", json!(Env::get_int("RATE_LIMIT_PER_MINUTE", 0))),
                ("trust_proxy_hops", json!(Env::get_int("TRUST_PROXY_HOPS", 1))),
                ("jwt_expiry_days", json!(Env::get_int("JWT_EXPIRY_DAYS", 14))),
                ("jwt_remember_days", json!(Env::get_int("JWT_REMEMBER_DAYS", 30))),
                ("admin_jwt_expiry_days", json!(Env::get_int("ADMIN_JWT_EXPIRY_DAYS", 7))),
                ("realtime_redis_enabled", json!(!Env::get_or("REALTIME_REDIS_URL", "").trim().is_empty())),
                ("realtime_redis_channel", json!(Env::get_or("REALTIME_REDIS_CHANNEL", "padibase:realtime"))),
                ("storage_driver", json!(Env::get_or("STORAGE_DRIVER", "local"))),
                ("storage_dir", json!(state.storage_dir.to_string_lossy().to_string())),
                ("max_upload_mb", json!(Env::get_int("MAX_UPLOAD_MB", 50))),
                ("storage_max_total_mb", json!(Env::get_int("STORAGE_MAX_TOTAL_MB", 0))),
                ("s3_configured", json!(s3_active)),
                ("s3_endpoint", json!(Env::get_or("S3_ENDPOINT", ""))),
                ("s3_bucket", json!(Env::get_or("S3_BUCKET", ""))),
                ("s3_region", json!(Env::get_or("S3_REGION", "us-east-1"))),
                ("s3_prefix", json!(Env::get_or("S3_PREFIX", ""))),
                ("s3_force_path_style", json!(is_truthy("S3_FORCE_PATH_STYLE", true))),
                ("cron_enabled", json!(is_truthy("CRON_ENABLED", true))),
                ("cron_distributed_lock", json!(is_truthy("CRON_DISTRIBUTED_LOCK", true))),
                ("schema_cache_ttl_secs", json!(Env::schema_cache_ttl_ms() / 1000)),
                (
                    "smtp",
                    json!({
                        "enabled": smtp.enabled,
                        "host": smtp.host,
                        "port": smtp.port,
                        "username": smtp.username,
                        "password_configured": !smtp.password.is_empty(),
                        "encryption": smtp.encryption,
                        "auth_method": smtp.auth_method,
                        "ehlo_domain": smtp.ehlo_domain,
                        "from_name": smtp.from_name,
                        "from_address": smtp.from_address,
                    }),
                ),
                (
                    "email_template_defaults",
                    json!({
                        "welcome": crate::core::email::default_welcome_template(),
                        "forgot_password": crate::core::email::default_forgot_password_template(),
                        "password_changed": crate::core::email::default_password_changed_template(),
                        "admin_created": crate::core::email::default_admin_created_template(),
                        "verification": crate::core::email::default_verification_template(),
                        "otp": crate::core::email::default_otp_template(),
                    }),
                ),
            ] {
                runtime_env.insert(k.to_string(), v);
            }
            obj.insert("runtime_env".to_string(), serde_json::Value::Object(runtime_env));
        }
        return Ok(Json(out));
    }
    Ok(Json(json!({
        "meta": settings.get("meta").cloned().unwrap_or(json!({})),
        "roles": settings.get("roles").cloned().unwrap_or(json!([])),
    })))
}

pub async fn update_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(mut payload): Json<serde_json::Value>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    require_admin(&state, &headers).await?;
    if let Some(obj) = payload.as_object_mut() {
        obj.remove("runtime_env");
        obj.remove("smtp");
    }
    let updated = save_system_settings(&state.db, payload).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    let _ = crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await;

    Ok(Json(updated))
}

#[derive(Deserialize)]
pub struct TestEmailRequest {
    pub email: String,
    #[serde(default)]
    pub template: Option<String>,
}

pub async fn test_email(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<TestEmailRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    require_admin(&state, &headers).await?;
    let to = payload.email.trim();
    if to.is_empty() || !to.contains('@') {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "A valid recipient email address is required." })),
        ));
    }

    let config = crate::core::email::get_smtp_config(&state.db).await;
    if !config.enabled {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "SMTP is currently disabled. Please enable it in Mail Settings first." })),
        ));
    }
    if config.host.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "SMTP host is not configured." })),
        ));
    }

    let (app_name, app_url) = crate::core::email::get_app_meta(&state.db).await;
    let template_choice = payload.template.as_deref().unwrap_or("test").to_lowercase();

    let (subject, html_body) = match template_choice.as_str() {
        "welcome" => crate::core::email::render_welcome_email(
            config.templates.welcome.as_ref(),
            "Sample User",
            to,
            "users",
            &app_name,
            &app_url,
        ),
        "forgot_password" | "forgot" => crate::core::email::render_forgot_password_email(
            config.templates.forgot_password.as_ref(),
            to,
            "tkn_demo_987654321",
            &app_name,
            &app_url,
        ),
        "password_changed" | "reset" => crate::core::email::render_password_changed_email(
            config.templates.password_changed.as_ref(),
            to,
            &app_name,
            &app_url,
        ),
        "admin_created" | "admin" => crate::core::email::render_admin_created_email(
            config.templates.admin_created.as_ref(),
            to,
            &app_name,
            &app_url,
        ),
        "verification" | "verify" => crate::core::email::render_verification_email(
            config.templates.verification.as_ref(),
            to,
            "demo_verification_token_123456",
            &format!("{}/api/auth/confirm-verification?token=demo_token", app_url.trim_end_matches('/')),
            &app_name,
            &app_url,
        ),
        "otp" => crate::core::email::render_otp_email(
            config.templates.otp.as_ref(),
            to,
            "123456",
            180,
            &app_name,
            &app_url,
        ),
        _ => crate::core::email::render_test_email(to, &app_name, &app_url),
    };

    crate::core::email::send_email_with_config(&config, to, &subject, &html_body)
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "code": 400,
                    "message": format!("Failed to send test email: {}", e)
                })),
            )
        })?;

    Ok(Json(json!({
        "success": true,
        "message": format!("Test email ('{}') successfully sent to {}", template_choice, to)
    })))
}

/// POST /api/admins/cache/refresh - Clears schema/settings/cron & JS function caches,
/// regenerates AI context, and optionally re-prewarms schema cache without restarting the server.
pub async fn refresh_cache(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    require_admin(&state, &headers).await?;

    state.db.clear_all_schema_cache();
    let cleared_functions = crate::core::functions::clear_function_cache();

    let ai_context_synced = match crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await {
        Ok(()) => true,
        Err(e) => {
            tracing::warn!("Could not sync AI context during cache refresh: {}", e);
            false
        }
    };

    let prewarm_raw = crate::core::env::Env::get_or("SCHEMA_PREWARM", "true");
    let prewarm_enabled = !matches!(
        prewarm_raw.trim().to_ascii_lowercase().as_str(),
        "false" | "0" | "no" | "off"
    );
    if prewarm_enabled {
        crate::core::db::prewarm_schema_cache(&state.db).await;
    }

    Ok(Json(json!({
        "success": true,
        "message": "Schema, settings, cron, and JS function caches refreshed.",
        "clearedFunctions": cleared_functions,
        "aiContextSynced": ai_context_synced,
    })))
}

