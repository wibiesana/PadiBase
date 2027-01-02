use anyhow::{anyhow, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::db::{json_get_i64, json_get_str, DbPool, DbTx, TableMetadata, Val};
use super::schema::{generate_id, Collection, CollectionType, FieldType};

#[derive(Debug, Clone, Deserialize)]
pub struct Record {
    pub id: String,
    pub data: Map<String, Value>,
}

impl Serialize for Record {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(None)?;

        // Pastikan id selalu ada di urutan teratas
        if !self.data.contains_key("id") {
            map.serialize_entry("id", &self.id)?;
        }

        for (k, v) in &self.data {
            map.serialize_entry(k, v)?;
        }
        map.end()
    }
}

pub struct PaginatedRecords {
    pub page: i64,
    pub per_page: i64,
    pub total_items: i64,
    pub total_pages: i64,
    pub items: Vec<Record>,
}

impl Serialize for PaginatedRecords {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("PaginatedRecords", 5)?;
        state.serialize_field("page", &self.page)?;
        state.serialize_field("perPage", &self.per_page)?;
        state.serialize_field("totalItems", &self.total_items)?;
        state.serialize_field("totalPages", &self.total_pages)?;
        state.serialize_field("items", &self.items)?;
        state.end()
    }
}

fn pk_to_val(id: &str, meta: &TableMetadata) -> Val {
    if meta.pk_is_int {
        if let Ok(num) = id.parse::<i64>() {
            return Val::Int(num);
        }
    }
    Val::from(id)
}

fn resolve_timestamp_val(meta: &TableMetadata, col_name: &str, rfc_now: &str) -> Value {
    let col = meta.columns.iter().find(|c| c.name.eq_ignore_ascii_case(col_name));
    if let Some(c) = col {
        let dt = c.data_type.to_lowercase();
        if dt.contains("int") {
            return Value::from(Utc::now().timestamp());
        }
        if dt.contains("date") || dt.contains("time") {
            return Value::String(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
        }
    }
    Value::String(rfc_now.to_string())
}

fn is_valid_uuid_str(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() == 36 {
        bytes.iter().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => *b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
    } else if bytes.len() == 32 {
        bytes.iter().all(|b| b.is_ascii_hexdigit())
    } else {
        false
    }
}

fn sanitize_blame_column(meta: &TableMetadata, payload: &mut Map<String, Value>, col_name: &str) {
    let key = match payload.keys().find(|k| k.eq_ignore_ascii_case(col_name)) {
        Some(k) => k.clone(),
        None => return,
    };
    let col = match meta.columns.iter().find(|c| c.name.eq_ignore_ascii_case(col_name)) {
        Some(c) => c,
        None => return,
    };

    let dt = col.data_type.to_lowercase();
    let ct = col.column_type.to_lowercase();

    if dt.contains("int") || ct.contains("int") || dt.contains("serial") {
        match payload.get(&key) {
            Some(Value::Null) => {}
            Some(Value::Number(n)) if n.is_i64() || n.is_u64() => {}
            Some(Value::String(s)) => {
                if let Ok(n) = s.trim().parse::<i64>() {
                    payload.insert(key, Value::Number(n.into()));
                } else {
                    payload.remove(&key);
                }
            }
            _ => {
                payload.remove(&key);
            }
        }
        return;
    }

    if dt.contains("dec") || dt.contains("num") || dt.contains("float") || dt.contains("double") {
        if let Some(Value::String(s)) = payload.get(&key) {
            if s.trim().parse::<f64>().is_err() {
                payload.remove(&key);
            }
        }
        return;
    }

    if dt == "uuid" || ct == "uuid" {
        if let Some(Value::String(s)) = payload.get(&key) {
            if !is_valid_uuid_str(s.trim()) {
                payload.remove(&key);
            }
        }
        return;
    }

    if dt == "enum" || ct.starts_with("enum(") {
        if let Some(Value::String(s)) = payload.get(&key) {
            let quoted = format!("'{}'", s.to_lowercase());
            if !ct.contains(&quoted) {
                payload.remove(&key);
            }
        }
        return;
    }

    let max_len_opt = ct
        .strip_prefix("varchar(")
        .or_else(|| ct.strip_prefix("char("))
        .and_then(|rest| rest.strip_suffix(')'))
        .and_then(|n| n.trim().parse::<usize>().ok());
    if let Some(max_len) = max_len_opt {
        if let Some(Value::String(s)) = payload.get(&key) {
            if s.chars().count() > max_len {
                let truncated: String = s.chars().take(max_len).collect();
                payload.insert(key, Value::String(truncated));
            }
        }
    }
}

/// Normalize client/JS-function input values against introspected SQL column metadata
/// so empty strings on nullable numeric/bool/date/uuid columns become `NULL` instead of
/// triggering strict-mode SQL errors (e.g. MariaDB 1366), and boolean/int representations
/// coerce cleanly.
fn normalize_payload_for_metadata(
    meta: &TableMetadata,
    payload: &mut Map<String, Value>,
    is_create: bool,
) -> Result<()> {
    let keys: Vec<String> = payload.keys().cloned().collect();
    for key in keys {
        if key.eq_ignore_ascii_case(&meta.pk_column)
            || key.eq_ignore_ascii_case("id")
            || key.eq_ignore_ascii_case("created")
            || key.eq_ignore_ascii_case("updated")
            || key.eq_ignore_ascii_case("created_at")
            || key.eq_ignore_ascii_case("updated_at")
            || key.eq_ignore_ascii_case("created_by")
            || key.eq_ignore_ascii_case("updated_by")
            || key.eq_ignore_ascii_case("password")
            || key.eq_ignore_ascii_case("passwordHash")
        {
            continue;
        }

        let Some(col) = meta.columns.iter().find(|c| c.name.eq_ignore_ascii_case(&key)) else {
            continue;
        };

        let dt = col.data_type.to_lowercase();
        let ct = col.column_type.to_lowercase();
        let is_bool = dt == "bool" || dt == "boolean" || ct == "tinyint(1)";
        let is_int = !is_bool && (dt.contains("int") || ct.contains("int") || dt.contains("serial"));
        let is_float = dt.contains("dec")
            || dt.contains("num")
            || dt.contains("float")
            || dt.contains("double")
            || dt.contains("real");
        let is_date = dt == "date"
            || dt == "datetime"
            || dt == "timestamp"
            || dt == "time"
            || dt.starts_with("timestamp");
        let is_uuid = dt == "uuid" || ct == "uuid";

        match payload.get(&key).cloned() {
            Some(Value::String(s)) => {
                let trimmed = s.trim();
                if trimmed.is_empty() && (is_bool || is_int || is_float || is_date || is_uuid) {
                    if col.is_nullable {
                        payload.insert(key, Value::Null);
                    } else if is_create && col.default_value.is_some() {
                        payload.remove(&key);
                    } else {
                        return Err(anyhow!(
                            "Validation error: column '{}' ({}) cannot be empty (NOT NULL).",
                            col.name,
                            col.column_type
                        ));
                    }
                } else if is_bool {
                    if trimmed.eq_ignore_ascii_case("true")
                        || trimmed == "1"
                        || trimmed.eq_ignore_ascii_case("yes")
                        || trimmed.eq_ignore_ascii_case("on")
                    {
                        payload.insert(key, Value::Bool(true));
                    } else if trimmed.eq_ignore_ascii_case("false")
                        || trimmed == "0"
                        || trimmed.eq_ignore_ascii_case("no")
                        || trimmed.eq_ignore_ascii_case("off")
                    {
                        payload.insert(key, Value::Bool(false));
                    } else {
                        return Err(anyhow!(
                            "Validation error: invalid boolean value '{}' for column '{}'.",
                            trimmed,
                            col.name
                        ));
                    }
                } else if is_int {
                    if let Ok(n) = trimmed.parse::<i64>() {
                        payload.insert(key, Value::Number(n.into()));
                    } else if trimmed.eq_ignore_ascii_case("true") {
                        payload.insert(key, Value::Number(1.into()));
                    } else if trimmed.eq_ignore_ascii_case("false") {
                        payload.insert(key, Value::Number(0.into()));
                    } else {
                        return Err(anyhow!(
                            "Validation error: invalid integer value '{}' for column '{}'.",
                            trimmed,
                            col.name
                        ));
                    }
                } else if is_float && trimmed.parse::<f64>().is_err() {
                    return Err(anyhow!(
                        "Validation error: invalid numeric value '{}' for column '{}'.",
                        trimmed,
                        col.name
                    ));
                }
            }
            Some(Value::Bool(b)) if is_int => {
                payload.insert(key, Value::Number((if b { 1 } else { 0 }).into()));
            }
            Some(Value::Number(n)) if is_bool => {
                if let Some(i) = n.as_i64() {
                    payload.insert(key, Value::Bool(i != 0));
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn apply_schema_defaults(col: &Collection, payload: &mut Map<String, Value>) {
    for field in &col.schema {
        let missing_or_null = match payload.get(&field.name) {
            None | Some(Value::Null) => true,
            _ => false,
        };
        if missing_or_null {
            if let Some(default_val) = field.options.get("default") {
                if !default_val.is_null() {
                    payload.insert(field.name.clone(), default_val.clone());
                }
            }
        }
    }
}

fn remove_key_ci(map: &mut Map<String, Value>, target: &str) -> Option<Value> {
    let key = map.keys().find(|k| k.eq_ignore_ascii_case(target)).cloned()?;
    map.remove(&key)
}

fn resolve_field_max_length(field: &crate::core::schema::SchemaField) -> Option<usize> {
    if let Some(len) = field.options.get("length").and_then(|v| v.as_u64()) {
        if len > 0 {
            return Some(len as usize);
        }
    }
    let sql_type = field
        .options
        .get("sqlType")
        .or_else(|| field.options.get("nativeType"))
        .and_then(|v| v.as_str())?
        .trim()
        .to_ascii_uppercase();
    if sql_type.starts_with("VARCHAR(")
        || sql_type.starts_with("CHAR(")
        || sql_type.starts_with("CHARACTER VARYING(")
    {
        return sql_type
            .split_once('(')
            .and_then(|(_, rest)| rest.split(')').next())
            .and_then(|num| num.trim().parse::<usize>().ok())
            .filter(|n| *n > 0);
    }
    None
}

fn validate_payload_lengths(col: &Collection, payload: &Map<String, Value>) -> Result<()> {
    for field in &col.schema {
        let Some(max_len) = resolve_field_max_length(field) else {
            continue;
        };
        let Some(Value::String(s)) = payload.get(&field.name).or_else(|| {
            payload
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(&field.name))
                .map(|(_, v)| v)
        }) else {
            continue;
        };
        let actual = s.chars().count();
        if actual > max_len {
            return Err(anyhow!(
                "Field '{}' exceeds maximum length of {} characters (got {}).",
                field.name,
                max_len,
                actual
            ));
        }
    }
    Ok(())
}

pub async fn create_record(
    pool: &DbPool,
    col: &Collection,
    mut payload: Map<String, Value>,
) -> Result<Record> {
    let meta = super::db::get_table_metadata(pool, &col.name).await?;
    let now = Utc::now().to_rfc3339();

    apply_schema_defaults(col, &mut payload);
    validate_payload_lengths(col, &payload)?;

    // Primary key detection (treat null, empty string, or 0 on auto-increment as None)
    let custom_id = payload
        .get(&meta.pk_column)
        .or_else(|| payload.get("id"))
        .filter(|v| {
            if !meta.pk_is_auto_increment {
                return !v.is_null();
            }
            !(v.is_null()
                || v.as_str().map(|s| s.trim().is_empty()).unwrap_or(false)
                || v.as_i64() == Some(0))
        })
        .cloned();

    if let Some(Value::String(ref cid)) = custom_id {
        if !crate::api::files::is_safe_segment(cid) {
            return Err(anyhow!("Invalid record id."));
        }
    }

    let generated_str_id = if !meta.pk_is_auto_increment && custom_id.is_none() {
        Some(generate_id())
    } else {
        None
    };

    if let Some(ref gid) = generated_str_id {
        payload.insert(meta.pk_column.clone(), Value::String(gid.clone()));
        if meta.pk_column != "id" && meta.has_column("id") {
            payload.insert("id".to_string(), Value::String(gid.clone()));
        }
    }

    if meta.has_created && !payload.contains_key("created") {
        payload.insert("created".to_string(), Value::String(now.clone()));
    }
    if meta.has_updated && !payload.contains_key("updated") {
        payload.insert("updated".to_string(), Value::String(now.clone()));
    }
    if meta.has_created_at && !payload.contains_key("created_at") {
        payload.insert("created_at".to_string(), resolve_timestamp_val(&meta, "created_at", &now));
    }
    if meta.has_updated_at && !payload.contains_key("updated_at") {
        payload.insert("updated_at".to_string(), resolve_timestamp_val(&meta, "updated_at", &now));
    }
    sanitize_blame_column(&meta, &mut payload, "created_by");
    sanitize_blame_column(&meta, &mut payload, "updated_by");
    normalize_payload_for_metadata(&meta, &mut payload, true)?;

    if col.collection_type == CollectionType::Auth {
        if let Some(pass_val) = remove_key_ci(&mut payload, "password") {
            if let Some(pass_str) = pass_val.as_str() {
                let hash = crate::core::auth::hash_password(pass_str)?;
                if meta.has_column("passwordHash") {
                    payload.insert("passwordHash".to_string(), Value::String(hash.clone()));
                }
                if meta.has_column("password") {
                    payload.insert("password".to_string(), Value::String(hash));
                }
            }
        }
        if meta.has_column("tokenKey") && !payload.contains_key("tokenKey") {
            payload.insert(
                "tokenKey".to_string(),
                Value::String(crate::core::auth::generate_token_key()),
            );
        }

        if meta.has_column("role") && !payload.contains_key("role") {
            payload.insert("role".to_string(), Value::String("user".to_string()));
        }
        if meta.has_column("status") && !payload.contains_key("status") {
            payload.insert("status".to_string(), Value::String("active".to_string()));
        }

        // Auto-generate username if not provided
        let has_username = payload
            .get("username")
            .and_then(|u| u.as_str())
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false);
        if !has_username && meta.has_column("username") {
            let default_username =
                if let Some(email) = payload.get("email").and_then(|e| e.as_str()) {
                    email.split('@').next().unwrap_or("user").to_string()
                } else {
                    format!("user_{}", Utc::now().timestamp_subsec_millis())
                };
            payload.insert("username".to_string(), Value::String(default_username));
        }
    }

    let mut keys = Vec::new();
    let mut placeholders = Vec::new();
    let mut params = Vec::new();

    for (k, v) in &payload {
        // Lewati primary key jika auto-increment dan nilainya kosong/null
        if k.eq_ignore_ascii_case(&meta.pk_column) && meta.pk_is_auto_increment {
            let is_empty = v.is_null()
                || v.as_str().map(|s| s.trim().is_empty()).unwrap_or(false)
                || v.as_i64() == Some(0);
            if is_empty {
                continue;
            }
        }
        if !meta.has_column(k) {
            continue;
        }
        keys.push(format!("`{}`", k));
        placeholders.push("?");
        params.push(Val::from(v));
    }

    if pool.is_postgres() {
        let sql = if keys.is_empty() {
            format!("INSERT INTO \"{}\" DEFAULT VALUES RETURNING *;", col.name)
        } else {
            let pg_keys = keys.join(", ").replace('`', "\"");
            format!(
                "INSERT INTO \"{}\" ({}) VALUES ({}) RETURNING *;",
                col.name,
                pg_keys,
                placeholders.join(", ")
            )
        };
        let row = pool.fetch_one(&sql, &params).await?;
        return json_row_to_record(&row, col, &meta);
    }

    let sql = if keys.is_empty() {
        if pool.is_sqlite() {
            format!("INSERT INTO `{}` DEFAULT VALUES;", col.name)
        } else {
            format!("INSERT INTO `{}` () VALUES ();", col.name)
        }
    } else {
        format!(
            "INSERT INTO `{}` ({}) VALUES ({});",
            col.name,
            keys.join(", "),
            placeholders.join(", ")
        )
    };

    let (_, last_id) = pool.execute(&sql, &params).await?;

    let lookup_id = if let Some(ref gid) = generated_str_id {
        gid.clone()
    } else if let Some(ref cid) = custom_id {
        if let Some(s) = cid.as_str() {
            s.to_string()
        } else if let Some(n) = cid.as_i64() {
            n.to_string()
        } else {
            cid.to_string()
        }
    } else if let Some(lid) = last_id {
        lid.to_string()
    } else {
        return Err(anyhow!("Record created but could not resolve primary key"));
    };

    get_record(pool, col, &lookup_id)
        .await?
        .ok_or_else(|| anyhow!("Record was not created"))
}

/// Builds an explicit backtick-quoted SELECT column list from table metadata to avoid `SELECT *`.
fn build_select_columns(meta: &super::db::TableMetadata) -> String {
    if meta.columns.is_empty() {
        return "*".to_string();
    }
    meta.columns
        .iter()
        .map(|c| format!("`{}`", c.name))
        .collect::<Vec<_>>()
        .join(", ")
}

pub async fn get_record(pool: &DbPool, col: &Collection, id: &str) -> Result<Option<Record>> {
    get_record_with(pool, col, id, None).await
}

/// Fetch a single record by primary key without eager-loading relations.
/// Useful for internal permission/file-cleanup checks prior to update or delete.
pub async fn get_record_raw(pool: &DbPool, col: &Collection, id: &str) -> Result<Option<Record>> {
    let meta = super::db::get_table_metadata(pool, &col.name).await?;
    let cols_sql = build_select_columns(&meta);
    let sql = format!(
        "SELECT {} FROM `{}` WHERE `{}` = ? LIMIT 1;",
        cols_sql, col.name, meta.pk_column
    );
    let row_opt = pool.fetch_optional(&sql, &[pk_to_val(id, &meta)]).await?;

    if let Some(row) = row_opt {
        Ok(Some(json_row_to_record(&row, col, &meta)?))
    } else {
        Ok(None)
    }
}

/// Fetch multiple records by primary key without eager-loading relations.
/// Useful for batch permission/file-cleanup checks prior to deletion without N+1 queries.
pub async fn get_records_raw_by_ids(
    pool: &DbPool,
    col: &Collection,
    ids: &[String],
) -> Result<Vec<Record>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let meta = super::db::get_table_metadata(pool, &col.name).await?;
    let cols_sql = build_select_columns(&meta);
    let mut records = Vec::with_capacity(ids.len());

    for chunk in ids.chunks(500) {
        let placeholders = vec!["?"; chunk.len()].join(", ");
        let sql = format!(
            "SELECT {} FROM `{}` WHERE `{}` IN ({});",
            cols_sql, col.name, meta.pk_column, placeholders
        );
        let params: Vec<Val> = chunk.iter().map(|id| pk_to_val(id, &meta)).collect();
        let rows = pool.fetch_all(&sql, &params).await?;
        for row in rows {
            records.push(json_row_to_record(&row, col, &meta)?);
        }
    }

    Ok(records)
}

pub async fn get_record_with(
    pool: &DbPool,
    col: &Collection,
    id: &str,
    with_relations: Option<&[&str]>,
) -> Result<Option<Record>> {
    get_record_with_auth(pool, col, id, with_relations, None).await
}

pub async fn get_record_with_auth(
    pool: &DbPool,
    col: &Collection,
    id: &str,
    with_relations: Option<&[&str]>,
    auth: Option<&crate::core::auth::Claims>,
) -> Result<Option<Record>> {
    let meta = super::db::get_table_metadata(pool, &col.name).await?;
    let cols_sql = build_select_columns(&meta);
    let sql = format!(
        "SELECT {} FROM `{}` WHERE `{}` = ? LIMIT 1;",
        cols_sql, col.name, meta.pk_column
    );
    let row_opt = pool.fetch_optional(&sql, &[pk_to_val(id, &meta)]).await?;

    if let Some(row) = row_opt {
        let rec = json_row_to_record(&row, col, &meta)?;
        let mut items = vec![rec];
        let _ = eager_load_relations_for_collection(pool, col, &mut items, with_relations, auth).await;
        Ok(items.pop())
    } else {
        Ok(None)
    }
}

pub async fn update_record(
    pool: &DbPool,
    col: &Collection,
    id: &str,
    mut payload: Map<String, Value>,
) -> Result<Record> {
    let meta = super::db::get_table_metadata(pool, &col.name).await?;
    let now = Utc::now().to_rfc3339();

    payload.retain(|k, _| {
        !(k.eq_ignore_ascii_case(&meta.pk_column)
            || k.eq_ignore_ascii_case("id")
            || k.eq_ignore_ascii_case("created")
            || k.eq_ignore_ascii_case("created_at")
            || k.eq_ignore_ascii_case("created_by")
            || k.eq_ignore_ascii_case("collectionId")
            || k.eq_ignore_ascii_case("collectionName"))
    });

    if meta.has_updated {
        payload.insert("updated".to_string(), Value::String(now.clone()));
    }
    if meta.has_updated_at {
        payload.insert("updated_at".to_string(), resolve_timestamp_val(&meta, "updated_at", &now));
    }
    sanitize_blame_column(&meta, &mut payload, "updated_by");
    normalize_payload_for_metadata(&meta, &mut payload, false)?;
    validate_payload_lengths(col, &payload)?;

    if col.collection_type == CollectionType::Auth {
        if let Some(pass_val) = remove_key_ci(&mut payload, "password") {
            if let Some(pass_str) = pass_val.as_str() {
                if !pass_str.trim().is_empty() {
                    let hash = crate::core::auth::hash_password(pass_str)?;
                    if meta.has_column("passwordHash") {
                        payload.insert("passwordHash".to_string(), Value::String(hash.clone()));
                    }
                    if meta.has_column("password") {
                        payload.insert("password".to_string(), Value::String(hash));
                    }
                }
            }
        }
        if let Some(v) = payload.get("verified") {
            let is_verified = match v {
                Value::Bool(b) => *b,
                Value::Number(n) => n.as_i64().unwrap_or(0) == 1,
                Value::String(s) => s == "1" || s.eq_ignore_ascii_case("true"),
                _ => false,
            };
            if is_verified {
                if meta.has_column("email_verified_at") && !payload.contains_key("email_verified_at") {
                    payload.insert(
                        "email_verified_at".to_string(),
                        Value::Number(chrono::Utc::now().timestamp_millis().into()),
                    );
                }
            } else if meta.has_column("email_verified_at") && !payload.contains_key("email_verified_at") {
                payload.insert("email_verified_at".to_string(), Value::Null);
            }
        }
    }

    let mut set_clauses = Vec::new();
    let mut params = Vec::new();

    for (k, v) in &payload {
        if !meta.has_column(k) {
            continue;
        }
        set_clauses.push(format!("`{}` = ?", k));
        params.push(Val::from(v));
    }
    if set_clauses.is_empty() {
        return get_record(pool, col, id)
            .await?
            .ok_or_else(|| anyhow!("Record not found: {}", id));
    }
    params.push(pk_to_val(id, &meta));

    let sql = format!(
        "UPDATE `{}` SET {} WHERE `{}` = ?;",
        col.name,
        set_clauses.join(", "),
        meta.pk_column
    );

    let (rows_affected, _) = pool.execute(&sql, &params).await?;
    if rows_affected == 0 {
        return Err(anyhow!("Record not found: {}", id));
    }

    get_record(pool, col, id)
        .await?
        .ok_or_else(|| anyhow!("Record not found after update"))
}

pub async fn delete_record(pool: &DbPool, col: &Collection, id: &str) -> Result<bool> {
    let meta = super::db::get_table_metadata(pool, &col.name).await?;
    let sql = format!("DELETE FROM `{}` WHERE `{}` = ?;", col.name, meta.pk_column);
    let (rows_affected, _) = pool.execute(&sql, &[pk_to_val(id, &meta)]).await?;
    Ok(rows_affected > 0)
}

pub async fn get_record_tx(
    tx: &mut DbTx<'_>,
    pool: &DbPool,
    col: &Collection,
    id: &str,
) -> Result<Option<Record>> {
    let meta = super::db::get_table_metadata(pool, &col.name).await?;
    let cols_sql = build_select_columns(&meta);
    let sql = format!(
        "SELECT {} FROM `{}` WHERE `{}` = ? LIMIT 1;",
        cols_sql, col.name, meta.pk_column
    );
    let row_opt = tx.fetch_optional(pool, &sql, &[pk_to_val(id, &meta)]).await?;
    if let Some(row) = row_opt {
        Ok(Some(json_row_to_record(&row, col, &meta)?))
    } else {
        Ok(None)
    }
}

pub async fn create_record_tx(
    tx: &mut DbTx<'_>,
    pool: &DbPool,
    col: &Collection,
    mut payload: Map<String, Value>,
) -> Result<Record> {
    let meta = super::db::get_table_metadata(pool, &col.name).await?;
    let now = Utc::now().to_rfc3339();

    apply_schema_defaults(col, &mut payload);
    validate_payload_lengths(col, &payload)?;

    let custom_id = payload
        .get(&meta.pk_column)
        .or_else(|| payload.get("id"))
        .filter(|v| {
            if !meta.pk_is_auto_increment {
                return !v.is_null();
            }
            !(v.is_null()
                || v.as_str().map(|s| s.trim().is_empty()).unwrap_or(false)
                || v.as_i64() == Some(0))
        })
        .cloned();

    if let Some(Value::String(ref cid)) = custom_id {
        if !crate::api::files::is_safe_segment(cid) {
            return Err(anyhow!("Invalid record id."));
        }
    }

    let generated_str_id = if !meta.pk_is_auto_increment && custom_id.is_none() {
        Some(generate_id())
    } else {
        None
    };

    if let Some(ref gid) = generated_str_id {
        payload.insert(meta.pk_column.clone(), Value::String(gid.clone()));
        if meta.pk_column != "id" && meta.has_column("id") {
            payload.insert("id".to_string(), Value::String(gid.clone()));
        }
    }

    if meta.has_created && !payload.contains_key("created") {
        payload.insert("created".to_string(), Value::String(now.clone()));
    }
    if meta.has_updated && !payload.contains_key("updated") {
        payload.insert("updated".to_string(), Value::String(now.clone()));
    }
    if meta.has_created_at && !payload.contains_key("created_at") {
        payload.insert("created_at".to_string(), resolve_timestamp_val(&meta, "created_at", &now));
    }
    if meta.has_updated_at && !payload.contains_key("updated_at") {
        payload.insert("updated_at".to_string(), resolve_timestamp_val(&meta, "updated_at", &now));
    }
    sanitize_blame_column(&meta, &mut payload, "created_by");
    sanitize_blame_column(&meta, &mut payload, "updated_by");
    normalize_payload_for_metadata(&meta, &mut payload, true)?;

    if col.collection_type == CollectionType::Auth {
        if let Some(pass_val) = remove_key_ci(&mut payload, "password") {
            if let Some(pass_str) = pass_val.as_str() {
                let hash = crate::core::auth::hash_password(pass_str)?;
                if meta.has_column("passwordHash") {
                    payload.insert("passwordHash".to_string(), Value::String(hash.clone()));
                }
                if meta.has_column("password") {
                    payload.insert("password".to_string(), Value::String(hash));
                }
            }
        }
        if meta.has_column("tokenKey") && !payload.contains_key("tokenKey") {
            payload.insert(
                "tokenKey".to_string(),
                Value::String(crate::core::auth::generate_token_key()),
            );
        }
        if meta.has_column("role") && !payload.contains_key("role") {
            payload.insert("role".to_string(), Value::String("user".to_string()));
        }
        if meta.has_column("status") && !payload.contains_key("status") {
            payload.insert("status".to_string(), Value::String("active".to_string()));
        }
        let has_username = payload
            .get("username")
            .and_then(|u| u.as_str())
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false);
        if !has_username && meta.has_column("username") {
            let default_username =
                if let Some(email) = payload.get("email").and_then(|e| e.as_str()) {
                    email.split('@').next().unwrap_or("user").to_string()
                } else {
                    format!("user_{}", Utc::now().timestamp_subsec_millis())
                };
            payload.insert("username".to_string(), Value::String(default_username));
        }
    }

    let mut keys = Vec::new();
    let mut placeholders = Vec::new();
    let mut params = Vec::new();

    for (k, v) in &payload {
        if k.eq_ignore_ascii_case(&meta.pk_column) && meta.pk_is_auto_increment {
            let is_empty = v.is_null()
                || v.as_str().map(|s| s.trim().is_empty()).unwrap_or(false)
                || v.as_i64() == Some(0);
            if is_empty {
                continue;
            }
        }
        if !meta.has_column(k) {
            continue;
        }
        keys.push(format!("`{}`", k));
        placeholders.push("?");
        params.push(Val::from(v));
    }

    if pool.is_postgres() {
        let sql = if keys.is_empty() {
            format!("INSERT INTO \"{}\" DEFAULT VALUES RETURNING *;", col.name)
        } else {
            let pg_keys = keys.join(", ").replace('`', "\"");
            format!(
                "INSERT INTO \"{}\" ({}) VALUES ({}) RETURNING *;",
                col.name,
                pg_keys,
                placeholders.join(", ")
            )
        };
        let row = tx.fetch_one(pool, &sql, &params).await?;
        return json_row_to_record(&row, col, &meta);
    }

    let sql = if keys.is_empty() {
        if pool.is_sqlite() {
            format!("INSERT INTO `{}` DEFAULT VALUES;", col.name)
        } else {
            format!("INSERT INTO `{}` () VALUES ();", col.name)
        }
    } else {
        format!(
            "INSERT INTO `{}` ({}) VALUES ({});",
            col.name,
            keys.join(", "),
            placeholders.join(", ")
        )
    };

    let (_, last_id) = tx.execute(pool, &sql, &params).await?;

    let lookup_id = if let Some(ref gid) = generated_str_id {
        gid.clone()
    } else if let Some(ref cid) = custom_id {
        if let Some(s) = cid.as_str() {
            s.to_string()
        } else if let Some(n) = cid.as_i64() {
            n.to_string()
        } else {
            cid.to_string()
        }
    } else if let Some(lid) = last_id {
        lid.to_string()
    } else {
        return Err(anyhow!("Record created in transaction but could not resolve primary key"));
    };

    get_record_tx(tx, pool, col, &lookup_id)
        .await?
        .ok_or_else(|| anyhow!("Record was not created in transaction"))
}

pub async fn update_record_tx(
    tx: &mut DbTx<'_>,
    pool: &DbPool,
    col: &Collection,
    id: &str,
    mut payload: Map<String, Value>,
) -> Result<Record> {
    let meta = super::db::get_table_metadata(pool, &col.name).await?;
    let now = Utc::now().to_rfc3339();

    payload.retain(|k, _| {
        !(k.eq_ignore_ascii_case(&meta.pk_column)
            || k.eq_ignore_ascii_case("id")
            || k.eq_ignore_ascii_case("created")
            || k.eq_ignore_ascii_case("created_at")
            || k.eq_ignore_ascii_case("created_by")
            || k.eq_ignore_ascii_case("collectionId")
            || k.eq_ignore_ascii_case("collectionName"))
    });

    if meta.has_updated {
        payload.insert("updated".to_string(), Value::String(now.clone()));
    }
    if meta.has_updated_at {
        payload.insert("updated_at".to_string(), resolve_timestamp_val(&meta, "updated_at", &now));
    }
    sanitize_blame_column(&meta, &mut payload, "updated_by");
    normalize_payload_for_metadata(&meta, &mut payload, false)?;
    validate_payload_lengths(col, &payload)?;

    if col.collection_type == CollectionType::Auth {
        if let Some(pass_val) = remove_key_ci(&mut payload, "password") {
            if let Some(pass_str) = pass_val.as_str() {
                if !pass_str.trim().is_empty() {
                    let hash = crate::core::auth::hash_password(pass_str)?;
                    if meta.has_column("passwordHash") {
                        payload.insert("passwordHash".to_string(), Value::String(hash.clone()));
                    }
                    if meta.has_column("password") {
                        payload.insert("password".to_string(), Value::String(hash));
                    }
                }
            }
        }
        if let Some(v) = payload.get("verified") {
            let is_verified = match v {
                Value::Bool(b) => *b,
                Value::Number(n) => n.as_i64().unwrap_or(0) == 1,
                Value::String(s) => s == "1" || s.eq_ignore_ascii_case("true"),
                _ => false,
            };
            if is_verified {
                if meta.has_column("email_verified_at") && !payload.contains_key("email_verified_at") {
                    payload.insert(
                        "email_verified_at".to_string(),
                        Value::Number(chrono::Utc::now().timestamp_millis().into()),
                    );
                }
            } else if meta.has_column("email_verified_at") && !payload.contains_key("email_verified_at") {
                payload.insert("email_verified_at".to_string(), Value::Null);
            }
        }
    }

    let mut set_clauses = Vec::new();
    let mut params = Vec::new();

    for (k, v) in &payload {
        if !meta.has_column(k) {
            continue;
        }
        set_clauses.push(format!("`{}` = ?", k));
        params.push(Val::from(v));
    }
    if set_clauses.is_empty() {
        return get_record_tx(tx, pool, col, id)
            .await?
            .ok_or_else(|| anyhow!("Record not found: {}", id));
    }
    params.push(pk_to_val(id, &meta));

    let sql = format!(
        "UPDATE `{}` SET {} WHERE `{}` = ?;",
        col.name,
        set_clauses.join(", "),
        meta.pk_column
    );

    let (rows_affected, _) = tx.execute(pool, &sql, &params).await?;
    if rows_affected == 0 {
        return Err(anyhow!("Record not found: {}", id));
    }

    get_record_tx(tx, pool, col, id)
        .await?
        .ok_or_else(|| anyhow!("Record not found after update in transaction"))
}

pub async fn delete_record_tx(
    tx: &mut DbTx<'_>,
    pool: &DbPool,
    col: &Collection,
    id: &str,
) -> Result<bool> {
    let meta = super::db::get_table_metadata(pool, &col.name).await?;
    let sql = format!("DELETE FROM `{}` WHERE `{}` = ?;", col.name, meta.pk_column);
    let (rows_affected, _) = tx.execute(pool, &sql, &[pk_to_val(id, &meta)]).await?;
    Ok(rows_affected > 0)
}

/// Columns that must never be referenced from a client supplied filter. Allowing them would turn
/// `filter=password~'a'` into a blind oracle that leaks hashes / session keys character by character.
const HIDDEN_FILTER_COLUMNS: &[&str] = &[
    "password",
    "password_hash",
    "passwordhash",
    "tokenkey",
    "token_key",
    "remember_token",
    "reset_token",
];

/// SQL keywords that can never appear as a bare identifier in a filter (subqueries, DDL, DML, ...).
const DENIED_FILTER_WORDS: &[&str] = &[
    "select", "from", "where", "union", "join", "exists", "case", "when", "then", "else", "end",
    "group", "having", "order", "limit", "offset", "with", "as", "intersect", "except", "insert",
    "update", "delete", "drop", "alter", "create", "attach", "detach", "pragma", "values", "set",
    "replace", "truncate", "exec", "execute", "call", "collate", "returning",
];

/// Convert a filter expression into a SQL boolean expression using a strict whitelist
/// tokenizer. Only column names, literals, comparison operators, `AND`/`OR`/`NOT`, `LIKE`, `IS NULL`,
/// `IN (...)`, `BETWEEN` and parentheses survive. Function calls, sub-selects, comments, statement
/// separators, backslashes and cross-table references are rejected (`None`).
fn tokenize_filter(f: &str) -> Option<String> {
    if f.len() > 1000 {
        return None;
    }
    let chars: Vec<char> = f.chars().collect();
    let n = chars.len();
    let mut i = 0;
    let mut out: Vec<String> = Vec::new();

    let mut paren_depth: i32 = 0;
    while i < n {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if out.len() > 120 {
            return None;
        }
        match c {
            '(' => {
                paren_depth += 1;
                if paren_depth > 16 {
                    return None;
                }
                out.push("(".to_string());
                i += 1;
            }
            ')' => {
                if paren_depth == 0 {
                    return None;
                }
                paren_depth -= 1;
                out.push(")".to_string());
                i += 1;
            }
            ',' => {
                out.push(",".to_string());
                i += 1;
            }
            '\'' | '"' => {
                let quote = c;
                i += 1;
                let mut s = String::new();
                let mut closed = false;
                while i < n {
                    let d = chars[i];
                    if d == quote {
                        if i + 1 < n && chars[i + 1] == quote {
                            s.push(quote);
                            i += 2;
                            continue;
                        }
                        closed = true;
                        i += 1;
                        break;
                    }
                    // Backslash is an escape character on MySQL: refuse it outright.
                    if d == '\\' || d == '\0' {
                        return None;
                    }
                    s.push(d);
                    i += 1;
                    if s.len() > 256 {
                        return None;
                    }
                }
                if !closed {
                    return None;
                }
                out.push(format!("'{}'", s.replace('\'', "''")));
            }
            '&' => {
                if i + 1 < n && chars[i + 1] == '&' {
                    out.push("AND".to_string());
                    i += 2;
                } else {
                    return None;
                }
            }
            '|' => {
                if i + 1 < n && chars[i + 1] == '|' {
                    out.push("OR".to_string());
                    i += 2;
                } else {
                    return None;
                }
            }
            '=' => {
                out.push("=".to_string());
                if i + 1 < n && chars[i + 1] == '=' {
                    i += 2;
                } else {
                    i += 1;
                }
            }
            '!' => {
                if i + 1 < n && chars[i + 1] == '=' {
                    out.push("!=".to_string());
                    i += 2;
                } else if i + 1 < n && chars[i + 1] == '~' {
                    out.push("NOT LIKE".to_string());
                    i += 2;
                } else {
                    return None;
                }
            }
            '<' => {
                if i + 1 < n && chars[i + 1] == '=' {
                    out.push("<=".to_string());
                    i += 2;
                } else if i + 1 < n && chars[i + 1] == '>' {
                    out.push("<>".to_string());
                    i += 2;
                } else {
                    out.push("<".to_string());
                    i += 1;
                }
            }
            '>' => {
                if i + 1 < n && chars[i + 1] == '=' {
                    out.push(">=".to_string());
                    i += 2;
                } else {
                    out.push(">".to_string());
                    i += 1;
                }
            }
            '~' => {
                out.push("LIKE".to_string());
                i += 1;
            }
            '-' | '0'..='9' => {
                let start = i;
                if c == '-' {
                    i += 1;
                    if i >= n || !chars[i].is_ascii_digit() {
                        return None; // `--` comments and stray minus signs are not allowed
                    }
                }
                while i < n && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                out.push(chars[start..i].iter().collect());
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                let lower = word.to_ascii_lowercase();
                // `table.column` style references are not allowed
                if i < n && chars[i] == '.' {
                    return None;
                }
                let mut j = i;
                while j < n && chars[j].is_whitespace() {
                    j += 1;
                }
                let followed_by_paren = j < n && chars[j] == '(';

                match lower.as_str() {
                    "and" | "or" | "not" | "like" | "is" | "null" | "in" | "between" => {
                        out.push(lower.to_ascii_uppercase())
                    }
                    "true" => out.push("1".to_string()),
                    "false" => out.push("0".to_string()),
                    _ => {
                        if followed_by_paren
                            || word.len() > 64
                            || DENIED_FILTER_WORDS.contains(&lower.as_str())
                            || HIDDEN_FILTER_COLUMNS.contains(&lower.as_str())
                        {
                            return None;
                        }
                        out.push(format!("`{}`", word));
                    }
                }
            }
            _ => return None,
        }
    }

    if out.is_empty() || paren_depth != 0 {
        None
    } else {
        Some(out.join(" "))
    }
}

fn parse_filter_expression(raw: &str, col: &Collection) -> Result<String> {
    let f = raw.trim();
    if f.is_empty() {
        return Ok(String::new());
    }

    let has_operator = f.contains('=')
        || f.contains('~')
        || f.contains('>')
        || f.contains('<')
        || f.to_uppercase().contains(" LIKE ")
        || f.to_uppercase().contains(" IS ")
        || f.to_uppercase().contains(" IN ");

    if !has_operator {
        // Quick keyword search across id and text columns. The keyword is reduced to a harmless
        // literal: no backslashes / NULs, quotes doubled, LIKE wildcards escaped with `!`.
        let kw: String = f
            .chars()
            .filter(|c| *c != '\\' && *c != '\0')
            .take(100)
            .collect();
        let safe_kw = kw
            .replace('!', "!!")
            .replace('%', "!%")
            .replace('_', "!_")
            .replace('\'', "''");
        let like = |column: &str| format!("`{}` LIKE '%{}%' ESCAPE '!'", column, safe_kw);
        let mut clauses = vec![like("id")];
        if col.collection_type == CollectionType::Auth {
            clauses.push(like("email"));
            clauses.push(like("username"));
        }
        for field in &col.schema {
            if matches!(
                field.field_type,
                FieldType::Text | FieldType::Email | FieldType::Url | FieldType::Select
            ) && super::db::is_safe_identifier(&field.name)
                && !HIDDEN_FILTER_COLUMNS.contains(&field.name.to_ascii_lowercase().as_str())
            {
                clauses.push(like(&field.name));
            }
        }
        return Ok(format!("WHERE ({})", clauses.join(" OR ")));
    }

    match tokenize_filter(f) {
        Some(expr) => Ok(format!("WHERE {}", expr)),
        // Anything outside the whitelist matches nothing instead of reaching the database.
        None => Ok("WHERE 1 = 0".to_string()),
    }
}

fn build_filter_and_sort_sql(
    meta: &TableMetadata,
    col: &Collection,
    sort: Option<&str>,
    filter: Option<&str>,
) -> Result<(String, String)> {
    let filter_sql = match filter {
        Some(f) => parse_filter_expression(f, col)?,
        None => String::new(),
    };

    let default_sort = if meta.has_created {
        "ORDER BY `created` DESC".to_string()
    } else if meta.has_created_at {
        "ORDER BY `created_at` DESC".to_string()
    } else {
        format!("ORDER BY `{}` DESC", meta.pk_column)
    };

    let sort_sql = if let Some(s) = sort {
        if !s.trim().is_empty() {
            let mut valid_parts = Vec::new();
            for item in s.split(',') {
                let item = item.trim();
                let (raw_col, is_desc) = if let Some(stripped) = item.strip_prefix('-') {
                    (stripped, true)
                } else if let Some(stripped) = item.strip_prefix('+') {
                    (stripped, false)
                } else {
                    (item, false)
                };

                if HIDDEN_FILTER_COLUMNS
                    .iter()
                    .any(|h| h.eq_ignore_ascii_case(raw_col))
                {
                    continue;
                }

                let target_col = meta
                    .columns
                    .iter()
                    .find(|c| c.name.eq_ignore_ascii_case(raw_col))
                    .map(|c| c.name.clone())
                    .or_else(|| {
                        if raw_col.eq_ignore_ascii_case("created") && meta.has_created_at {
                            Some("created_at".to_string())
                        } else if raw_col.eq_ignore_ascii_case("updated") && meta.has_updated_at {
                            Some("updated_at".to_string())
                        } else if raw_col.eq_ignore_ascii_case("id") && meta.pk_column != "id" {
                            Some(meta.pk_column.clone())
                        } else {
                            None
                        }
                    });

                if let Some(c) = target_col {
                    if is_desc {
                        valid_parts.push(format!("`{}` DESC", c));
                    } else {
                        valid_parts.push(format!("`{}` ASC", c));
                    }
                }
            }

            if !valid_parts.is_empty() {
                format!("ORDER BY {}", valid_parts.join(", "))
            } else {
                default_sort
            }
        } else {
            default_sort
        }
    } else {
        default_sort
    };

    Ok((filter_sql, sort_sql))
}

/// Parses relation specification like "user", "user(id,username,email)", or "user:id,username,email"
fn parse_relation_token(raw: &str) -> (String, Option<Vec<String>>) {
    let s = raw.trim();
    if let Some(open) = s.find('(') {
        if let Some(close) = s.rfind(')') {
            if close > open {
                let rel = s[..open].trim().to_string();
                let f_str = &s[open + 1..close];
                let fields: Vec<String> = f_str
                    .split(',')
                    .map(|f| f.trim().to_string())
                    .filter(|f| !f.is_empty())
                    .collect();
                return (rel, if fields.is_empty() { None } else { Some(fields) });
            }
        }
    }
    if let Some(colon) = s.find(':') {
        let rel = s[..colon].trim().to_string();
        let f_str = &s[colon + 1..];
        let fields: Vec<String> = f_str
            .split([',', ';'])
            .map(|f| f.trim().to_string())
            .filter(|f| !f.is_empty())
            .collect();
        return (rel, if fields.is_empty() { None } else { Some(fields) });
    }
    (s.to_string(), None)
}

fn is_hidden_sensitive_column(name: &str) -> bool {
    HIDDEN_FILTER_COLUMNS
        .iter()
        .any(|h| name.eq_ignore_ascii_case(h))
}

/// Eager-load relations for a collection and strip raw foreign-key columns when
/// `col.hide_foreign_keys` is enabled and the embedded relation object is active.
pub async fn eager_load_relations_for_collection(
    pool: &DbPool,
    col: &Collection,
    records: &mut [Record],
    with_relations: Option<&[&str]>,
    auth: Option<&crate::core::auth::Claims>,
) -> Result<()> {
    let res = eager_load_relations_with_auth(
        pool,
        &col.name,
        col.auto_load_relations,
        records,
        with_relations,
        col.resource_relation_fields.as_ref(),
        auth,
    )
    .await;

    if col.hide_foreign_keys && !records.is_empty() {
        let should_skip = with_relations
            .map(|list| list.iter().any(|w| w.eq_ignore_ascii_case("none") || w.eq_ignore_ascii_case("false")))
            .unwrap_or_else(|| !crate::core::env::Env::auto_load_relations() && !col.auto_load_relations);
        if !should_skip {
            if let Ok(all_relations) = super::db::get_table_relations(pool, &col.name).await {
                let active_rels: Vec<&super::db::DetectedRelation> = if let Some(with_list) = with_relations {
                    if with_list.iter().any(|w| *w == "*" || w.eq_ignore_ascii_case("all")) {
                        all_relations.iter().collect()
                    } else {
                        all_relations
                            .iter()
                            .filter(|r| {
                                with_list.iter().any(|item| {
                                    let (spec_name, _) = parse_relation_token(item);
                                    spec_name.eq_ignore_ascii_case(&r.relation_name)
                                        || spec_name.eq_ignore_ascii_case(&r.column)
                                })
                            })
                            .collect()
                    }
                } else {
                    all_relations.iter().collect()
                };

                for rel in active_rels {
                    if rel.column.eq_ignore_ascii_case(&rel.relation_name) {
                        continue;
                    }
                    for rec in records.iter_mut() {
                        if rec.data.contains_key(&rel.relation_name) {
                            rec.data.remove(&rel.column);
                        }
                    }
                }
            }
        }
    }

    res
}

pub async fn eager_load_relations(
    pool: &DbPool,
    table_name: &str,
    auto_load_default: bool,
    records: &mut [Record],
    with_relations: Option<&[&str]>,
    relation_fields_map: Option<&std::collections::HashMap<String, Vec<String>>>,
) -> Result<()> {
    eager_load_relations_with_auth(
        pool,
        table_name,
        auto_load_default,
        records,
        with_relations,
        relation_fields_map,
        None,
    )
    .await
}

struct PreparedRelationFetch<'a> {
    rels: Vec<&'a super::db::DetectedRelation>,
    requested_fields: Option<Vec<String>>,
    ids: Vec<Val>,
}

async fn fetch_relation_map<'a>(
    pool: &'a DbPool,
    rels: Vec<&'a super::db::DetectedRelation>,
    requested_fields: Option<Vec<String>>,
    ids: Vec<Val>,
    auth: Option<&'a crate::core::auth::Claims>,
) -> (Vec<&'a super::db::DetectedRelation>, std::collections::HashMap<String, Value>) {
    let rel = rels[0];
    let target_col = super::db::get_collection_by_name_or_id(pool, &rel.target_table)
        .await
        .ok()
        .flatten();

    let (cols_select, filter_fields) = if let Some(ref fields) = requested_fields {
        let target_meta = super::db::get_table_metadata(pool, &rel.target_table).await.ok();
        let mut selected_cols: Vec<String> = Vec::new();
        // Always ensure target_pk is included in the SELECT query so foreign rows can be mapped back
        selected_cols.push(rel.target_pk.clone());

        for f in fields {
            let clean = f.trim();
            if clean.is_empty() || is_hidden_sensitive_column(clean) {
                continue;
            }
            // Check if valid identifier (alphanumeric and underscore) to protect against injection
            if !clean.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_') {
                continue;
            }
            if let Some(ref meta) = target_meta {
                if !meta.has_column(clean) {
                    continue;
                }
            }
            if !selected_cols.iter().any(|c| c.eq_ignore_ascii_case(clean)) {
                selected_cols.push(clean.to_string());
            }
        }

        let cols_str = selected_cols
            .iter()
            .map(|c| format!("`{}`", c))
            .collect::<Vec<_>>()
            .join(", ");
        (cols_str, Some(fields.clone()))
    } else {
        let default_str = if rel.display_col == rel.target_pk {
            format!("`{}`", rel.target_pk)
        } else {
            format!("`{}`, `{}`", rel.target_pk, rel.display_col)
        };
        (default_str, None)
    };

    let mut rows = Vec::new();
    for chunk in ids.chunks(500) {
        let placeholders = vec!["?"; chunk.len()].join(", ");
        let sql = format!(
            "SELECT {} FROM `{}` WHERE `{}` IN ({});",
            cols_select, rel.target_table, rel.target_pk, placeholders
        );
        if let Ok(mut chunk_rows) = pool.fetch_all(&sql, chunk).await {
            rows.append(&mut chunk_rows);
        }
    }

    let mut map: std::collections::HashMap<String, Value> = std::collections::HashMap::with_capacity(rows.len());
    for row in rows {
        if let Some(ref tc) = target_col {
            if let Some(row_obj) = row.as_object() {
                if crate::core::auth::check_permission(
                    crate::core::auth::RecordAction::View,
                    tc,
                    auth,
                    Some(row_obj),
                )
                .is_err()
                {
                    continue;
                }
            }
        }
        let pk_val = json_get_str(&row, &rel.target_pk);
        let pk_val = if pk_val.is_empty() {
            json_get_str(&row, "id")
        } else {
            pk_val
        };

        let mut rel_obj = Map::new();
        if let Value::Object(obj) = row {
            for (k, v) in obj {
                if is_hidden_sensitive_column(&k) {
                    continue;
                }
                if let Some(ref allowed) = filter_fields {
                    if allowed.iter().any(|af| af.eq_ignore_ascii_case(&k))
                        || k.eq_ignore_ascii_case(&rel.target_pk)
                        || k == "id"
                    {
                        rel_obj.insert(k, v);
                    }
                } else {
                    rel_obj.insert(k, v);
                }
            }
        }
        if !rel_obj.contains_key("id") && !pk_val.is_empty() {
            rel_obj.insert("id".to_string(), Value::String(pk_val.clone()));
        }

        map.insert(pk_val, Value::Object(rel_obj));
    }

    (rels, map)
}

pub async fn eager_load_relations_with_auth(
    pool: &DbPool,
    table_name: &str,
    auto_load_default: bool,
    records: &mut [Record],
    with_relations: Option<&[&str]>,
    relation_fields_map: Option<&std::collections::HashMap<String, Vec<String>>>,
    auth: Option<&crate::core::auth::Claims>,
) -> Result<()> {
    if records.is_empty() {
        return Ok(());
    }

    if let Some(with_list) = with_relations {
        if with_list.iter().any(|w| w.eq_ignore_ascii_case("none") || w.eq_ignore_ascii_case("false")) {
            return Ok(());
        }
    } else {
        // Cek global option dari .env (AUTO_LOAD_RELATIONS) secara lock-free.
        // Jika true: semua relasi di-load secara eager loading.
        // Jika false: fallback ke pengaturan per-tabel di dashboard (auto_load_default).
        let global_auto_load = crate::core::env::Env::auto_load_relations();

        if !global_auto_load && !auto_load_default {
            return Ok(());
        }
    }

    let all_relations = super::db::get_table_relations(pool, table_name).await?;
    if all_relations.is_empty() {
        return Ok(());
    }

    let target_relations: Vec<(&super::db::DetectedRelation, Option<Vec<String>>)> = if let Some(with_list) = with_relations {
        if with_list.iter().any(|w| *w == "*" || w.eq_ignore_ascii_case("all")) {
            // When all relations (*) are loaded, always use default relation fields (id + display column)
            all_relations.iter().map(|r| (r, None)).collect()
        } else {
            let mut matched = Vec::new();
            for item in with_list {
                let (spec_name, inline_fields) = parse_relation_token(item);
                for r in &all_relations {
                    if spec_name.eq_ignore_ascii_case(&r.relation_name) || spec_name.eq_ignore_ascii_case(&r.column) {
                        let final_fields = inline_fields.clone().or_else(|| {
                            relation_fields_map.and_then(|m| m.get(&r.relation_name).or_else(|| m.get(&r.column))).cloned()
                        });
                        matched.push((r, final_fields));
                    }
                }
            }
            matched
        }
    } else {
        // Fallback default relation loading: standard default fields
        all_relations.iter().map(|r| (r, None)).collect()
    };

    type RelationGroupKey = (String, String, String, Option<Vec<String>>);
    let mut group_indices: std::collections::HashMap<RelationGroupKey, usize> =
        std::collections::HashMap::with_capacity(target_relations.len());
    let mut group_seen: Vec<std::collections::HashSet<String>> = Vec::with_capacity(target_relations.len());
    let mut prepared: Vec<PreparedRelationFetch<'_>> = Vec::with_capacity(target_relations.len());

    for (rel, requested_fields) in target_relations {
        let mut raw_ids = Vec::new();
        for rec in records.iter() {
            let val_opt = rec.data.get(&rel.column).or_else(|| rec.data.get(&rel.relation_name));
            if let Some(val) = val_opt {
                if val.is_null() {
                    continue;
                }
                let id_str = match val {
                    Value::String(s) => s.trim().to_string(),
                    Value::Number(n) => n.to_string(),
                    _ => String::new(),
                };
                if !id_str.is_empty() && id_str != "0" {
                    raw_ids.push(id_str);
                }
            }
        }

        if raw_ids.is_empty() {
            continue;
        }

        let fields_key = requested_fields.as_ref().map(|fields| {
            let mut norm: Vec<String> = fields.iter().map(|f| f.trim().to_ascii_lowercase()).collect();
            norm.sort();
            norm
        });
        let key: RelationGroupKey = (
            rel.target_table.to_ascii_lowercase(),
            rel.target_pk.to_ascii_lowercase(),
            rel.display_col.to_ascii_lowercase(),
            fields_key,
        );

        let idx = if let Some(&existing_idx) = group_indices.get(&key) {
            prepared[existing_idx].rels.push(rel);
            existing_idx
        } else {
            let new_idx = prepared.len();
            group_indices.insert(key, new_idx);
            group_seen.push(std::collections::HashSet::new());
            prepared.push(PreparedRelationFetch {
                rels: vec![rel],
                requested_fields,
                ids: Vec::new(),
            });
            new_idx
        };

        let seen = &mut group_seen[idx];
        let ids = &mut prepared[idx].ids;
        for id_str in raw_ids {
            if seen.insert(id_str.clone()) {
                if let Ok(num) = id_str.parse::<i64>() {
                    ids.push(Val::Int(num));
                } else {
                    ids.push(Val::from(id_str));
                }
            }
        }
    }

    if prepared.is_empty() {
        return Ok(());
    }

    let fetched_maps = if prepared.len() == 1 {
        let item = prepared.pop().unwrap();
        vec![fetch_relation_map(pool, item.rels, item.requested_fields, item.ids, auth).await]
    } else {
        let futs = prepared.into_iter().map(|item| {
            fetch_relation_map(pool, item.rels, item.requested_fields, item.ids, auth)
        });
        futures::future::join_all(futs).await
    };

    for (rels, map) in fetched_maps {
        for rel in rels {
            for rec in records.iter_mut() {
                let fk_val = rec.data.get(&rel.column).cloned();
                if let Some(val) = fk_val {
                    let id_str = match val {
                        Value::String(ref s) => s.trim().to_string(),
                        Value::Number(ref n) => n.to_string(),
                        _ => String::new(),
                    };
                    if let Some(related_data) = map.get(&id_str) {
                        rec.data.insert(rel.relation_name.clone(), related_data.clone());
                    } else if !id_str.is_empty() && id_str != "0" {
                        rec.data.insert(rel.relation_name.clone(), Value::Null);
                    }
                }
            }
        }
    }

    Ok(())
}

pub async fn get_all_records(
    pool: &DbPool,
    col: &Collection,
    sort: Option<&str>,
    filter: Option<&str>,
) -> Result<Vec<Record>> {
    get_all_records_with(pool, col, sort, filter, None).await
}

pub async fn get_all_records_with(
    pool: &DbPool,
    col: &Collection,
    sort: Option<&str>,
    filter: Option<&str>,
    with_relations: Option<&[&str]>,
) -> Result<Vec<Record>> {
    get_all_records_with_limit(pool, col, sort, filter, with_relations, None, None).await
}

pub async fn get_all_records_with_limit(
    pool: &DbPool,
    col: &Collection,
    sort: Option<&str>,
    filter: Option<&str>,
    with_relations: Option<&[&str]>,
    limit: Option<usize>,
    offset: Option<usize>,
) -> Result<Vec<Record>> {
    get_all_records_with_limit_auth(pool, col, sort, filter, with_relations, limit, offset, None).await
}

pub async fn get_all_records_with_limit_auth(
    pool: &DbPool,
    col: &Collection,
    sort: Option<&str>,
    filter: Option<&str>,
    with_relations: Option<&[&str]>,
    limit: Option<usize>,
    offset: Option<usize>,
    auth: Option<&crate::core::auth::Claims>,
) -> Result<Vec<Record>> {
    let meta = super::db::get_table_metadata(pool, &col.name).await?;
    let (filter_sql, sort_sql) = build_filter_and_sort_sql(&meta, col, sort, filter)?;

    let limit_clause = match limit {
        Some(lim) => {
            if let Some(off) = offset {
                format!("LIMIT {} OFFSET {}", lim, off)
            } else {
                format!("LIMIT {}", lim)
            }
        }
        None => {
            let default_cap = crate::core::env::Env::get_int("MAX_ALL_RECORDS", 5000).clamp(1, 100_000);
            if let Some(off) = offset {
                format!("LIMIT {} OFFSET {}", default_cap, off)
            } else {
                format!("LIMIT {}", default_cap)
            }
        }
    };

    let cols_sql = build_select_columns(&meta);
    let sql = format!(
        "SELECT {} FROM `{}` {} {} {};",
        cols_sql, col.name, filter_sql, sort_sql, limit_clause
    );
    let rows = pool.fetch_all(&sql, &[]).await?;

    let has_bool_or_json = col.collection_type == CollectionType::Auth
        || col
            .schema
            .iter()
            .any(|f| matches!(f.field_type, FieldType::Bool | FieldType::Json));
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(json_row_into_record_fast(row, col, &meta, has_bool_or_json)?);
    }

    let _ = eager_load_relations_for_collection(pool, col, &mut items, with_relations, auth).await;

    Ok(items)
}

pub async fn list_records(
    pool: &DbPool,
    col: &Collection,
    page: i64,
    per_page: i64,
    sort: Option<&str>,
    filter: Option<&str>,
) -> Result<PaginatedRecords> {
    list_records_with(pool, col, page, per_page, sort, filter, None).await
}

pub async fn list_records_with(
    pool: &DbPool,
    col: &Collection,
    page: i64,
    per_page: i64,
    sort: Option<&str>,
    filter: Option<&str>,
    with_relations: Option<&[&str]>,
) -> Result<PaginatedRecords> {
    list_records_with_auth(pool, col, page, per_page, sort, filter, with_relations, None).await
}

pub async fn list_records_with_auth(
    pool: &DbPool,
    col: &Collection,
    page: i64,
    per_page: i64,
    sort: Option<&str>,
    filter: Option<&str>,
    with_relations: Option<&[&str]>,
    auth: Option<&crate::core::auth::Claims>,
) -> Result<PaginatedRecords> {
    list_records_with_options(
        pool,
        col,
        page,
        per_page,
        sort,
        filter,
        with_relations,
        auth,
        false,
    )
    .await
}

pub async fn list_records_with_options(
    pool: &DbPool,
    col: &Collection,
    page: i64,
    per_page: i64,
    sort: Option<&str>,
    filter: Option<&str>,
    with_relations: Option<&[&str]>,
    auth: Option<&crate::core::auth::Claims>,
    skip_total: bool,
) -> Result<PaginatedRecords> {
    if per_page <= 0 {
        let items = get_all_records_with_limit_auth(pool, col, sort, filter, with_relations, Some(5000), None, auth).await?;
        let total_items = items.len() as i64;
        return Ok(PaginatedRecords {
            page: 1,
            per_page: total_items,
            total_items,
            total_pages: 1,
            items,
        });
    }

    let page = page.max(1);
    let per_page = per_page.clamp(1, 5000);
    let offset = page.saturating_sub(1).saturating_mul(per_page);

    let meta = super::db::get_table_metadata(pool, &col.name).await?;
    let (filter_sql, sort_sql) = build_filter_and_sort_sql(&meta, col, sort, filter)?;
    let cols_sql = build_select_columns(&meta);

    let sql = format!(
        "SELECT {} FROM `{}` {} {} LIMIT ? OFFSET ?;",
        cols_sql, col.name, filter_sql, sort_sql
    );
    let bind_params = [Val::Int(per_page), Val::Int(offset)];

    let (total_items, total_pages, rows) = if skip_total {
        let rows = pool.fetch_all(&sql, &bind_params).await?;
        (-1, -1, rows)
    } else {
        // Execute COUNT(*) and SELECT items concurrently in parallel to halve pagination latency
        let count_sql = format!(
            "SELECT COUNT(*) as `total` FROM `{}` {};",
            col.name, filter_sql
        );
        let (total_row_res, rows_res) = tokio::join!(
            pool.fetch_one(&count_sql, &[]),
            pool.fetch_all(&sql, &bind_params)
        );

        let total_row = total_row_res?;
        let rows = rows_res?;
        let total_items = json_get_i64(&total_row, "total");
        let total_pages = if total_items <= 0 {
            1
        } else {
            total_items.saturating_add(per_page - 1) / per_page
        };
        (total_items, total_pages, rows)
    };

    let has_bool_or_json = col.collection_type == CollectionType::Auth
        || col
            .schema
            .iter()
            .any(|f| matches!(f.field_type, FieldType::Bool | FieldType::Json));
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(json_row_into_record_fast(row, col, &meta, has_bool_or_json)?);
    }

    let _ = eager_load_relations_for_collection(pool, col, &mut items, with_relations, auth).await;

    Ok(PaginatedRecords {
        page,
        per_page,
        total_items,
        total_pages,
        items,
    })
}

fn canonical_field_name<'a>(raw_name: &'a str, col: &'a Collection) -> &'a str {
    if raw_name.eq_ignore_ascii_case("username") {
        return "username";
    }
    if raw_name.eq_ignore_ascii_case("email") {
        return "email";
    }
    if raw_name.eq_ignore_ascii_case("emailVisibility") {
        return "emailVisibility";
    }
    if raw_name.eq_ignore_ascii_case("verified") {
        return "verified";
    }
    for f in &col.schema {
        if f.name.eq_ignore_ascii_case(raw_name) {
            return &f.name;
        }
    }
    raw_name
}

#[derive(Clone, Copy)]
enum FieldKind {
    Normal,
    Bool,
    Json,
}

#[inline]
fn resolve_field_kind(name: &str, col: &Collection) -> FieldKind {
    if name == "verified" || name == "emailVisibility" {
        return FieldKind::Bool;
    }
    for f in &col.schema {
        if f.name == name {
            return match f.field_type {
                FieldType::Bool => FieldKind::Bool,
                FieldType::Json => FieldKind::Json,
                _ => FieldKind::Normal,
            };
        }
    }
    FieldKind::Normal
}

#[inline]
fn map_record_field_value(raw_val: Value, kind: FieldKind) -> Value {
    match kind {
        FieldKind::Bool => match raw_val {
            Value::Bool(b) => Value::Bool(b),
            Value::Number(n) => Value::Bool(n.as_i64().unwrap_or(0) != 0),
            Value::String(s) => Value::Bool(s == "1" || s.eq_ignore_ascii_case("true")),
            _ => Value::Bool(false),
        },
        FieldKind::Json => {
            if let Value::String(s) = raw_val {
                serde_json::from_str::<Value>(&s).unwrap_or(Value::String(s))
            } else {
                raw_val
            }
        }
        FieldKind::Normal => raw_val,
    }
}

fn json_row_into_record_fast(
    row: Value,
    col: &Collection,
    meta: &TableMetadata,
    has_bool_or_json: bool,
) -> Result<Record> {
    let id_str = json_get_str(&row, &meta.pk_column);
    let id_str = if id_str.is_empty() {
        json_get_str(&row, "id")
    } else {
        id_str
    };

    let data = match row {
        Value::Object(mut obj) => {
            let needs_rebuild = obj
                .keys()
                .any(|k| is_hidden_sensitive_column(k) || canonical_field_name(k, col) != k);

            if !needs_rebuild {
                if has_bool_or_json {
                    for (k, v) in obj.iter_mut() {
                        let kind = resolve_field_kind(k, col);
                        if !matches!(kind, FieldKind::Normal) {
                            let taken = std::mem::replace(v, Value::Null);
                            *v = map_record_field_value(taken, kind);
                        }
                    }
                }
                if !obj.contains_key("id") && !id_str.is_empty() {
                    obj.insert("id".to_string(), Value::String(id_str.clone()));
                }
                obj
            } else {
                let mut out = Map::with_capacity(obj.len() + 1);
                for (raw_name, raw_val) in obj {
                    if is_hidden_sensitive_column(&raw_name) {
                        continue;
                    }
                    let name = canonical_field_name(&raw_name, col);
                    let kind = if has_bool_or_json {
                        resolve_field_kind(name, col)
                    } else {
                        FieldKind::Normal
                    };
                    let key = if name == raw_name {
                        raw_name
                    } else {
                        name.to_string()
                    };
                    out.insert(key, map_record_field_value(raw_val, kind));
                }
                if !out.contains_key("id") && !id_str.is_empty() {
                    out.insert("id".to_string(), Value::String(id_str.clone()));
                }
                out
            }
        }
        _ => Map::new(),
    };

    Ok(Record { id: id_str, data })
}

fn json_row_into_record(row: Value, col: &Collection, meta: &TableMetadata) -> Result<Record> {
    let has_bool_or_json = col.collection_type == CollectionType::Auth
        || col
            .schema
            .iter()
            .any(|f| matches!(f.field_type, FieldType::Bool | FieldType::Json));
    json_row_into_record_fast(row, col, meta, has_bool_or_json)
}

fn json_row_to_record(row: &Value, col: &Collection, meta: &TableMetadata) -> Result<Record> {
    json_row_into_record(row.clone(), col, meta)
}

/// Count records matching an optional filter (compatible with Padi Framework `count` query).
pub async fn count_records(
    pool: &DbPool,
    col: &Collection,
    filter: Option<&str>,
) -> Result<i64> {
    let meta = super::db::get_table_metadata(pool, &col.name).await?;
    let (filter_sql, _) = build_filter_and_sort_sql(&meta, col, None, filter)?;
    let count_sql = format!(
        "SELECT COUNT(*) as `total` FROM `{}` {};",
        col.name, filter_sql
    );
    let total_row = pool.fetch_one(&count_sql, &[]).await?;
    Ok(json_get_i64(&total_row, "total"))
}

/// Delete multiple records in a single batch query using `WHERE pk IN (?, ...)` (ported from Padi Framework).
pub async fn delete_records_batch(
    pool: &DbPool,
    col: &Collection,
    ids: &[String],
) -> Result<u64> {
    if ids.is_empty() {
        return Ok(0);
    }
    let meta = super::db::get_table_metadata(pool, &col.name).await?;
    let mut total_deleted = 0u64;
    for chunk in ids.chunks(500) {
        let placeholders = vec!["?"; chunk.len()].join(", ");
        let params: Vec<Val> = chunk.iter().map(|id| pk_to_val(id, &meta)).collect();
        let sql = format!(
            "DELETE FROM `{}` WHERE `{}` IN ({});",
            col.name, meta.pk_column, placeholders
        );
        let (rows_affected, _) = pool.execute(&sql, &params).await?;
        total_deleted += rows_affected;
    }
    Ok(total_deleted)
}

/// Filter record fields in-place when `?fields=id,name` or `?select=id,name` is requested.
pub fn project_record_fields(rec: &mut Record, fields: Option<&[&str]>) {
    let Some(field_list) = fields else {
        return;
    };
    if field_list.is_empty() || field_list.iter().any(|f| *f == "*") {
        return;
    }
    rec.data.retain(|k, _| {
        k.eq_ignore_ascii_case("id")
            || field_list.iter().any(|f| f.eq_ignore_ascii_case(k))
    });
}

#[cfg(test)]
mod tests {
    use super::is_hidden_sensitive_column;

    #[test]
    fn test_hidden_sensitive_columns_filter() {
        for sensitive in [
            "password",
            "password_hash",
            "passwordHash",
            "PASSWORDHASH",
            "tokenKey",
            "token_key",
            "remember_token",
            "reset_token",
        ] {
            assert!(
                is_hidden_sensitive_column(sensitive),
                "expected '{}' to be hidden",
                sensitive
            );
        }

        for safe in ["id", "name", "email", "username", "avatar", "created_at"] {
            assert!(
                !is_hidden_sensitive_column(safe),
                "expected '{}' to be allowed",
                safe
            );
        }
    }
}
