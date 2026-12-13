use axum::{
    body::{Body, Bytes},
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderName, HeaderValue, Method, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

use crate::core::app::AppState;
use crate::core::auth::{
    authenticate_headers, check_session, evaluate_rule_expression, require_admin, Claims,
};
use crate::core::functions::{
    delete_function as delete_fn_file, execute_function_cached_raw_with_realtime,
    execute_function_with_realtime, get_cached_function, list_functions as list_fn_files,
    read_function_source, rename_function as rename_fn_file, save_function_source, sync_ai_context,
    FunctionAuth, FunctionRequest,
};

fn url_form_decode_component(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(hi), Some(lo)) = (
                    (bytes[i + 1] as char).to_digit(16),
                    (bytes[i + 2] as char).to_digit(16),
                ) {
                    out.push(((hi << 4) | lo) as u8);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn check_function_permission(
    rule: &str,
    auth: Option<&Claims>,
    params: &Map<String, Value>,
) -> Result<(), (StatusCode, Json<Value>)> {
    if let Some(c) = auth {
        if c.is_admin() {
            return Ok(());
        }
    }

    let r = rule.trim();
    if r.is_empty()
        || r.eq_ignore_ascii_case("public")
        || r == "*"
        || r.eq_ignore_ascii_case("anyone")
        || r.eq_ignore_ascii_case("allow_all")
    {
        return Ok(());
    }

    if r.eq_ignore_ascii_case("admin") || r.eq_ignore_ascii_case("locked") {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "code": 403,
                "message": "Only administrators are allowed to access this function."
            })),
        ));
    }

    let claims = auth.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "code": 401,
                "message": "Authentication required to access this function."
            })),
        )
    })?;

    let existing_ctx = if params.is_empty() { None } else { Some(params) };
    if !evaluate_rule_expression(r, Some(claims), existing_ctx) {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "code": 403,
                "message": format!(
                    "Permission denied. Your account (role '{}') does not satisfy the function access rule.",
                    claims.role
                )
            })),
        ));
    }

    Ok(())
}

/// GET /api/functions - List all JS server-side functions (Admin Only).
pub async fn list_functions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    require_admin(&state, &headers).await?;

    let items = list_fn_files(&state.functions_dir).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    Ok(Json(json!({
        "code": 200,
        "items": items
    })))
}

/// GET /api/functions/{*name} - Read a JS function source & metadata (Admin Only).
pub async fn get_function(
    State(state): State<AppState>,
    Path(name): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    require_admin(&state, &headers).await?;

    let (meta, code) = read_function_source(&state.functions_dir, &name).map_err(|e| {
        (
            StatusCode::NOT_FOUND,
            Json(json!({ "code": 404, "message": e.to_string() })),
        )
    })?;

    Ok(Json(json!({
        "name": meta.name,
        "path": meta.path,
        "endpoint": meta.endpoint,
        "methods": meta.methods,
        "rule": meta.rule,
        "timeout_ms": meta.timeout_ms,
        "size_bytes": meta.size_bytes,
        "updated_at": meta.updated_at,
        "code": code
    })))
}

/// PUT /api/functions/{*name} - Save/update a JS function file (Admin Only).
pub async fn save_function(
    State(state): State<AppState>,
    Path(name): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    require_admin(&state, &headers).await?;

    let code = payload
        .get("code")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": "Field 'code' (string) is required." })),
            )
        })?;

    let meta = save_function_source(&state.functions_dir, &name, code).map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": e.to_string() })),
        )
    })?;

    Ok(Json(json!(meta)))
}

/// POST /api/functions - Create or save a JS function file by `{ name, code }` (Admin Only).
pub async fn create_function(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    require_admin(&state, &headers).await?;

    let name = payload
        .get("name")
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": "Field 'name' is required." })),
            )
        })?;

    let code = payload
        .get("code")
        .and_then(|v| v.as_str())
        .unwrap_or("export const config = { methods: [\"GET\", \"POST\"], rule: \"public\" };\n\nexport default function handler(req, ctx) {\n  return ctx.json({ ok: true });\n}\n");

    let meta = save_function_source(&state.functions_dir, name, code).map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": e.to_string() })),
        )
    })?;

    Ok((StatusCode::CREATED, Json(json!(meta))))
}

/// DELETE /api/functions/{*name} - Delete a JS function file (Admin Only).
pub async fn delete_function(
    State(state): State<AppState>,
    Path(name): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    require_admin(&state, &headers).await?;

    let deleted = delete_fn_file(&state.functions_dir, &name).map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": e.to_string() })),
        )
    })?;

    if deleted {
        Ok(Json(json!({
            "code": 200,
            "message": format!("Function '{}' deleted successfully.", name)
        })))
    } else {
        Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "code": 404, "message": format!("Function '{}' not found.", name) })),
        ))
    }
}

/// POST|PATCH /api/functions/rename/{*name} - Rename/move a JS function file (Admin Only).
pub async fn rename_function(
    State(state): State<AppState>,
    Path(name): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    require_admin(&state, &headers).await?;

    let new_name = payload
        .get("name")
        .or_else(|| payload.get("new_name"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": "Field 'name' (new function name) is required." })),
            )
        })?;

    let meta = rename_fn_file(&state.functions_dir, &name, new_name).map_err(|e| {
        let msg = e.to_string();
        let status = if msg.contains("not found") {
            StatusCode::NOT_FOUND
        } else if msg.contains("already exists") {
            StatusCode::CONFLICT
        } else {
            StatusCode::BAD_REQUEST
        };
        (status, Json(json!({ "code": status.as_u16(), "message": msg })))
    })?;

    Ok(Json(json!(meta)))
}

/// POST /api/functions/sync-types - Regenerate `padibase.d.ts` and `.agents/` docs (Admin Only).
pub async fn sync_types(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    require_admin(&state, &headers).await?;

    if !crate::core::env::Env::is_development() {
        return Ok(Json(json!({
            "code": 200,
            "message": "AI context generation (padibase.d.ts & .agents/) is skipped when APP_ENV is not development."
        })));
    }

    sync_ai_context(&state.db, &state.functions_dir)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    Ok(Json(json!({
        "code": 200,
        "message": "AI context (padibase.d.ts & .agents/) synchronized successfully."
    })))
}

/// POST /api/functions/test/{*name} - Execute a function from Studio Test Runner (Admin Only).
pub async fn test_function(
    State(state): State<AppState>,
    Path(name): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let admin = require_admin(&state, &headers).await?;

    let method = payload
        .get("method")
        .and_then(|v| v.as_str())
        .unwrap_or("POST")
        .to_uppercase();
    let query = payload
        .get("query")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    let req_headers = payload
        .get("headers")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    let params_map = payload
        .get("params")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    let body = payload.get("body").cloned().unwrap_or(Value::Null);

    let req = FunctionRequest {
        method,
        path: format!("/api/fn/{}", name.trim_start_matches('/')),
        params: params_map,
        query,
        headers: req_headers,
        body,
    };
    let auth = Some(FunctionAuth {
        id: admin.sub.clone(),
        email: admin.email.clone(),
        role: admin.role.clone(),
        is_admin: admin.is_admin(),
    });

    match execute_function_with_realtime(
        &state.db,
        Some(state.realtime.clone()),
        &state.functions_dir,
        &name,
        req,
        auth,
    )
    .await
    {
        Ok(mut res) => {
            res.body = crate::core::response::format_padi_json(
                res.status,
                res.body,
                state.db.driver_name(),
                res.duration_ms as f64,
                &[],
            );
            Ok(Json(json!(res)))
        }
        Err(e) => Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "code": 400,
                "message": e.to_string()
            })),
        )),
    }
}

/// ANY /api/fn/{*path} - Public/Rule-protected execution endpoint for server-side JS functions.
pub async fn invoke_function(
    State(state): State<AppState>,
    method: Method,
    Path(path): Path<String>,
    Query(query_map): Query<HashMap<String, String>>,
    headers: HeaderMap,
    raw_body: Bytes,
) -> Result<Response, (StatusCode, Json<Value>)> {
    let (clean_name, file_path, cached) = get_cached_function(&state.functions_dir, &path).map_err(|_| {
        (
            StatusCode::NOT_FOUND,
            Json(json!({ "code": 404, "message": format!("Function '{}' not found.", path) })),
        )
    })?;

    let cfg = &cached.config;
    let method_str = method.as_str().to_uppercase();
    if !cfg.methods.iter().any(|m| m == "*" || m == "ANY" || m == &method_str) {
        return Err((
            StatusCode::METHOD_NOT_ALLOWED,
            Json(json!({
                "code": 405,
                "message": format!("Method {} is not allowed for function '{}'.", method_str, path)
            })),
        ));
    }

    let claims = authenticate_headers(&headers)?;
    if claims.is_some() {
        check_session(&state, &headers).await?;
    }

    let mut q_obj = Map::new();
    for (k, v) in query_map {
        q_obj.insert(k, Value::String(v));
    }

    let mut h_obj = Map::new();
    for (k, v) in &headers {
        if let Ok(s) = v.to_str() {
            h_obj.insert(k.as_str().to_lowercase(), Value::String(s.to_string()));
        }
    }

    let body_val = if raw_body.is_empty() {
        Value::Null
    } else if let Ok(v) = serde_json::from_slice::<Value>(&raw_body) {
        v
    } else {
        Value::String(String::from_utf8_lossy(&raw_body).into_owned())
    };

    let r_trimmed = cfg.rule.trim();
    let needs_rule_ctx = !r_trimmed.is_empty()
        && !r_trimmed.eq_ignore_ascii_case("public")
        && r_trimmed != "*"
        && !r_trimmed.eq_ignore_ascii_case("anyone")
        && !r_trimmed.eq_ignore_ascii_case("allow_all")
        && !r_trimmed.eq_ignore_ascii_case("admin")
        && !r_trimmed.eq_ignore_ascii_case("locked");

    if needs_rule_ctx {
        let mut rule_ctx = q_obj.clone();
        if let Value::Object(ref map) = body_val {
            for (k, v) in map {
                rule_ctx.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
        check_function_permission(&cfg.rule, claims.as_ref(), &rule_ctx)?;
    } else {
        check_function_permission(&cfg.rule, claims.as_ref(), &Map::new())?;
    }

    let fn_auth = claims.map(|c| FunctionAuth {
        id: c.sub.clone(),
        email: c.email.clone(),
        role: c.role.clone(),
        is_admin: c.is_admin(),
    });

    let fn_req = FunctionRequest {
        method: method_str,
        path: format!("/api/fn/{}", clean_name),
        params: Map::new(),
        query: q_obj,
        headers: h_obj,
        body: body_val,
    };

    let res = execute_function_cached_raw_with_realtime(
        &state.db,
        Some(state.realtime.clone()),
        &clean_name,
        &file_path,
        cached,
        fn_req,
        fn_auth,
    )
    .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    let status = StatusCode::from_u16(res.status).unwrap_or(StatusCode::OK);
    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));

    for (k, v) in res.headers {
        if let (Ok(hn), Ok(hv)) = (
            HeaderName::from_bytes(k.as_bytes()),
            HeaderValue::from_str(&v),
        ) {
            builder = builder.header(hn, hv);
        }
    }

    Ok(builder
        .body(Body::from(res.body_json))
        .unwrap_or_else(|_| Response::new(Body::empty())))
}

/// Executes a matched JS Function Route Override (`config.route`) directly from `padi_response_middleware`.
pub async fn run_override_function_request(
    state: AppState,
    fn_name: String,
    file_path: std::path::PathBuf,
    path_params: HashMap<String, String>,
    req: axum::extract::Request,
) -> Response {
    let (parts, body) = req.into_parts();
    let method_str = parts.method.as_str().to_uppercase();
    let req_path = parts.uri.path().to_string();

    let raw_bytes = match axum::body::to_bytes(body, 16 * 1024 * 1024).await {
        Ok(b) => b,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": format!("Failed to read request body: {}", e) })),
            )
                .into_response();
        }
    };

    let cached = match get_cached_function(&state.functions_dir, &fn_name) {
        Ok((_, _, c)) => c,
        Err(e) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "code": 404, "message": e.to_string() })),
            )
                .into_response();
        }
    };

    let cfg = &cached.config;
    if !cfg.methods.iter().any(|m| m == "*" || m == "ANY" || m == &method_str) {
        return (
            StatusCode::METHOD_NOT_ALLOWED,
            Json(json!({
                "code": 405,
                "message": format!("Method {} is not allowed for '{}'.", method_str, req_path)
            })),
        )
            .into_response();
    }

    let claims = match authenticate_headers(&parts.headers) {
        Ok(c) => c,
        Err(err) => return err.into_response(),
    };
    if claims.is_some() {
        if let Err(err) = check_session(&state, &parts.headers).await {
            return err.into_response();
        }
    }

    let mut q_obj = Map::new();
    if let Some(q_str) = parts.uri.query() {
        for pair in q_str.split('&') {
            if pair.is_empty() {
                continue;
            }
            if let Some((k, v)) = pair.split_once('=') {
                q_obj.insert(
                    url_form_decode_component(k),
                    Value::String(url_form_decode_component(v)),
                );
            } else {
                q_obj.insert(url_form_decode_component(pair), Value::String(String::new()));
            }
        }
    }

    let mut h_obj = Map::new();
    for (k, v) in &parts.headers {
        if let Ok(s) = v.to_str() {
            h_obj.insert(k.as_str().to_lowercase(), Value::String(s.to_string()));
        }
    }

    let mut p_obj = Map::new();
    for (k, v) in path_params {
        p_obj.insert(k, Value::String(v));
    }

    let body_val = if raw_bytes.is_empty() {
        Value::Null
    } else if let Ok(v) = serde_json::from_slice::<Value>(&raw_bytes) {
        v
    } else {
        Value::String(String::from_utf8_lossy(&raw_bytes).into_owned())
    };

    let r_trimmed = cfg.rule.trim();
    let needs_rule_ctx = !r_trimmed.is_empty()
        && !r_trimmed.eq_ignore_ascii_case("public")
        && r_trimmed != "*"
        && !r_trimmed.eq_ignore_ascii_case("anyone")
        && !r_trimmed.eq_ignore_ascii_case("allow_all")
        && !r_trimmed.eq_ignore_ascii_case("admin")
        && !r_trimmed.eq_ignore_ascii_case("locked");

    if needs_rule_ctx {
        let mut rule_ctx = p_obj.clone();
        for (k, v) in &q_obj {
            rule_ctx.entry(k.clone()).or_insert_with(|| v.clone());
        }
        if let Value::Object(ref map) = body_val {
            for (k, v) in map {
                rule_ctx.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
        if let Err(err) = check_function_permission(&cfg.rule, claims.as_ref(), &rule_ctx) {
            return err.into_response();
        }
    } else if let Err(err) = check_function_permission(&cfg.rule, claims.as_ref(), &Map::new()) {
        return err.into_response();
    }

    let fn_auth = claims.map(|c| FunctionAuth {
        id: c.sub.clone(),
        email: c.email.clone(),
        role: c.role.clone(),
        is_admin: c.is_admin(),
    });

    let fn_req = FunctionRequest {
        method: method_str,
        path: req_path,
        params: p_obj,
        query: q_obj,
        headers: h_obj,
        body: body_val,
    };

    match execute_function_cached_raw_with_realtime(
        &state.db,
        Some(state.realtime.clone()),
        &fn_name,
        &file_path,
        cached,
        fn_req,
        fn_auth,
    )
    .await
    {
        Ok(res) => {
            let status = StatusCode::from_u16(res.status).unwrap_or(StatusCode::OK);
            let mut builder = Response::builder()
                .status(status)
                .header(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
            for (k, v) in res.headers {
                if let (Ok(hn), Ok(hv)) = (
                    HeaderName::from_bytes(k.as_bytes()),
                    HeaderValue::from_str(&v),
                ) {
                    builder = builder.header(hn, hv);
                }
            }
            builder
                .body(Body::from(res.body_json))
                .unwrap_or_else(|_| Response::new(Body::empty()))
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
            .into_response(),
    }
}
