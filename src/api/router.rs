use axum::{
    body::Body,
    extract::{DefaultBodyLimit, Path, Request},
    http::{header, HeaderMap, Response, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Redirect},
    routing::{any, delete, get, patch, post, put},
    Json, Router,
};
use std::net::IpAddr;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::compression::{
    predicate::{NotForContentType, Predicate, SizeAbove},
    CompressionLayer,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::core::app::AppState;
use crate::core::response::padi_response_middleware;
use crate::ui::{serve_admin_ui, serve_favicon, serve_padi_public};

use super::{
    admins, api_collection, auth_records, backups, cron, files, functions, health, realtime,
    records, tables, transactions,
};

fn is_admin_ui_route(path: &str) -> bool {
    path == "/_padibase"
        || path.starts_with("/_padibase/")
        || path == "/dashboard"
        || path.starts_with("/dashboard/")
}

fn is_admin_api_route(path: &str) -> bool {
    if path.starts_with("/api/admins")
        || path.starts_with("/api/settings")
        || path.starts_with("/api/tables")
        || path.starts_with("/api/functions")
        || path.starts_with("/api/backups")
        || path.starts_with("/api/cron")
        || path.starts_with("/api/auth/verify-user/")
        || path.starts_with("/api/auth/send-verification/")
        || path == "/api/sql"
        || path.starts_with("/api/sql/")
        || path.starts_with("/api/api-collection")
        || path.starts_with("/api/export/api-collection")
        || path.ends_with("/api-collection")
        || path.ends_with("/export-api-collection")
    {
        return true;
    }
    if path == "/api/collections" || path.starts_with("/api/collections/") {
        let rest = path.strip_prefix("/api/collections").unwrap_or("");
        let segs: Vec<&str> = rest.trim_matches('/').split('/').filter(|s| !s.is_empty()).collect();
        if segs.len() <= 1 {
            return true;
        }
        return matches!(segs.get(1).copied(), Some("schema") | Some("sync") | Some("fields") | Some("truncate"));
    }
    false
}

fn parse_client_ip(req: &Request) -> Option<IpAddr> {
    crate::core::response::resolve_client_ip(req)
}

fn is_ip_in_allowlist(ip: IpAddr, allowlist: &str) -> bool {
    for raw in allowlist.split(',') {
        let entry = raw.trim();
        if entry.is_empty() {
            continue;
        }
        if entry == "*" {
            return true;
        }
        if entry.eq_ignore_ascii_case("localhost") || entry.eq_ignore_ascii_case("local") {
            if ip.is_loopback() {
                return true;
            }
            continue;
        }
        if let Ok(allowed_ip) = entry.parse::<IpAddr>() {
            if ip == allowed_ip {
                return true;
            }
        }
    }
    false
}

async fn admin_access_guard(req: Request, next: Next) -> Response<Body> {
    let path = req.uri().path();
    let is_ui = is_admin_ui_route(path);
    let is_admin = is_ui || is_admin_api_route(path);

    if is_ui {
        let ui_enabled_str = crate::core::env::Env::get_or("ADMIN_UI_ENABLED", "true");
        let ui_disabled = matches!(
            ui_enabled_str.trim().to_ascii_lowercase().as_str(),
            "false" | "0" | "no" | "off"
        );
        if ui_disabled {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "code": 404,
                    "message": "Admin UI is disabled on this server."
                })),
            )
                .into_response();
        }
    }

    if is_admin {
        let allowlist = crate::core::env::Env::get_or("ADMIN_ALLOWED_IPS", "");
        let trimmed = allowlist.trim();
        if !trimmed.is_empty() && trimmed != "*" {
            // Fail closed: an undeterminable IP must never bypass the allowlist.
            match parse_client_ip(&req) {
                Some(client_ip) if is_ip_in_allowlist(client_ip, trimmed) => {}
                Some(client_ip) => {
                    return (
                        StatusCode::FORBIDDEN,
                        Json(serde_json::json!({
                            "code": 403,
                            "message": format!("Access denied: IP '{}' is not in ADMIN_ALLOWED_IPS.", client_ip)
                        })),
                    )
                        .into_response();
                }
                None => {
                    return (
                        StatusCode::FORBIDDEN,
                        Json(serde_json::json!({
                            "code": 403,
                            "message": "Access denied: client IP could not be determined."
                        })),
                    )
                        .into_response();
                }
            }
        }
    }

    next.run(req).await
}

pub fn create_router(state: AppState) -> Router {
    let cors_origins = crate::core::env::Env::get_or("CORS_ALLOWED_ORIGINS", "*");
    let cors = if cors_origins.trim() == "*" || cors_origins.trim().is_empty() {
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any)
    } else {
        let origins: Vec<axum::http::HeaderValue> = cors_origins
            .split(',')
            .filter_map(|s| axum::http::HeaderValue::from_str(s.trim()).ok())
            .collect();
        CorsLayer::new()
            .allow_origin(origins)
            .allow_methods(Any)
            .allow_headers(Any)
    };

    Router::new()
        // API Root & Health check
        .route("/api", get(health::api_root))
        .route("/api/", get(health::api_root))
        .route("/api/health", get(health::health_check))
        // API Collection Export (Postman / REST Client)
        .route("/api/api-collection", get(api_collection::export_all))
        .route("/api/api-collection.json", get(api_collection::export_all))
        .route("/api/export/api-collection", get(api_collection::export_all))
        .route(
            "/api/{collection}/api-collection",
            get(api_collection::export_single),
        )
        .route(
            "/api/{collection}/export-api-collection",
            get(api_collection::export_single),
        )
        .route(
            "/api/collections/{collection}/api-collection",
            get(api_collection::export_single),
        )
        .route(
            "/api/collections/{collection}/export-api-collection",
            get(api_collection::export_single),
        )
        .route(
            "/api/tables/{collection}/api-collection",
            get(api_collection::export_single),
        )
        .route(
            "/api/tables/{collection}/export-api-collection",
            get(api_collection::export_single),
        )
        // Admins & Settings
        .route("/api/admins/has-admins", get(admins::has_admins))
        .route("/api/admins/auth-with-password", post(admins::auth_with_password))
        .route("/api/admins/auth-verify-2fa", post(admins::auth_verify_2fa))
        .route("/api/admins/2fa/status", get(admins::get_admin_2fa_status))
        .route("/api/admins/2fa/setup", post(admins::setup_admin_2fa))
        .route("/api/admins/2fa/verify-enable", post(admins::verify_enable_admin_2fa))
        .route("/api/admins/2fa/disable", post(admins::disable_admin_2fa))
        .route("/api/admins", get(admins::list_admins).post(admins::create_admin))
        .route("/api/admins/{id}", delete(admins::delete_admin))
        .route("/api/admins/users/{id}/verify", post(auth_records::manual_verify_user_default))
        .route("/api/admins/users/{id}/send-verification", post(auth_records::admin_send_verification_email_default))
        .route("/api/admins/cache/refresh", post(admins::refresh_cache))
        .route("/api/settings", get(admins::get_settings).patch(admins::update_settings).post(admins::update_settings))
        .route("/api/settings/test-email", post(admins::test_email))
        // Cron & Background Tasks
        .route("/api/cron/jobs", get(cron::list_jobs).post(cron::create_job))
        .route("/api/cron/jobs/{id}", patch(cron::update_job).delete(cron::delete_job))
        .route("/api/cron/jobs/{id}/run", post(cron::run_job_now))
        // Server-Side JS Functions (File-based ./padi_functions/*.js)
        .route(
            "/api/functions",
            get(functions::list_functions).post(functions::create_function),
        )
        .route("/api/functions/sync-types", post(functions::sync_types))
        .route("/api/functions/test/{*name}", post(functions::test_function))
        .route(
            "/api/functions/rename/{*name}",
            post(functions::rename_function).patch(functions::rename_function),
        )
        .route(
            "/api/functions/{*name}",
            get(functions::get_function)
                .put(functions::save_function)
                .delete(functions::delete_function),
        )
        .route("/api/fn/{*path}", any(functions::invoke_function))
        // Tables & Collections (dual routing: /api/tables and /api/collections)
        .route("/api/tables", get(tables::list).post(tables::create))
        .route("/api/tables/sync", post(tables::sync).get(tables::sync))
        .route("/api/tables/import", put(tables::import_collections))
        .route(
            "/api/tables/{name_or_id}",
            get(tables::get_one)
                .patch(tables::update)
                .delete(tables::delete),
        )
        .route("/api/tables/{name_or_id}/rename", post(tables::rename).patch(tables::rename))
        .route("/api/tables/{name_or_id}/indexes", get(tables::list_indexes))
        .route("/api/collections", get(tables::list).post(tables::create))
        .route("/api/collections/sync", post(tables::sync).get(tables::sync))
        .route("/api/collections/{name_or_id}/indexes", get(tables::list_indexes))
        .route("/api/collections/import", put(tables::import_collections))
        .route(
            "/api/collections/{name_or_id}",
            get(tables::get_one)
                .patch(tables::update)
                .delete(tables::delete),
        )
        .route("/api/collections/{name_or_id}/rename", post(tables::rename).patch(tables::rename))
        // Direct REST Routes (Cleanest & Padi Framework Standard): /api/{collection}, /api/{collection}/{id}, etc.
        .route(
            "/api/{collection}",
            get(records::list).post(records::create),
        )
        .route(
            "/api/{collection}/records",
            get(records::list).post(records::create),
        )
        .route(
            "/api/{collection}/all",
            get(records::all),
        )
        .route(
            "/api/{collection}/records/all",
            get(records::all),
        )
        .route(
            "/api/{collection}/count",
            get(records::count),
        )
        .route(
            "/api/{collection}/records/count",
            get(records::count),
        )
        .route(
            "/api/{collection}/first",
            get(records::first),
        )
        .route(
            "/api/{collection}/records/first",
            get(records::first),
        )
        .route(
            "/api/{collection}/delete-batch",
            post(records::delete_batch),
        )
        .route(
            "/api/{collection}/batch-delete",
            post(records::delete_batch),
        )
        .route(
            "/api/{collection}/records/delete-batch",
            post(records::delete_batch),
        )
        .route(
            "/api/{collection}/create-batch",
            post(records::create_batch),
        )
        .route(
            "/api/{collection}/batch-create",
            post(records::create_batch),
        )
        .route(
            "/api/{collection}/records/create-batch",
            post(records::create_batch),
        )
        .route(
            "/api/{collection}/{id}",
            get(records::get_one)
                .patch(records::update)
                .put(records::update)
                .delete(records::delete),
        )
        .route(
            "/api/{collection}/records/{id}",
            get(records::get_one)
                .patch(records::update)
                .put(records::update)
                .delete(records::delete),
        )
        .route(
            "/api/{collection}/export",
            get(records::export_records),
        )
        .route(
            "/api/{collection}/import",
            post(records::import_records),
        )
        .route(
            "/api/{collection}/auth-with-password",
            post(auth_records::auth_with_password),
        )
        .route(
            "/api/{collection}/auth-methods",
            get(auth_records::auth_methods),
        )
        .route(
            "/api/{collection}/request-otp",
            post(auth_records::request_otp),
        )
        .route(
            "/api/{collection}/auth-with-otp",
            post(auth_records::auth_with_otp),
        )
        .route(
            "/api/{collection}/auth-with-oauth2",
            post(auth_records::auth_with_oauth2),
        )
        .route(
            "/api/{collection}/totp/status",
            get(auth_records::totp_status),
        )
        .route(
            "/api/{collection}/totp/setup",
            post(auth_records::totp_setup),
        )
        .route(
            "/api/{collection}/totp/confirm",
            post(auth_records::totp_confirm),
        )
        .route(
            "/api/{collection}/totp/disable",
            post(auth_records::totp_disable),
        )
        .route(
            "/api/{collection}/auth-with-totp",
            post(auth_records::auth_with_totp),
        )
        .route(
            "/api/{collection}/login",
            post(auth_records::auth_with_password),
        )
        .route(
            "/api/{collection}/logout",
            post(auth_records::logout),
        )
        .route(
            "/api/{collection}/register",
            post(auth_records::register),
        )
        .route(
            "/api/{collection}/forgot-password",
            post(auth_records::forgot_password),
        )
        .route(
            "/api/{collection}/request-password-reset",
            post(auth_records::forgot_password),
        )
        .route(
            "/api/{collection}/reset-password",
            post(auth_records::reset_password),
        )
        .route(
            "/api/{collection}/confirm-password-reset",
            post(auth_records::reset_password),
        )
        .route(
            "/api/{collection}/request-verification",
            post(auth_records::request_verification),
        )
        .route(
            "/api/{collection}/confirm-verification",
            post(auth_records::confirm_verification),
        )
        .route(
            "/api/{collection}/records/{id}/verify",
            post(auth_records::manual_verify_user),
        )
        .route(
            "/api/{collection}/records/{id}/send-verification",
            post(auth_records::admin_send_verification_email),
        )
        .route(
            "/api/{collection}/change-password",
            post(auth_records::change_password),
        )
        .route(
            "/api/{collection}/auth-refresh",
            post(auth_records::auth_refresh).get(auth_records::auth_refresh),
        )
        .route(
            "/api/{collection}/me",
            get(auth_records::auth_refresh)
                .patch(auth_records::update_profile)
                .put(auth_records::update_profile),
        )
        .route(
            "/api/{collection}/profile",
            get(auth_records::auth_refresh)
                .patch(auth_records::update_profile)
                .put(auth_records::update_profile),
        )
        // Records (with /api/collections/ and /api/tables/ backwards-compatibility prefixes)
        .route(
            "/api/collections/{collection}/records",
            get(records::list).post(records::create),
        )
        .route(
            "/api/collections/{collection}/records/all",
            get(records::all),
        )
        .route(
            "/api/collections/{collection}/all",
            get(records::all),
        )
        .route(
            "/api/collections/{collection}/records/count",
            get(records::count),
        )
        .route(
            "/api/collections/{collection}/count",
            get(records::count),
        )
        .route(
            "/api/collections/{collection}/records/first",
            get(records::first),
        )
        .route(
            "/api/collections/{collection}/first",
            get(records::first),
        )
        .route(
            "/api/collections/{collection}/records/delete-batch",
            post(records::delete_batch),
        )
        .route(
            "/api/collections/{collection}/delete-batch",
            post(records::delete_batch),
        )
        .route(
            "/api/collections/{collection}/records/create-batch",
            post(records::create_batch),
        )
        .route(
            "/api/collections/{collection}/create-batch",
            post(records::create_batch),
        )
        .route(
            "/api/tables/{collection}/records",
            get(records::list).post(records::create),
        )
        .route(
            "/api/tables/{collection}/records/all",
            get(records::all),
        )
        .route(
            "/api/tables/{collection}/all",
            get(records::all),
        )
        .route(
            "/api/tables/{collection}/records/count",
            get(records::count),
        )
        .route(
            "/api/tables/{collection}/records/first",
            get(records::first),
        )
        .route(
            "/api/tables/{collection}/records/delete-batch",
            post(records::delete_batch),
        )
        .route(
            "/api/tables/{collection}/records/create-batch",
            post(records::create_batch),
        )
        .route(
            "/{collection}/all",
            get(records::all),
        )
        .route(
            "/api/collections/{collection}/records/{id}",
            get(records::get_one)
                .patch(records::update)
                .put(records::update)
                .delete(records::delete),
        )
        .route(
            "/api/collections/{collection}/export",
            get(records::export_records),
        )
        .route(
            "/api/collections/{collection}/import",
            post(records::import_records),
        )
        .route(
            "/api/tables/{collection}/records/{id}",
            get(records::get_one)
                .patch(records::update)
                .put(records::update)
                .delete(records::delete),
        )
        .route(
            "/api/tables/{collection}/export",
            get(records::export_records),
        )
        .route(
            "/api/tables/{collection}/import",
            post(records::import_records),
        )
        // Auth Tables & Collections (Login, Register, Forgot Password, Reset Password, Change Password, Me/Refresh)
        .route(
            "/api/collections/{collection}/auth-with-password",
            post(auth_records::auth_with_password),
        )
        .route(
            "/api/collections/{collection}/auth-methods",
            get(auth_records::auth_methods),
        )
        .route(
            "/api/collections/{collection}/request-otp",
            post(auth_records::request_otp),
        )
        .route(
            "/api/collections/{collection}/auth-with-otp",
            post(auth_records::auth_with_otp),
        )
        .route(
            "/api/collections/{collection}/auth-with-oauth2",
            post(auth_records::auth_with_oauth2),
        )
        .route(
            "/api/collections/{collection}/totp/status",
            get(auth_records::totp_status),
        )
        .route(
            "/api/collections/{collection}/totp/setup",
            post(auth_records::totp_setup),
        )
        .route(
            "/api/collections/{collection}/totp/confirm",
            post(auth_records::totp_confirm),
        )
        .route(
            "/api/collections/{collection}/totp/disable",
            post(auth_records::totp_disable),
        )
        .route(
            "/api/collections/{collection}/auth-with-totp",
            post(auth_records::auth_with_totp),
        )
        .route(
            "/api/collections/{collection}/login",
            post(auth_records::auth_with_password),
        )
        .route(
            "/api/collections/{collection}/logout",
            post(auth_records::logout),
        )
        .route(
            "/api/collections/{collection}/register",
            post(auth_records::register),
        )
        .route(
            "/api/collections/{collection}/forgot-password",
            post(auth_records::forgot_password),
        )
        .route(
            "/api/collections/{collection}/request-password-reset",
            post(auth_records::forgot_password),
        )
        .route(
            "/api/collections/{collection}/reset-password",
            post(auth_records::reset_password),
        )
        .route(
            "/api/collections/{collection}/confirm-password-reset",
            post(auth_records::reset_password),
        )
        .route(
            "/api/collections/{collection}/request-verification",
            post(auth_records::request_verification),
        )
        .route(
            "/api/collections/{collection}/confirm-verification",
            post(auth_records::confirm_verification),
        )
        .route(
            "/api/collections/{collection}/records/{id}/verify",
            post(auth_records::manual_verify_user),
        )
        .route(
            "/api/collections/{collection}/records/{id}/send-verification",
            post(auth_records::admin_send_verification_email),
        )
        .route(
            "/api/collections/{collection}/change-password",
            post(auth_records::change_password),
        )
        .route(
            "/api/collections/{collection}/auth-refresh",
            post(auth_records::auth_refresh).get(auth_records::auth_refresh),
        )
        .route(
            "/api/collections/{collection}/me",
            get(auth_records::auth_refresh)
                .patch(auth_records::update_profile)
                .put(auth_records::update_profile),
        )
        // Aliases for /api/tables/{table}/...
        .route(
            "/api/tables/{collection}/auth-with-password",
            post(auth_records::auth_with_password),
        )
        .route(
            "/api/tables/{collection}/auth-methods",
            get(auth_records::auth_methods),
        )
        .route(
            "/api/tables/{collection}/request-otp",
            post(auth_records::request_otp),
        )
        .route(
            "/api/tables/{collection}/auth-with-otp",
            post(auth_records::auth_with_otp),
        )
        .route(
            "/api/tables/{collection}/auth-with-oauth2",
            post(auth_records::auth_with_oauth2),
        )
        .route(
            "/api/tables/{collection}/totp/status",
            get(auth_records::totp_status),
        )
        .route(
            "/api/tables/{collection}/totp/setup",
            post(auth_records::totp_setup),
        )
        .route(
            "/api/tables/{collection}/totp/confirm",
            post(auth_records::totp_confirm),
        )
        .route(
            "/api/tables/{collection}/totp/disable",
            post(auth_records::totp_disable),
        )
        .route(
            "/api/tables/{collection}/auth-with-totp",
            post(auth_records::auth_with_totp),
        )
        .route(
            "/api/tables/{collection}/login",
            post(auth_records::auth_with_password),
        )
        .route(
            "/api/tables/{collection}/logout",
            post(auth_records::logout),
        )
        .route(
            "/api/tables/{collection}/register",
            post(auth_records::register),
        )
        .route(
            "/api/tables/{collection}/forgot-password",
            post(auth_records::forgot_password),
        )
        .route(
            "/api/tables/{collection}/request-password-reset",
            post(auth_records::forgot_password),
        )
        .route(
            "/api/tables/{collection}/reset-password",
            post(auth_records::reset_password),
        )
        .route(
            "/api/tables/{collection}/confirm-password-reset",
            post(auth_records::reset_password),
        )
        .route(
            "/api/tables/{collection}/request-verification",
            post(auth_records::request_verification),
        )
        .route(
            "/api/tables/{collection}/confirm-verification",
            post(auth_records::confirm_verification),
        )
        .route(
            "/api/tables/{collection}/records/{id}/verify",
            post(auth_records::manual_verify_user),
        )
        .route(
            "/api/tables/{collection}/records/{id}/send-verification",
            post(auth_records::admin_send_verification_email),
        )
        .route(
            "/api/tables/{collection}/change-password",
            post(auth_records::change_password),
        )
        .route(
            "/api/tables/{collection}/auth-refresh",
            post(auth_records::auth_refresh).get(auth_records::auth_refresh),
        )
        .route(
            "/api/tables/{collection}/me",
            get(auth_records::auth_refresh)
                .patch(auth_records::update_profile)
                .put(auth_records::update_profile),
        )
        // Direct Auth Shortcuts (defaults to `users` collection)
        .route("/api/auth/login", post(auth_records::auth_with_password_default))
        .route("/api/auth/methods", get(auth_records::auth_methods_default))
        .route("/api/auth/request-otp", post(auth_records::request_otp_default))
        .route("/api/auth/auth-with-otp", post(auth_records::auth_with_otp_default))
        .route("/api/auth/auth-with-oauth2", post(auth_records::auth_with_oauth2_default))
        .route("/api/auth/totp/status", get(auth_records::totp_status_default))
        .route("/api/auth/totp/setup", post(auth_records::totp_setup_default))
        .route("/api/auth/totp/confirm", post(auth_records::totp_confirm_default))
        .route("/api/auth/totp/disable", post(auth_records::totp_disable_default))
        .route("/api/auth/auth-with-totp", post(auth_records::auth_with_totp_default))
        .route("/api/auth/logout", post(auth_records::logout_default))
        .route("/api/auth/register", post(auth_records::register_default))
        .route("/api/auth/forgot-password", post(auth_records::forgot_password_default))
        .route("/api/auth/reset-password", post(auth_records::reset_password_default))
        .route("/api/auth/request-verification", post(auth_records::request_verification_default))
        .route("/api/auth/confirm-verification", post(auth_records::confirm_verification_default).get(auth_records::confirm_verification_get))
        .route("/api/auth/verify-user/{id}", post(auth_records::manual_verify_user_default))
        .route("/api/auth/send-verification/{id}", post(auth_records::admin_send_verification_email_default))
        .route("/api/auth/change-password", post(auth_records::change_password_default))
        .route(
            "/api/auth/me",
            get(auth_records::auth_refresh_default)
                .post(auth_records::auth_refresh_default)
                .patch(auth_records::update_profile_default)
                .put(auth_records::update_profile_default),
        )
        .route(
            "/api/auth/profile",
            get(auth_records::auth_refresh_default)
                .patch(auth_records::update_profile_default)
                .put(auth_records::update_profile_default),
        )
        .route(
            "/api/auth/refresh",
            post(auth_records::auth_refresh_default).get(auth_records::auth_refresh_default),
        )
        // Atomic Database Transactions & Batch Operations
        .route("/api/transactions", post(transactions::execute_transaction))
        .route("/api/batch", post(transactions::execute_transaction))
        // Custom / Raw SQL Query & Execution (Admin Only)
        .route("/api/sql", post(transactions::execute_custom_sql))
        .route("/api/sql/query", post(transactions::execute_custom_sql))
        .route("/api/sql/execute", post(transactions::execute_custom_sql))
        // Realtime SSE
        .route("/api/realtime", get(realtime::realtime_sse))
        // File upload, download & storage explorer
        .route("/api/storage", get(files::list_storage))
        .route("/api/storage/files", get(files::list_storage))
        .route("/api/storage/buckets", get(files::list_storage).post(files::create_bucket))
        .route(
            "/api/storage/buckets/{bucket}",
            post(files::create_bucket_by_path).delete(files::delete_bucket),
        )
        .route(
            "/api/storage/{bucket}",
            post(files::upload_to_bucket),
        )
        .route(
            "/api/storage/{bucket}/{*path}",
            get(files::get_storage_file).delete(files::delete_storage_file),
        )
        .route(
            "/api/files/{bucket}",
            post(files::upload_to_bucket),
        )
        // System Backups
        .route("/api/backups", get(backups::list_backups).post(backups::create_backup))
        .route(
            "/api/backups/upload",
            post(backups::upload_backup)
                .layer(DefaultBodyLimit::max(backups::max_upload_bytes() + 2 * 1024 * 1024)),
        )
        .route(
            "/api/backups/{filename}",
            get(backups::download_backup).delete(backups::delete_backup),
        )
        .route("/api/backups/{filename}/restore", post(backups::restore_backup))
        // Admin UI Dashboard (_padibase)
        .route(
            "/_padibase",
            get(|| async { Redirect::permanent("/_padibase/") }),
        )
        .route(
            "/_padibase/",
            get(|h: HeaderMap| async move { serve_admin_ui(h, Path(Some("index.html".to_string()))).await }),
        )
        .route(
            "/_padibase/{*path}",
            get(|h: HeaderMap, Path(path): Path<String>| async move {
                serve_admin_ui(h, Path(Some(path))).await
            }),
        )
        // Backwards compatibility: redirect legacy /dashboard to /_padibase/
        .route(
            "/dashboard",
            get(|| async { Redirect::permanent("/_padibase/") }),
        )
        .route(
            "/dashboard/",
            get(|| async { Redirect::permanent("/_padibase/") }),
        )
        .route(
            "/dashboard/{*path}",
            get(|Path(path): Path<String>| async move {
                Redirect::permanent(&format!("/_padibase/{}", path))
            }),
        )
        .route(
            "/favicon.ico",
            get(serve_favicon),
        )
        .route(
            "/favicon.svg",
            get(serve_favicon),
        )
        .route(
            "/",
            get(serve_padi_public),
        )
        .fallback(serve_padi_public)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            padi_response_middleware,
        ))
        .layer(middleware::from_fn(admin_access_guard))
        .layer(DefaultBodyLimit::max(files::max_file_bytes() + 2 * 1024 * 1024))
        .layer(
            CompressionLayer::new().compress_when(
                SizeAbove::new(4096)
                    .and(NotForContentType::new("text/event-stream"))
                    .and(NotForContentType::IMAGES)
                    .and(NotForContentType::GRPC),
            ),
        )
        .layer(cors)
        .layer(CatchPanicLayer::custom(|err: Box<dyn std::any::Any + Send + 'static>| {
            let details = if let Some(s) = err.downcast_ref::<String>() {
                s.clone()
            } else if let Some(s) = err.downcast_ref::<&str>() {
                (*s).to_string()
            } else {
                "Unknown internal panic".to_string()
            };
            tracing::error!("Recovered from HTTP handler panic: {}", details);
            let body = serde_json::json!({
                "code": 500,
                "message": "Internal server error (recovered from unexpected failure)."
            })
            .to_string();
            Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body))
                .unwrap_or_else(|_| Response::new(Body::from("{\"code\":500}")))
        }))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
