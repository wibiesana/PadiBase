use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde_json::json;

use crate::core::app::AppState;

pub async fn api_root() -> impl IntoResponse {
    Json(json!({
        "name": crate::core::env::Env::get_or("APP_NAME", "padiBase"),
        "description": "High performance Backend-as-a-Service written in Rust",
        "version": env!("CARGO_PKG_VERSION"),
        "status": "online",
        "app_env": crate::core::env::Env::get_or("APP_ENV", "development"),
        "is_production": crate::core::env::Env::is_production(),
    }))
}

pub async fn health_check(State(state): State<AppState>) -> impl IntoResponse {
    let db_ok = state.db.check_health_cached().await;
    let status = if db_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        status,
        Json(json!({
            "code": status.as_u16(),
            "message": if db_ok { "padiBase is healthy and running" } else { "Database connection check failed" },
            "data": {
                "version": env!("CARGO_PKG_VERSION"),
                "engine": "rust",
                "app_env": crate::core::env::Env::get_or("APP_ENV", "development"),
                "is_production": crate::core::env::Env::is_production(),
                "database": state.db.driver_name(),
                "database_connected": db_ok,
                "supported_databases": ["sqlite", "mysql", "mariadb", "postgres"]
            }
        })),
    )
}
