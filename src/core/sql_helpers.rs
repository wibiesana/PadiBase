use serde_json::{json, Map, Value};

use crate::core::app::AppState;
use crate::core::auth::Claims;
use crate::core::db::Val;

pub const MAX_UNPAGINATED_CUSTOM_ROWS: usize = 5000;

fn param_value_to_val(key: &str, v: &Value) -> Val {
    match v {
        Value::Null => Val::Null,
        Value::Bool(b) => Val::Bool(*b),
        Value::Number(n) => n
            .as_i64()
            .map(Val::Int)
            .unwrap_or_else(|| Val::Float(n.as_f64().unwrap_or(0.0))),
        Value::String(s) => {
            let k_lower = key.to_lowercase();
            if k_lower == "limit"
                || k_lower == "offset"
                || k_lower == "page"
                || k_lower == "per_page"
                || k_lower == "perpage"
            {
                if let Ok(num) = s.trim().parse::<i64>() {
                    return Val::Int(num);
                }
            }
            Val::Str(s.clone())
        }
        other => Val::Str(other.to_string()),
    }
}

/// Split multiple SQL statements by `;` while ignoring semicolons inside quotes/backticks.
pub fn split_sql_statements(raw_sql: &str) -> Vec<String> {
    let mut stmts = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut in_backtick = false;
    let mut chars = raw_sql.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\'' && !in_double && !in_backtick {
            current.push(c);
            if in_single {
                if chars.peek() == Some(&'\'') {
                    if let Some(esc) = chars.next() {
                        current.push(esc);
                    }
                } else {
                    in_single = false;
                }
            } else {
                in_single = true;
            }
        } else if c == '"' && !in_single && !in_backtick {
            in_double = !in_double;
            current.push(c);
        } else if c == '`' && !in_single && !in_double {
            in_backtick = !in_backtick;
            current.push(c);
        } else if c == ';' && !in_single && !in_double && !in_backtick {
            let trimmed = current.trim();
            if !trimmed.is_empty() {
                stmts.push(trimmed.to_string());
            }
            current.clear();
        } else {
            current.push(c);
        }
    }

    let trimmed = current.trim();
    if !trimmed.is_empty() {
        stmts.push(trimmed.to_string());
    }
    stmts
}

/// Compile a custom SQL query supporting:
/// - `@request.auth.id`, `@request.auth.email`, `@request.auth.role`
/// - Named parameters `:param_name` or `{{param_name}}`
/// - Positional parameters `?`
/// Uses zero-allocation byte slice scanning on the hot path.
pub fn compile_custom_sql(
    sql: &str,
    named_params: &Map<String, Value>,
    positional_params: &[Value],
    auth: Option<&Claims>,
) -> (String, Vec<Val>) {
    let bytes = sql.as_bytes();
    let len = bytes.len();
    let mut out_sql = String::with_capacity(len + 16);
    let mut binds: Vec<Val> = Vec::with_capacity(8);
    let mut pos_idx = 0usize;

    let mut in_single = false;
    let mut in_double = false;
    let mut in_backtick = false;

    let mut i = 0usize;
    let mut seg_start = 0usize;

    let resolve_named = |name: &str| -> Val {
        match name {
            "auth_id" | "request.auth.id" => auth
                .map(|c| Val::from(c.sub.as_str()))
                .unwrap_or(Val::Null),
            "auth_email" | "request.auth.email" => auth
                .map(|c| Val::from(c.email.as_str()))
                .unwrap_or(Val::Null),
            "auth_role" | "request.auth.role" => auth
                .map(|c| Val::from(c.role.as_str()))
                .unwrap_or(Val::Null),
            _ => {
                if let Some(v) = named_params.get(name) {
                    return param_value_to_val(name, v);
                }
                for (k, v) in named_params {
                    if k.eq_ignore_ascii_case(name) {
                        return param_value_to_val(k, v);
                    }
                }
                Val::Null
            }
        }
    };

    while i < len {
        let b = bytes[i];

        if b == b'\'' && !in_double && !in_backtick {
            if in_single {
                if i + 1 < len && bytes[i + 1] == b'\'' {
                    i += 2;
                    continue;
                } else {
                    in_single = false;
                }
            } else {
                in_single = true;
            }
            i += 1;
            continue;
        }

        if b == b'"' && !in_single && !in_backtick {
            in_double = !in_double;
            i += 1;
            continue;
        }

        if b == b'`' && !in_single && !in_double {
            in_backtick = !in_backtick;
            i += 1;
            continue;
        }

        if !in_single && !in_double && !in_backtick {
            if b == b'@' {
                let rest = &bytes[i..];
                let matched_token = if rest.len() >= 16 && rest[..16].eq_ignore_ascii_case(b"@request.auth.id") {
                    Some((16, "request.auth.id"))
                } else if rest.len() >= 19 && rest[..19].eq_ignore_ascii_case(b"@request.auth.email") {
                    Some((19, "request.auth.email"))
                } else if rest.len() >= 18 && rest[..18].eq_ignore_ascii_case(b"@request.auth.role") {
                    Some((18, "request.auth.role"))
                } else if rest.len() >= 15 && rest[..15].eq_ignore_ascii_case(b"@last_insert_id") {
                    Some((15, "last_insert_id"))
                } else if rest.len() >= 8 && rest[..8].eq_ignore_ascii_case(b"@last_id") {
                    Some((8, "last_id"))
                } else {
                    None
                };

                if let Some((tok_len, key)) = matched_token {
                    out_sql.push_str(&sql[seg_start..i]);
                    out_sql.push('?');
                    binds.push(resolve_named(key));
                    i += tok_len;
                    seg_start = i;
                    continue;
                }
            }

            if b == b'{' && i + 1 < len && bytes[i + 1] == b'{' {
                let mut end = i + 2;
                while end + 1 < len && !(bytes[end] == b'}' && bytes[end + 1] == b'}') {
                    end += 1;
                }
                if end + 1 < len && bytes[end] == b'}' && bytes[end + 1] == b'}' {
                    let clean_name = sql[i + 2..end].trim();
                    if !clean_name.is_empty() {
                        out_sql.push_str(&sql[seg_start..i]);
                        out_sql.push('?');
                        binds.push(resolve_named(clean_name));
                        i = end + 2;
                        seg_start = i;
                        continue;
                    }
                }
            }

            if b == b':' {
                if i + 1 < len && bytes[i + 1] == b':' {
                    i += 2;
                    continue;
                }
                if i + 1 < len && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'_') {
                    let mut end = i + 1;
                    while end < len
                        && (bytes[end].is_ascii_alphanumeric()
                            || bytes[end] == b'_'
                            || bytes[end] == b'.')
                    {
                        end += 1;
                    }
                    let param_name = &sql[i + 1..end];
                    out_sql.push_str(&sql[seg_start..i]);
                    out_sql.push('?');
                    let mut val = resolve_named(param_name);
                    if val == Val::Null && pos_idx < positional_params.len() {
                        val = param_value_to_val(param_name, &positional_params[pos_idx]);
                        pos_idx += 1;
                    }
                    binds.push(val);
                    i = end;
                    seg_start = i;
                    continue;
                }
            }

            if b == b'?' {
                out_sql.push_str(&sql[seg_start..i]);
                out_sql.push('?');
                if let Some(pv) = positional_params.get(pos_idx) {
                    binds.push(Val::from(pv));
                } else {
                    binds.push(Val::Null);
                }
                pos_idx += 1;
                i += 1;
                seg_start = i;
                continue;
            }
        }

        i += 1;
    }

    if seg_start < len {
        out_sql.push_str(&sql[seg_start..len]);
    }

    (out_sql, binds)
}

fn strip_sql_comments(sql: &str) -> String {
    let mut result = String::with_capacity(sql.len());
    let mut chars = sql.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '-' && chars.peek() == Some(&'-') {
            chars.next();
            while let Some(&nc) = chars.peek() {
                chars.next();
                if nc == '\n' {
                    result.push('\n');
                    break;
                }
            }
        } else if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            while let Some(nc) = chars.next() {
                if nc == '*' && chars.peek() == Some(&'/') {
                    chars.next();
                    break;
                }
            }
        } else {
            result.push(c);
        }
    }
    result
}

pub fn is_select_statement(sql: &str) -> bool {
    let uncommented = strip_sql_comments(sql);
    uncommented
        .split_whitespace()
        .next()
        .map(|w| {
            w.eq_ignore_ascii_case("SELECT")
                || w.eq_ignore_ascii_case("WITH")
                || w.eq_ignore_ascii_case("PRAGMA")
                || w.eq_ignore_ascii_case("SHOW")
                || w.eq_ignore_ascii_case("EXPLAIN")
        })
        .unwrap_or(false)
        || uncommented.to_uppercase().contains(" RETURNING ")
}

pub fn resolve_pagination_params(
    sql: &str,
    named_params: &mut Map<String, Value>,
) -> Option<(i64, i64)> {
    if let Some(order_val) = named_params.get("order").cloned() {
        if !named_params.contains_key("sort_dir") {
            named_params.insert("sort_dir".to_string(), order_val);
        }
    } else if let Some(dir_val) = named_params.get("sort_dir").cloned() {
        named_params.insert("order".to_string(), dir_val);
    }

    let parse_i64 = |v: &Value| -> Option<i64> {
        match v {
            Value::Number(n) => n.as_i64(),
            Value::String(s) => s.trim().parse::<i64>().ok(),
            _ => None,
        }
    };

    let has_explicit_page = named_params.contains_key("page")
        || named_params.contains_key("perPage")
        || named_params.contains_key("per_page");
    let sql_lower = sql.to_lowercase();
    let has_sql_pagination = sql_lower.contains(":limit") && sql_lower.contains(":offset");

    if !has_explicit_page && !has_sql_pagination {
        if sql_lower.contains(":limit") {
            let safe_limit = named_params
                .get("limit")
                .and_then(parse_i64)
                .unwrap_or(MAX_UNPAGINATED_CUSTOM_ROWS as i64)
                .clamp(1, MAX_UNPAGINATED_CUSTOM_ROWS as i64);
            named_params.insert("limit".to_string(), json!(safe_limit));
        }
        return None;
    }

    let per_page = named_params
        .get("perPage")
        .or_else(|| named_params.get("per_page"))
        .or_else(|| named_params.get("limit"))
        .and_then(parse_i64)
        .unwrap_or(30)
        .clamp(1, 500);

    let page = if let Some(p) = named_params.get("page").and_then(parse_i64) {
        p.max(1)
    } else if let Some(off) = named_params.get("offset").and_then(parse_i64) {
        (off.max(0) / per_page) + 1
    } else {
        1
    };

    if !named_params.contains_key("limit") {
        named_params.insert("limit".to_string(), json!(per_page));
    }
    if !named_params.contains_key("offset") {
        named_params.insert("offset".to_string(), json!((page - 1) * per_page));
    }

    Some((page, per_page))
}

pub fn strip_trailing_limit_offset(sql: &str) -> String {
    let trimmed = sql.trim().trim_end_matches(';').trim();
    let bytes = trimmed.as_bytes();
    let mut depth: i32 = 0;
    let mut in_single = false;
    let mut in_double = false;
    let mut last_limit_idx: Option<usize> = None;

    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\'' && !in_double {
            in_single = !in_single;
        } else if b == b'"' && !in_single {
            in_double = !in_double;
        } else if !in_single && !in_double {
            if b == b'(' {
                depth += 1;
            } else if b == b')' && depth > 0 {
                depth -= 1;
            } else if depth == 0
                && i + 5 <= bytes.len()
                && bytes[i..i + 5].eq_ignore_ascii_case(b"limit")
                && (i == 0 || bytes[i - 1].is_ascii_whitespace() || bytes[i - 1] == b')')
                && (i + 5 == bytes.len() || bytes[i + 5].is_ascii_whitespace())
            {
                last_limit_idx = Some(i);
            }
        }
        i += 1;
    }

    match last_limit_idx {
        Some(idx) => trimmed[..idx].trim().to_string(),
        None => trimmed.to_string(),
    }
}

pub fn apply_unpaginated_row_cap(compiled_sql: &str, max_rows: usize) -> String {
    let trimmed = compiled_sql.trim().trim_end_matches(';').trim();
    if !is_select_statement(trimmed) {
        return compiled_sql.to_string();
    }
    let stripped = strip_trailing_limit_offset(trimmed);
    if stripped.len() == trimmed.len() {
        format!("{} LIMIT {}", trimmed, max_rows)
    } else {
        compiled_sql.to_string()
    }
}

pub async fn count_paginated_select(
    state: &AppState,
    raw_sql: &str,
    named_params: &Map<String, Value>,
    positional_params: &[Value],
    auth: Option<&Claims>,
) -> Option<i64> {
    let base_sql = strip_trailing_limit_offset(raw_sql);
    if !is_select_statement(&base_sql) {
        return None;
    }
    let count_sql_raw = format!("SELECT COUNT(*) AS _padi_cnt FROM ({}) AS _padi_sub", base_sql);
    let (compiled_count, count_binds) =
        compile_custom_sql(&count_sql_raw, named_params, positional_params, auth);
    let row = state.db.fetch_optional(&compiled_count, &count_binds).await.ok()??;
    let val = row.get("_padi_cnt")?;
    match val {
        Value::Number(n) => n.as_i64(),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}
