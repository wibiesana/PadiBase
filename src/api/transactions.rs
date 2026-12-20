use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Map, Value};

use crate::core::sql_helpers::{compile_custom_sql, is_select_statement, split_sql_statements};
use crate::core::app::AppState;
use crate::core::auth::{
    authenticate_headers, check_permission, check_session, require_admin, Claims, RecordAction,
};
use crate::core::db::{get_collection_by_name_or_id, Val};
use crate::core::realtime::RealtimeMessage;
use crate::core::record::{create_record_tx, delete_record_tx, get_record_tx, update_record_tx};
use crate::core::schema::{Collection, CollectionType};

const MAX_TX_OPERATIONS: usize = 500;

fn strip_tx_privileged_fields(
    col: &Collection,
    auth: Option<&Claims>,
    data: &mut Map<String, Value>,
) {
    if auth.map(|c| c.is_admin()).unwrap_or(false) {
        return;
    }
    if col.collection_type == CollectionType::Auth {
        const PRIV: &[&str] = &[
            "role",
            "status",
            "verified",
            "email_verified_at",
            "tokenKey",
            "passwordHash",
            "password_hash",
            "token_key",
            "reset_token",
            "remember_token",
            "last_login_at",
        ];
        data.retain(|k, _| !PRIV.iter().any(|p| k.eq_ignore_ascii_case(p)));
    }
    if col.blameable || col.collection_type == CollectionType::Auth {
        data.retain(|k, _| {
            !k.eq_ignore_ascii_case("created_by") && !k.eq_ignore_ascii_case("updated_by")
        });
    }
}

#[derive(Deserialize)]
pub struct TransactionOperation {
    /// Operation type: `"create"`, `"update"`, `"delete"`, or `"sql"` (admin only)
    pub action: String,
    /// Target table name or ID (required for `create`, `update`, `delete`)
    #[serde(alias = "table", default)]
    pub collection: Option<String>,
    /// Target record ID (required for `update` and `delete`)
    #[serde(default)]
    pub id: Option<String>,
    /// Record payload (for `create` and `update`)
    #[serde(default)]
    pub data: Option<Map<String, Value>>,
    /// Raw SQL statement (only allowed when authenticated as `admin` and `action == "sql"`)
    #[serde(default)]
    pub sql: Option<String>,
    /// Bind parameters for raw SQL statement
    #[serde(default)]
    pub params: Vec<Value>,
}

#[derive(Deserialize)]
pub struct TransactionRequest {
    #[serde(alias = "requests", alias = "batch")]
    pub operations: Vec<TransactionOperation>,
}

#[derive(Deserialize)]
pub struct RawSqlRequest {
    pub sql: String,
    #[serde(default)]
    pub params: Value,
    /// Optional flag to run inside a transaction
    #[serde(default)]
    pub transaction: bool,
    /// Optional flag to unpack first row as a single object `{}` instead of `items: [...]`
    #[serde(default, alias = "singleRow")]
    pub single_row: bool,
}

/// Execute multiple operations (`create`, `update`, `delete`, or admin `sql`) atomically in a single DB transaction.
/// If any step fails validation, permission check, or SQL execution, the entire transaction rolls back automatically.
///
/// Endpoint: `POST /api/transactions` or `POST /api/batch`
pub async fn execute_transaction(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<TransactionRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let auth = authenticate_headers(&headers)?;
    check_session(&state, &headers).await?;

    if payload.operations.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "Transaction operations list cannot be empty." })),
        ));
    }
    if payload.operations.len() > MAX_TX_OPERATIONS {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({ "code": 413, "message": format!("Too many operations in transaction (max {}).", MAX_TX_OPERATIONS) })),
        ));
    }

    let mut tx = state.db.begin().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": format!("Failed to start transaction: {}", e) })),
        )
    })?;

    let mut results = Vec::with_capacity(payload.operations.len());
    let mut pending_realtime_events: Vec<RealtimeMessage> = Vec::new();

    for (idx, op) in payload.operations.iter().enumerate() {
        let step_num = idx + 1;
        let action_lower = op.action.trim().to_lowercase();

        match action_lower.as_str() {
            "create" | "insert" => {
                let col_name = op.collection.as_deref().unwrap_or("").trim();
                if col_name.is_empty() {
                    let _ = tx.rollback().await;
                    return Err((
                        StatusCode::BAD_REQUEST,
                        Json(json!({
                            "code": 400,
                            "message": format!("Step {}: 'collection' is required for create action.", step_num)
                        })),
                    ));
                }

                let col = get_collection_by_name_or_id(&state.db, col_name)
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
                            Json(json!({
                                "code": 404,
                                "message": format!("Step {}: Collection '{}' not found.", step_num, col_name)
                            })),
                        )
                    })?;

                check_permission(RecordAction::Create, &col, auth.as_ref(), None)?;

                let mut data = op.data.clone().unwrap_or_default();
                strip_tx_privileged_fields(&col, auth.as_ref(), &mut data);
                let record = match create_record_tx(&mut tx, &state.db, &col, data).await {
                    Ok(r) => r,
                    Err(e) => {
                        let _ = tx.rollback().await;
                        return Err((
                            StatusCode::BAD_REQUEST,
                            Json(json!({
                                "code": 400,
                                "message": format!("Step {} (create on '{}') failed: {}", step_num, col.name, e)
                            })),
                        ));
                    }
                };

                if col.realtime {
                    if let Ok(val) = serde_json::to_value(&record) {
                        pending_realtime_events.push(RealtimeMessage::new("create", &col.name, val));
                    }
                }

                results.push(json!({
                    "step": step_num,
                    "action": "create",
                    "collection": col.name,
                    "record": record
                }));
            }

            "update" | "patch" => {
                let col_name = op.collection.as_deref().unwrap_or("").trim();
                let rec_id = op.id.as_deref().unwrap_or("").trim();
                if col_name.is_empty() || rec_id.is_empty() {
                    let _ = tx.rollback().await;
                    return Err((
                        StatusCode::BAD_REQUEST,
                        Json(json!({
                            "code": 400,
                            "message": format!("Step {}: 'collection' and 'id' are required for update action.", step_num)
                        })),
                    ));
                }

                let col = get_collection_by_name_or_id(&state.db, col_name)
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
                            Json(json!({
                                "code": 404,
                                "message": format!("Step {}: Collection '{}' not found.", step_num, col_name)
                            })),
                        )
                    })?;

                let existing = get_record_tx(&mut tx, &state.db, &col, rec_id)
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
                            Json(json!({
                                "code": 404,
                                "message": format!("Step {}: Record '{}' not found in '{}'.", step_num, rec_id, col.name)
                            })),
                        )
                    })?;

                check_permission(
                    RecordAction::Update,
                    &col,
                    auth.as_ref(),
                    Some(&existing.data),
                )?;

                let mut data = op.data.clone().unwrap_or_default();
                strip_tx_privileged_fields(&col, auth.as_ref(), &mut data);
                let record = match update_record_tx(&mut tx, &state.db, &col, rec_id, data).await {
                    Ok(r) => r,
                    Err(e) => {
                        let _ = tx.rollback().await;
                        return Err((
                            StatusCode::BAD_REQUEST,
                            Json(json!({
                                "code": 400,
                                "message": format!("Step {} (update '{}' in '{}') failed: {}", step_num, rec_id, col.name, e)
                            })),
                        ));
                    }
                };

                if col.realtime {
                    if let Ok(val) = serde_json::to_value(&record) {
                        pending_realtime_events.push(RealtimeMessage::new("update", &col.name, val));
                    }
                }

                results.push(json!({
                    "step": step_num,
                    "action": "update",
                    "collection": col.name,
                    "record": record
                }));
            }

            "delete" | "remove" => {
                let col_name = op.collection.as_deref().unwrap_or("").trim();
                let rec_id = op.id.as_deref().unwrap_or("").trim();
                if col_name.is_empty() || rec_id.is_empty() {
                    let _ = tx.rollback().await;
                    return Err((
                        StatusCode::BAD_REQUEST,
                        Json(json!({
                            "code": 400,
                            "message": format!("Step {}: 'collection' and 'id' are required for delete action.", step_num)
                        })),
                    ));
                }

                let col = get_collection_by_name_or_id(&state.db, col_name)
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
                            Json(json!({
                                "code": 404,
                                "message": format!("Step {}: Collection '{}' not found.", step_num, col_name)
                            })),
                        )
                    })?;

                let existing = get_record_tx(&mut tx, &state.db, &col, rec_id)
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
                            Json(json!({
                                "code": 404,
                                "message": format!("Step {}: Record '{}' not found in '{}'.", step_num, rec_id, col.name)
                            })),
                        )
                    })?;

                check_permission(
                    RecordAction::Delete,
                    &col,
                    auth.as_ref(),
                    Some(&existing.data),
                )?;

                match delete_record_tx(&mut tx, &state.db, &col, rec_id).await {
                    Ok(true) => {}
                    Ok(false) => {
                        let _ = tx.rollback().await;
                        return Err((
                            StatusCode::NOT_FOUND,
                            Json(json!({
                                "code": 404,
                                "message": format!("Step {}: Record '{}' not found in '{}'.", step_num, rec_id, col.name)
                            })),
                        ));
                    }
                    Err(e) => {
                        let _ = tx.rollback().await;
                        return Err((
                            StatusCode::BAD_REQUEST,
                            Json(json!({
                                "code": 400,
                                "message": format!("Step {} (delete '{}' in '{}') failed: {}", step_num, rec_id, col.name, e)
                            })),
                        ));
                    }
                }

                if col.realtime {
                    pending_realtime_events.push(RealtimeMessage::new(
                        "delete",
                        &col.name,
                        json!({ "id": rec_id }),
                    ));
                }

                results.push(json!({
                    "step": step_num,
                    "action": "delete",
                    "collection": col.name,
                    "id": rec_id
                }));
            }

            "sql" | "query" | "execute" => {
                // Only admin / superadmin can execute raw SQL inside a transaction
                let is_admin = auth.as_ref().map(|c| c.is_admin()).unwrap_or(false);
                if !is_admin {
                    let _ = tx.rollback().await;
                    return Err((
                        StatusCode::FORBIDDEN,
                        Json(json!({
                            "code": 403,
                            "message": format!("Step {}: Raw SQL execution inside transactions requires administrator privileges.", step_num)
                        })),
                    ));
                }

                let raw_sql = op.sql.as_deref().unwrap_or("").trim();
                if raw_sql.is_empty() {
                    let _ = tx.rollback().await;
                    return Err((
                        StatusCode::BAD_REQUEST,
                        Json(json!({
                            "code": 400,
                            "message": format!("Step {}: 'sql' string is required for sql action.", step_num)
                        })),
                    ));
                }

                let bind_vals: Vec<Val> = op.params.iter().map(Val::from).collect();
                let is_select = raw_sql
                    .split_whitespace()
                    .next()
                    .map(|w| w.eq_ignore_ascii_case("SELECT") || w.eq_ignore_ascii_case("WITH"))
                    .unwrap_or(false);

                if is_select {
                    let capped_sql = crate::core::sql_helpers::apply_unpaginated_row_cap(
                        raw_sql,
                        crate::core::sql_helpers::MAX_UNPAGINATED_CUSTOM_ROWS,
                    );
                    match tx.fetch_all(&state.db, &capped_sql, &bind_vals).await {
                        Ok(rows) => {
                            results.push(json!({
                                "step": step_num,
                                "action": "sql",
                                "rows": rows
                            }));
                        }
                        Err(e) => {
                            let _ = tx.rollback().await;
                            return Err((
                                StatusCode::BAD_REQUEST,
                                Json(json!({
                                    "code": 400,
                                    "message": format!("Step {} SQL query failed: {}", step_num, e)
                                })),
                            ));
                        }
                    }
                } else {
                    match tx.execute(&state.db, raw_sql, &bind_vals).await {
                        Ok((rows_affected, last_insert_id)) => {
                            results.push(json!({
                                "step": step_num,
                                "action": "sql",
                                "rows_affected": rows_affected,
                                "last_insert_id": last_insert_id
                            }));
                        }
                        Err(e) => {
                            let _ = tx.rollback().await;
                            return Err((
                                StatusCode::BAD_REQUEST,
                                Json(json!({
                                    "code": 400,
                                    "message": format!("Step {} SQL execution failed: {}", step_num, e)
                                })),
                            ));
                        }
                    }
                }
            }

            other => {
                let _ = tx.rollback().await;
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(json!({
                        "code": 400,
                        "message": format!("Step {}: Unsupported transaction action '{}'. Use 'create', 'update', 'delete', or 'sql'.", step_num, other)
                    })),
                ));
            }
        }
    }

    // Commit the transaction atomically
    tx.commit().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": format!("Failed to commit transaction: {}", e) })),
        )
    })?;

    // Publish all realtime events and invalidate search cache after successful commit
    let mut invalidated = std::collections::HashSet::new();
    for ev in pending_realtime_events {
        if invalidated.insert(ev.table.clone()) {
            crate::api::records::invalidate_table_search_cache(&ev.table).await;
        }
        state.realtime.broadcast(ev);
    }

    Ok(Json(json!({
        "committed": true,
        "total_operations": results.len(),
        "results": results
    })))
}

/// Execute parameterized custom SQL query / statement (Admin only).
///
/// Endpoint: `POST /api/sql` or `POST /api/sql/query`
pub async fn execute_custom_sql(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<RawSqlRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    require_admin(&state, &headers).await?;

    let raw_sql = payload.sql.trim();
    if raw_sql.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "SQL query cannot be empty." })),
        ));
    }

    let non_comment_content: String = raw_sql
        .lines()
        .filter(|line| !line.trim().starts_with("--"))
        .collect::<Vec<_>>()
        .join("\n");
    let trimmed_clean = non_comment_content.trim().trim_end_matches(';').trim();

    // 1. Direct Static JSON Response (e.g. { "message": "hello" } or ["hello", "world"])
    if (trimmed_clean.starts_with('{') && trimmed_clean.ends_with('}'))
        || (trimmed_clean.starts_with('[') && trimmed_clean.ends_with(']'))
    {
        if let Ok(json_val) = serde_json::from_str::<Value>(trimmed_clean) {
            if payload.single_row && json_val.is_object() {
                return Ok(Json(json_val));
            }
            let items = if json_val.is_array() { json_val } else { json!([json_val]) };
            let total = items.as_array().map(|a| a.len()).unwrap_or(1);
            return Ok(Json(json!({
                "items": items,
                "totalItems": total
            })));
        }
    }

    // 2. Direct Quoted String Literal (e.g. 'hello' or "hello")
    if (trimmed_clean.starts_with('\'') && trimmed_clean.ends_with('\'') && trimmed_clean.len() >= 2)
        || (trimmed_clean.starts_with('"') && trimmed_clean.ends_with('"') && trimmed_clean.len() >= 2)
    {
        let inner = &trimmed_clean[1..trimmed_clean.len() - 1];
        if payload.single_row {
            return Ok(Json(json!({ "result": inner })));
        }
        return Ok(Json(json!({
            "items": [
                { "result": inner }
            ],
            "totalItems": 1
        })));
    }

    // 3. Direct Plain Text / Mock String without SQL keywords (e.g. "hello", "pong", "OK")
    let first_word_check = trimmed_clean
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_uppercase();

    let sql_keywords = [
        "SELECT", "INSERT", "UPDATE", "DELETE", "WITH", "PRAGMA", "SHOW", "EXPLAIN",
        "CREATE", "DROP", "ALTER", "REPLACE", "CALL", "DESCRIBE", "DESC", "BEGIN", "COMMIT", "ROLLBACK",
    ];

    if !trimmed_clean.is_empty() && !sql_keywords.contains(&first_word_check.as_str()) && !trimmed_clean.contains(';') {
        if payload.single_row {
            return Ok(Json(json!({ "result": trimmed_clean })));
        }
        return Ok(Json(json!({
            "items": [
                { "result": trimmed_clean }
            ],
            "totalItems": 1
        })));
    }

    let auth = authenticate_headers(&headers).ok().flatten();
    let mut named_params = Map::new();
    let mut positional_params = Vec::new();

    match &payload.params {
        Value::Object(map) => {
            named_params = map.clone();
        }
        Value::Array(arr) => {
            positional_params = arr.clone();
        }
        _ => {}
    }

    let statements = split_sql_statements(raw_sql);
    if statements.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "SQL query cannot be empty." })),
        ));
    }

    if payload.transaction || statements.len() > 1 {
        let mut tx = state.db.begin().await.map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

        let mut last_rows: Option<Vec<Value>> = None;
        let mut total_affected = 0u64;
        let mut last_insert_id: Option<i64> = None;
        let mut dynamic_params = named_params.clone();

        for (idx, stmt) in statements.iter().enumerate() {
            if let Some(lid) = last_insert_id {
                dynamic_params.insert("last_insert_id".to_string(), json!(lid));
                dynamic_params.insert("last_id".to_string(), json!(lid));
            }

            let (compiled_sql, bind_vals) =
                compile_custom_sql(stmt, &dynamic_params, &positional_params, auth.as_ref());

            if is_select_statement(&compiled_sql) {
                let capped_sql = crate::core::sql_helpers::apply_unpaginated_row_cap(
                    &compiled_sql,
                    crate::core::sql_helpers::MAX_UNPAGINATED_CUSTOM_ROWS,
                );
                match tx.fetch_all(&state.db, &capped_sql, &bind_vals).await {
                    Ok(rows) => {
                        last_rows = Some(rows);
                    }
                    Err(e) => {
                        let _ = tx.rollback().await;
                        return Err((
                            StatusCode::BAD_REQUEST,
                            Json(json!({
                                "code": 400,
                                "message": format!("SQL error in statement {}: {}", idx + 1, e)
                            })),
                        ));
                    }
                }
            } else {
                match tx.execute(&state.db, &compiled_sql, &bind_vals).await {
                    Ok((affected, lid)) => {
                        total_affected += affected;
                        if lid.is_some() {
                            last_insert_id = lid;
                        }
                    }
                    Err(e) => {
                        let _ = tx.rollback().await;
                        return Err((
                            StatusCode::BAD_REQUEST,
                            Json(json!({
                                "code": 400,
                                "message": format!("SQL error in statement {}: {}", idx + 1, e)
                            })),
                        ));
                    }
                }
            }
        }

        tx.commit().await.map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

        if let Some(rows) = last_rows {
            if payload.single_row {
                let first = rows.into_iter().next().unwrap_or(Value::Null);
                return Ok(Json(first));
            }
            return Ok(Json(json!({
                "committed": true,
                "items": rows,
                "totalItems": rows.len(),
                "last_insert_id": last_insert_id
            })));
        }

        return Ok(Json(json!({
            "committed": true,
            "rows_affected": total_affected,
            "last_insert_id": last_insert_id
        })));
    }

    let pagination_ctx = if !payload.single_row {
        crate::core::sql_helpers::resolve_pagination_params(&statements[0], &mut named_params)
    } else {
        None
    };

    let (compiled_sql, bind_vals) =
        compile_custom_sql(&statements[0], &named_params, &positional_params, auth.as_ref());

    if is_select_statement(&compiled_sql) {
        if payload.single_row {
            let first = state
                .db
                .fetch_optional(&compiled_sql, &bind_vals)
                .await
                .map_err(|e| {
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({ "code": 400, "message": e.to_string() })),
                    )
                })?
                .unwrap_or(Value::Null);
            return Ok(Json(first));
        }
        let effective_sql = if pagination_ctx.is_none() {
            crate::core::sql_helpers::apply_unpaginated_row_cap(
                &compiled_sql,
                crate::core::sql_helpers::MAX_UNPAGINATED_CUSTOM_ROWS,
            )
        } else {
            compiled_sql.clone()
        };

        let rows = state
            .db
            .fetch_all(&effective_sql, &bind_vals)
            .await
            .map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "code": 400, "message": e.to_string() })),
                )
            })?;

        if let Some((page, per_page)) = pagination_ctx {
            let total_items = crate::core::sql_helpers::count_paginated_select(
                &state,
                &statements[0],
                &named_params,
                &positional_params,
                auth.as_ref(),
            )
            .await
            .unwrap_or(rows.len() as i64);
            let total_pages = ((total_items + per_page - 1) / per_page).max(1);
            return Ok(Json(json!({
                "page": page,
                "perPage": per_page,
                "totalItems": total_items,
                "totalPages": total_pages,
                "items": rows
            })));
        }

        Ok(Json(json!({
            "items": rows,
            "totalItems": rows.len()
        })))
    } else {
        let (rows_affected, last_insert_id) = state
            .db
            .execute(&compiled_sql, &bind_vals)
            .await
            .map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "code": 400, "message": e.to_string() })),
                )
            })?;
        Ok(Json(json!({
            "rows_affected": rows_affected,
            "last_insert_id": last_insert_id
        })))
    }
}
