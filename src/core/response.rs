//! Response formatting & Debug Profiler for PadiBase (ported from Padi Rust Api Framework)
//!
//! Formats JSON responses according to `RESPONSE_FORMAT` (`full` | `simple` | `raw`)
//! using lock-free cached config and zero-clone JSON envelope wrapping.

use axum::{
    body::{to_bytes, Body},
    extract::{ConnectInfo, Request, State},
    http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use super::app::AppState;
use super::db::REQUEST_QUERIES;
use super::env::{Env, ResponseFormat};

tokio::task_local! {
    pub static REQUEST_START: std::time::Instant;
}

struct RateBucket {
    count: u64,
    window_start: Instant,
}

static RATE_LIMITER: LazyLock<Mutex<HashMap<String, RateBucket>>> =
    LazyLock::new(|| Mutex::new(HashMap::with_capacity(256)));
const MAX_RATE_BUCKETS: usize = 16_384;

/// Resolve the real client IP.
///
/// Forwarding headers are only honoured when the TCP peer is a trusted proxy
/// (`TRUST_PROXY=true` or a loopback peer). `X-Forwarded-For` is read from the
/// RIGHT: the left-most entries are client-controlled and trivially spoofable,
/// while the right-most ones are appended by our own proxies.
/// `TRUST_PROXY_HOPS` (default 1) = number of trusted proxies in front of the app.
/// Returns `None` when the IP cannot be determined (callers must fail closed).
pub fn resolve_client_ip(req: &Request) -> Option<IpAddr> {
    let peer_ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ci| ci.0.ip());
    let trusted = Env::trust_proxy();

    if trusted {
        let headers = req.headers();
        if let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
            let hops = Env::get_int("TRUST_PROXY_HOPS", 1).clamp(1, 10) as usize;
            if let Some(ip) = xff
                .rsplit(',')
                .nth(hops - 1)
                .and_then(|s| s.trim().parse::<IpAddr>().ok())
            {
                return Some(ip);
            }
        }
        if let Some(xri) = headers.get("x-real-ip").and_then(|v| v.to_str().ok()) {
            if let Ok(ip) = xri.trim().parse::<IpAddr>() {
                return Some(ip);
            }
        }
    }
    peer_ip
}

fn extract_client_ip(req: &Request) -> String {
    resolve_client_ip(req)
        .map(|ip| ip.to_string())
        .unwrap_or_else(|| "unknown".to_string())
}

fn is_auth_sensitive_path(path: &str) -> bool {
    path.ends_with("/auth-with-password")
        || path.ends_with("/auth-verify-2fa")
        || path.ends_with("/2fa/verify-enable")
        || path.ends_with("/2fa/disable")
        || path.ends_with("/login")
        || path.ends_with("/register")
        || path.ends_with("/forgot-password")
        || path.ends_with("/request-password-reset")
        || path.ends_with("/reset-password")
        || path.ends_with("/confirm-password-reset")
        || path.ends_with("/change-password")
        || path.ends_with("/request-verification")
        || path.ends_with("/confirm-verification")
        || path.ends_with("/request-otp")
        || path.ends_with("/auth-with-otp")
        || path.ends_with("/auth-with-oauth2")
        || path.ends_with("/auth-with-totp")
        || path.ends_with("/totp/setup")
        || path.ends_with("/totp/confirm")
        || path.ends_with("/totp/disable")
}

/// Check rate limit for bucket key if `max_per_min > 0`. Returns `Ok((limit, remaining))` or `Err(retry_after_secs)`.
fn check_rate_limit(key: &str, max_per_min: u64) -> Result<(u64, u64), u64> {
    if max_per_min == 0 {
        return Ok((0, 0));
    }
    let now = Instant::now();
    let window = Duration::from_secs(60);
    let Ok(mut map) = RATE_LIMITER.lock() else {
        return Ok((max_per_min, max_per_min));
    };

    // Bounded cleanup so spoofed keys can never cause unbounded memory growth
    if map.len() >= 4096 {
        map.retain(|_, b| now.duration_since(b.window_start) < window);
        if map.len() >= MAX_RATE_BUCKETS {
            // Evict oldest 25% of buckets instead of wiping all active rate limits
            let evict_count = map.len() / 4;
            let mut entries: Vec<(String, Instant)> = map
                .iter()
                .map(|(k, b)| (k.clone(), b.window_start))
                .collect();
            entries.sort_by_key(|(_, ts)| *ts);
            for (k, _) in entries.into_iter().take(evict_count) {
                map.remove(&k);
            }
        }
    }

    let bucket = map.entry(key.to_string()).or_insert(RateBucket {
        count: 0,
        window_start: now,
    });

    let elapsed = now.duration_since(bucket.window_start);
    if elapsed >= window {
        bucket.count = 1;
        bucket.window_start = now;
        Ok((max_per_min, max_per_min.saturating_sub(1)))
    } else if bucket.count >= max_per_min {
        let retry_after = (60u64).saturating_sub(elapsed.as_secs()).max(1);
        Err(retry_after)
    } else {
        bucket.count += 1;
        Ok((max_per_min, max_per_min.saturating_sub(bucket.count)))
    }
}

#[inline]
fn apply_security_headers(headers: &mut HeaderMap, rate_info: Option<(u64, u64)>) {
    if Env::security_headers_enabled() {
        headers.insert(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        );
        headers.insert(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("SAMEORIGIN"),
        );
        headers.insert(
            header::REFERRER_POLICY,
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        );
        headers.insert(
            HeaderName::from_static("x-permitted-cross-domain-policies"),
            HeaderValue::from_static("none"),
        );
        if Env::is_production() {
            headers.insert(
                header::STRICT_TRANSPORT_SECURITY,
                HeaderValue::from_static("max-age=31536000; includeSubDomains"),
            );
        } else {
            headers.insert(
                HeaderName::from_static("x-powered-by"),
                HeaderValue::from_static("PadiBase"),
            );
        }
    }
    if let Some((limit, remaining)) = rate_info {
        if limit > 0 {
            if let Ok(v) = HeaderValue::from_str(&limit.to_string()) {
                headers.insert(HeaderName::from_static("x-ratelimit-limit"), v);
            }
            if let Ok(v) = HeaderValue::from_str(&remaining.to_string()) {
                headers.insert(HeaderName::from_static("x-ratelimit-remaining"), v);
            }
        }
    }
}

/// Get standardized UPPERCASE status/error code name (matching `padi_core::response::status_code_name`).
#[inline]
pub fn status_code_name(code: u16) -> &'static str {
    match code {
        201 => "CREATED",
        204 => "NO_CONTENT",
        400 => "BAD_REQUEST",
        401 => "UNAUTHORIZED",
        403 => "FORBIDDEN",
        404 => "NOT_FOUND",
        405 => "METHOD_NOT_ALLOWED",
        409 => "CONFLICT",
        422 => "VALIDATION_FAILED",
        429 => "TOO_MANY_REQUESTS",
        500 => "INTERNAL_SERVER_ERROR",
        502 => "BAD_GATEWAY",
        503 => "SERVICE_UNAVAILABLE",
        _ => "SUCCESS",
    }
}

/// Transform a JSON value into Padi Rust Api Framework response format (`full` | `simple` | `raw`)
/// using O(1) in-place moves instead of deep cloning.
pub fn format_padi_json(
    status: u16,
    raw: Value,
    db_driver: &str,
    elapsed_ms: f64,
    queries: &[super::db::QueryLog],
) -> Value {
    let format = Env::response_format();
    if format == ResponseFormat::Raw {
        return raw;
    }

    let is_success = status < 400;
    let code_name = status_code_name(status);
    let mut out = Map::with_capacity(8);

    if !is_success {
        let msg = raw
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("Error")
            .to_string();

        if format == ResponseFormat::Simple {
            out.insert("status".to_string(), json!("error"));
            out.insert("code".to_string(), json!(code_name));
            out.insert("message".to_string(), Value::String(msg));
        } else {
            out.insert("message".to_string(), Value::String(msg));
            out.insert("message_code".to_string(), json!(code_name));
            out.insert("success".to_string(), Value::Bool(false));
            out.insert("code".to_string(), json!(status));
        }

        // Preserve extra structured error fields (e.g. `mfaId`, `expiresIn`, `firstMethod` on 401 MFA).
        if let Value::Object(obj) = raw {
            for (k, v) in obj {
                if !out.contains_key(&k) {
                    out.insert(k, v);
                }
            }
        }
    } else if let Value::Object(mut obj) = raw {
        let is_paginated_list =
            obj.contains_key("items") && obj.contains_key("totalItems") && obj.contains_key("page");
        let is_simple_items_list = obj.contains_key("items") && !obj.contains_key("page");

        if format == ResponseFormat::Simple {
            out.insert("status".to_string(), json!("success"));
            out.insert("code".to_string(), json!(code_name));
            if is_paginated_list {
                let page = obj.get("page").and_then(|v| v.as_i64()).unwrap_or(1);
                let per_page = obj.get("perPage").and_then(|v| v.as_i64()).unwrap_or(30);
                let total = obj.get("totalItems").and_then(|v| v.as_i64()).unwrap_or(0);
                let last_page = obj.get("totalPages").and_then(|v| v.as_i64()).unwrap_or(1);
                let items = obj.remove("items").unwrap_or_else(|| json!([]));
                let len = items.as_array().map(|a| a.len() as i64).unwrap_or(0);
                let offset = (page - 1) * per_page;
                let from = if total > 0 { offset + 1 } else { 0 };
                let to = (offset + len).min(total);

                out.insert("item".to_string(), items);
                out.insert(
                    "meta".to_string(),
                    json!({
                        "current_page": page,
                        "per_page": per_page,
                        "total": total,
                        "last_page": last_page,
                        "from": from,
                        "to": to
                    }),
                );
            } else if is_simple_items_list {
                let items = obj.remove("items").unwrap_or_else(|| json!([]));
                out.insert("item".to_string(), items);
            } else {
                out.insert("item".to_string(), Value::Object(obj));
            }
        } else {
            // RESPONSE_FORMAT = full (Padi Rust default)
            let msg = obj
                .get("message")
                .and_then(|v| v.as_str())
                .unwrap_or("Success")
                .to_string();

            out.insert("message".to_string(), Value::String(msg));
            out.insert("message_code".to_string(), json!(code_name));
            out.insert("success".to_string(), Value::Bool(true));

            if is_paginated_list {
                let page = obj.get("page").and_then(|v| v.as_i64()).unwrap_or(1);
                let per_page = obj.get("perPage").and_then(|v| v.as_i64()).unwrap_or(30);
                let total = obj.get("totalItems").and_then(|v| v.as_i64()).unwrap_or(0);
                let last_page = obj.get("totalPages").and_then(|v| v.as_i64()).unwrap_or(1);
                let items = obj.remove("items").unwrap_or_else(|| json!([]));
                let len = items.as_array().map(|a| a.len() as i64).unwrap_or(0);
                let offset = (page - 1) * per_page;
                let from = if total > 0 { offset + 1 } else { 0 };
                let to = (offset + len).min(total);

                out.insert("item".to_string(), items);
                out.insert(
                    "meta".to_string(),
                    json!({
                        "current_page": page,
                        "per_page": per_page,
                        "total": total,
                        "last_page": last_page,
                        "from": from,
                        "to": to
                    }),
                );
            } else if is_simple_items_list {
                let items = obj.remove("items").unwrap_or_else(|| json!([]));
                out.insert("item".to_string(), items);
            } else {
                out.insert("item".to_string(), Value::Object(obj));
            }
        }
    } else if format == ResponseFormat::Simple {
        out.insert("status".to_string(), json!("success"));
        out.insert("code".to_string(), json!(code_name));
        out.insert("item".to_string(), raw);
    } else {
        out.insert("message".to_string(), json!("Success"));
        out.insert("message_code".to_string(), json!(code_name));
        out.insert("success".to_string(), Value::Bool(true));
        out.insert("item".to_string(), raw);
    }

    // Attach `debug` block in development / debug mode (matching Padi Rust Api Framework)
    if Env::is_debug() {
        let app_env = if Env::is_production() {
            "production"
        } else {
            "development"
        };
        out.insert(
            "debug".to_string(),
            json!({
                "env": app_env,
                "database": db_driver,
                "execution_time": format!("{:.2}ms", elapsed_ms),
                "queries_count": queries.len(),
                "queries": queries,
                "timestamp": chrono::Utc::now().to_rfc3339(),
            }),
        );
    }

    Value::Object(out)
}

/// Axum middleware that profiles request execution time & SQL queries and wraps JSON responses in Padi Rust format.
pub async fn padi_response_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path();
    let is_ui_asset = path == "/"
        || path == "/_padibase"
        || path.starts_with("/_padibase/")
        || path == "/dashboard"
        || path.starts_with("/dashboard/")
        || path == "/favicon.ico"
        || path == "/favicon.svg";
    if is_ui_asset {
        let mut res = next.run(req).await;
        apply_security_headers(res.headers_mut(), None);
        return res;
    }

    let override_match = super::functions::match_override_function(
        req.method().as_str(),
        path,
    );
    let is_api_route = path.starts_with("/api") || path.ends_with("/all");
    if override_match.is_none() && !is_api_route {
        // Static/SPA requests (e.g. padi_public) bypass API rate-limiter and session checks
        let mut res = next.run(req).await;
        apply_security_headers(res.headers_mut(), None);
        return res;
    }

    let is_api_collection_export = path == "/api/api-collection"
        || path == "/api/api-collection.json"
        || path == "/api/export/api-collection"
        || path.ends_with("/api-collection")
        || path.ends_with("/export-api-collection");

    // Fast in-memory IP Rate Limiting (matching Padi Framework rate limiter) + dedicated auth brute-force guard
    let global_limit = Env::rate_limit_per_minute() as u64;
    let is_auth_ep = is_auth_sensitive_path(path);
    let auth_limit = if is_auth_ep {
        Env::auth_rate_limit_per_minute()
    } else {
        0
    };
    let effective_limit = if auth_limit > 0 && (global_limit == 0 || auth_limit < global_limit) {
        auth_limit
    } else {
        global_limit
    };
    let rate_info = if effective_limit > 0 {
        let ip = extract_client_ip(&req);
        let bucket_key = if is_auth_ep && effective_limit == auth_limit {
            format!("auth:{}", ip)
        } else {
            ip
        };
        match check_rate_limit(&bucket_key, effective_limit) {
            Ok(info) => Some(info),
            Err(retry_after) => {
                let err_json = format_padi_json(
                    429,
                    json!({
                        "code": 429,
                        "message": "Too many requests. Please slow down."
                    }),
                    state.db.driver_name(),
                    0.0,
                    &[],
                );
                let mut res = (StatusCode::TOO_MANY_REQUESTS, axum::Json(err_json)).into_response();
                apply_security_headers(res.headers_mut(), Some((effective_limit, 0)));
                if let Ok(v) = HeaderValue::from_str(&retry_after.to_string()) {
                    res.headers_mut().insert(header::RETRY_AFTER, v);
                }
                return res;
            }
        }
    } else {
        None
    };

    let debug_enabled = Env::is_debug();
    let start_opt = if debug_enabled {
        Some(std::time::Instant::now())
    } else {
        None
    };

    let db_driver = state.db.driver_name();
    let is_logout = path.ends_with("/logout");
    let has_auth_hdr = req.headers().contains_key(header::AUTHORIZATION);
    let state_for_auth = state.clone();

    let exec_with_auth = async move {
        if has_auth_hdr && !is_logout {
            let auth_state = match super::auth::resolve_request_auth_state(
                &state_for_auth,
                req.headers(),
                false,
            )
            .await
            {
                Ok(st) => st,
                Err((status, axum::Json(err_val))) => {
                    let formatted =
                        format_padi_json(status.as_u16(), err_val, db_driver, 0.0, &[]);
                    let mut res = (status, axum::Json(formatted)).into_response();
                    apply_security_headers(res.headers_mut(), rate_info);
                    return res;
                }
            };
            super::auth::REQUEST_AUTH_STATE
                .scope(auth_state, async move {
                    if let Some((fn_name, file_path, path_params)) = override_match {
                        crate::api::functions::run_override_function_request(
                            state,
                            fn_name,
                            file_path,
                            path_params,
                            req,
                        )
                        .await
                    } else {
                        next.run(req).await
                    }
                })
                .await
        } else if let Some((fn_name, file_path, path_params)) = override_match {
            crate::api::functions::run_override_function_request(
                state,
                fn_name,
                file_path,
                path_params,
                req,
            )
            .await
        } else {
            next.run(req).await
        }
    };

    let (mut res, captured_queries) = if let Some(start) = start_opt {
        let queries = std::sync::Arc::new(std::sync::Mutex::new(Vec::with_capacity(4)));
        let q_clone = queries.clone();
        let r = REQUEST_QUERIES
            .scope(queries, async move {
                REQUEST_START.scope(start, exec_with_auth).await
            })
            .await;
        let logs = q_clone
            .lock()
            .map(|mut l| std::mem::take(&mut *l))
            .unwrap_or_default();
        (r, logs)
    } else {
        (exec_with_auth.await, Vec::new())
    };

    if is_api_collection_export {
        apply_security_headers(res.headers_mut(), rate_info);
        return res;
    }

    let format = Env::response_format();
    if format == ResponseFormat::Raw {
        apply_security_headers(res.headers_mut(), rate_info);
        return res;
    }

    let status = res.status();
    if status == StatusCode::NO_CONTENT {
        apply_security_headers(res.headers_mut(), rate_info);
        return res;
    }

    // Skip SSE streams or file attachments
    let is_attachment = res
        .headers()
        .get(header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.contains("attachment"))
        .unwrap_or(false);
    if is_attachment {
        apply_security_headers(res.headers_mut(), rate_info);
        return res;
    }

    let is_json = res
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.contains("application/json"))
        .unwrap_or(false);
    if !is_json {
        apply_security_headers(res.headers_mut(), rate_info);
        return res;
    }

    let elapsed_ms = start_opt
        .map(|s| s.elapsed().as_secs_f64() * 1000.0)
        .unwrap_or(0.0);

    let (mut parts, body) = res.into_parts();
    let Ok(bytes) = to_bytes(body, 16 * 1024 * 1024).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };

    let status_u16 = status.as_u16();
    let trimmed = bytes.trim_ascii();

    // Zero-parse fast-path for JSON array responses (e.g. GET /api/{collection}/all):
    // Splices the already-serialized JSON array directly into the envelope without deserializing/reserializing items.
    let out_bytes = if status_u16 < 400
        && format != ResponseFormat::Raw
        && trimmed.starts_with(b"[")
        && trimmed.ends_with(b"]")
    {
        let code_name = status_code_name(status_u16);
        let mut buf = Vec::with_capacity(trimmed.len() + if debug_enabled { 256 } else { 96 });
        if format == ResponseFormat::Simple {
            buf.extend_from_slice(br#"{"status":"success","code":""#);
            buf.extend_from_slice(code_name.as_bytes());
            buf.extend_from_slice(br#"","item":"#);
        } else {
            buf.extend_from_slice(br#"{"message":"Success","message_code":""#);
            buf.extend_from_slice(code_name.as_bytes());
            buf.extend_from_slice(br#"","success":true,"item":"#);
        }
        buf.extend_from_slice(trimmed);
        if debug_enabled {
            let app_env = if Env::is_production() {
                "production"
            } else {
                "development"
            };
            let debug_val = json!({
                "env": app_env,
                "database": db_driver,
                "execution_time": format!("{:.2}ms", elapsed_ms),
                "queries_count": captured_queries.len(),
                "queries": captured_queries,
                "timestamp": chrono::Utc::now().to_rfc3339(),
            });
            buf.extend_from_slice(br#","debug":"#);
            let _ = serde_json::to_writer(&mut buf, &debug_val);
        }
        buf.push(b'}');
        buf
    } else {
        let Ok(raw_json) = serde_json::from_slice::<Value>(&bytes) else {
            apply_security_headers(&mut parts.headers, rate_info);
            return Response::from_parts(parts, Body::from(bytes));
        };

        let formatted = format_padi_json(
            status_u16,
            raw_json,
            db_driver,
            elapsed_ms,
            &captured_queries,
        );
        let mut buf = Vec::with_capacity(bytes.len() + 256);
        if serde_json::to_writer(&mut buf, &formatted).is_err() {
            bytes.to_vec()
        } else {
            buf
        }
    };

    parts.headers.remove(header::CONTENT_LENGTH);
    parts.headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json; charset=utf-8"),
    );
    apply_security_headers(&mut parts.headers, rate_info);

    Response::from_parts(parts, Body::from(out_bytes))
}
