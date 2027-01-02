use axum::{
    body::Body,
    extract::{Path, Query, State},
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Map, Value};

use crate::core::app::AppState;
use crate::core::auth::{
    authenticate_headers, build_row_level_security_filter, check_permission, check_session,
    Claims, RecordAction,
};
use crate::core::db::get_collection_by_name_or_id;
use crate::core::realtime::RealtimeMessage;
use crate::core::record::{
    count_records, create_record, delete_record, delete_records_batch,
    get_all_records_with_limit_auth, get_record_raw, get_record_with_auth,
    get_records_raw_by_ids, list_records_with_options, project_record_fields, update_record,
    PaginatedRecords,
};
use crate::core::schema::{Collection, CollectionType, FieldType};

/// Maximum rows accepted by a single import / batch-create / batch-delete request.
const MAX_BATCH_ITEMS: usize = 5000;
/// Maximum rows returned by `export`.
const MAX_EXPORT_ROWS: usize = 100_000;

/// Columns of auth collections that only a superuser may write through the generic REST API.
/// Without this, any user allowed to PATCH their own record could set `role = "admin"`,
/// flip `status`/`verified`, or overwrite their own password hash / session key.
const PRIVILEGED_AUTH_FIELDS: &[&str] = &[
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

/// Uploaded files may only target schema fields of type ile; anything else is discarded so a crafted
/// multipart field name can never write a filename into an arbitrary column.
fn retain_file_fields(
    col: &Collection,
    payload: &mut Map<String, Value>,
    files: &mut Vec<(String, String, Vec<u8>)>,
) {
    files.retain(|(field, _, _)| {
        let ok = col
            .schema
            .iter()
            .any(|s| s.name == *field && s.field_type == FieldType::File);
        if !ok {
            payload.remove(field);
        }
        ok
    });
}

/// Strip mass-assignment vectors from a client supplied payload.
fn strip_privileged_fields(col: &Collection, auth: Option<&Claims>, payload: &mut Map<String, Value>) {
    if auth.map(|c| c.is_admin()).unwrap_or(false) {
        return;
    }
    if col.collection_type == CollectionType::Auth {
        payload.retain(|k, _| !PRIVILEGED_AUTH_FIELDS.iter().any(|p| k.eq_ignore_ascii_case(p)));
    }
    if col.blameable || col.collection_type == CollectionType::Auth {
        // Blame columns are set by the server from the authenticated identity.
        payload.retain(|k, _| {
            !k.eq_ignore_ascii_case("created_by") && !k.eq_ignore_ascii_case("updated_by")
        });
    }
}

#[derive(Deserialize, Default)]
pub struct SingleParams {
    pub with: Option<String>,
    pub expand: Option<String>,
    pub auto_load: Option<bool>,
    pub limit: Option<usize>,
    pub fields: Option<String>,
    pub select: Option<String>,
    pub filter: Option<String>,
    pub search: Option<String>,
    pub q: Option<String>,
    pub sort: Option<String>,
}

#[derive(Deserialize, Default)]
pub struct ListParams {
    pub page: Option<i64>,
    #[serde(rename = "perPage")]
    pub per_page: Option<i64>,
    #[serde(rename = "per_page")]
    pub per_page_snake: Option<i64>,
    pub sort: Option<String>,
    #[serde(rename = "sortBy")]
    pub sort_by: Option<String>,
    #[serde(rename = "sort_by")]
    pub sort_by_snake: Option<String>,
    #[serde(rename = "orderBy")]
    pub order_by: Option<String>,
    #[serde(rename = "order_by")]
    pub order_by_snake: Option<String>,
    pub order: Option<String>,
    pub filter: Option<String>,
    pub search: Option<String>,
    pub q: Option<String>,
    pub all: Option<bool>,
    pub with: Option<String>,
    pub expand: Option<String>,
    pub auto_load: Option<bool>,
    pub limit: Option<usize>,
    pub fields: Option<String>,
    pub select: Option<String>,
    #[serde(rename = "skipTotal")]
    pub skip_total: Option<bool>,
    #[serde(rename = "skip_total")]
    pub skip_total_snake: Option<bool>,
}

#[derive(Deserialize, Default)]
pub struct AllParams {
    pub sort: Option<String>,
    #[serde(rename = "sortBy")]
    pub sort_by: Option<String>,
    #[serde(rename = "sort_by")]
    pub sort_by_snake: Option<String>,
    #[serde(rename = "orderBy")]
    pub order_by: Option<String>,
    #[serde(rename = "order_by")]
    pub order_by_snake: Option<String>,
    pub order: Option<String>,
    pub filter: Option<String>,
    pub search: Option<String>,
    pub q: Option<String>,
    pub with: Option<String>,
    pub expand: Option<String>,
    pub auto_load: Option<bool>,
    pub limit: Option<usize>,
    #[serde(rename = "perPage")]
    pub per_page_camel: Option<usize>,
    #[serde(rename = "per_page")]
    pub per_page: Option<usize>,
    pub offset: Option<usize>,
    pub skip: Option<usize>,
    pub fields: Option<String>,
    pub select: Option<String>,
    #[serde(rename = "skipTotal")]
    pub skip_total: Option<bool>,
    #[serde(rename = "skip_total")]
    pub skip_total_snake: Option<bool>,
}

pub fn parse_fields_param(fields: Option<&str>, select: Option<&str>) -> Option<Vec<String>> {
    let raw = fields.or(select)?;
    if raw.trim().is_empty() {
        return None;
    }
    let list: Vec<String> = raw
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if list.is_empty() {
        None
    } else {
        Some(list)
    }
}

pub fn parse_with_param(
    with: Option<&str>,
    expand: Option<&str>,
    auto_load: Option<bool>,
) -> Option<Vec<String>> {
    if let Some(false) = auto_load {
        return Some(vec!["none".to_string()]);
    }
    if let Some(raw) = with.or(expand) {
        if !raw.trim().is_empty() {
            let mut list = Vec::new();
            let mut current = String::new();
            let mut depth = 0;
            for ch in raw.chars() {
                if ch == '(' || ch == '[' {
                    depth += 1;
                    current.push(ch);
                } else if ch == ')' || ch == ']' {
                    if depth > 0 { depth -= 1; }
                    current.push(ch);
                } else if ch == ',' && depth == 0 {
                    let t = current.trim().to_string();
                    if !t.is_empty() {
                        list.push(t);
                    }
                    current.clear();
                } else {
                    current.push(ch);
                }
            }
            let t = current.trim().to_string();
            if !t.is_empty() {
                list.push(t);
            }
            if !list.is_empty() {
                let mut seen = std::collections::HashSet::new();
                let mut deduped = Vec::new();
                for item in list {
                    let base = item
                        .split('(')
                        .next()
                        .unwrap_or(&item)
                        .trim()
                        .to_ascii_lowercase();
                    if seen.insert(base) {
                        deduped.push(item);
                        if deduped.len() >= 16 {
                            break;
                        }
                    }
                }
                return Some(deduped);
            }
        }
    }
    if let Some(true) = auto_load {
        return Some(vec!["*".to_string()]);
    }
    None
}

/// Resolve active resource projection fields taking both admin Resource configuration
/// and optional client ?fields= query params into account.
pub fn resolve_resource_fields(
    admin_resource_fields: Option<&[String]>,
    client_fields: Option<&[String]>,
) -> Option<Vec<String>> {
    let clean_admin: Option<Vec<String>> = admin_resource_fields.and_then(|list| {
        let filtered: Vec<String> = list
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if filtered.is_empty() || filtered.iter().any(|f| f == "*") {
            None
        } else {
            Some(filtered)
        }
    });

    match (clean_admin, client_fields) {
        (Some(admin_f), Some(client_f)) => {
            let intersected: Vec<String> = client_f
                .iter()
                .filter(|cf| {
                    cf.eq_ignore_ascii_case("id")
                        || admin_f.iter().any(|af| af.eq_ignore_ascii_case(cf))
                })
                .map(|s| s.to_string())
                .collect();
            if intersected.is_empty() {
                Some(admin_f)
            } else {
                Some(intersected)
            }
        }
        (Some(admin_f), None) => Some(admin_f),
        (None, Some(client_f)) => Some(client_f.to_vec()),
        (None, None) => None,
    }
}

/// Ensure active embedded relation object keys (e.g. `berth`, `boardinggate`) are preserved
/// when admin `resourceFields` projection is applied (without explicit client `?fields=`).
pub async fn append_active_relation_names(
    pool: &crate::core::db::DbPool,
    col: &Collection,
    with_refs: Option<&[&str]>,
    fields: &mut Vec<String>,
) {
    let skip = with_refs
        .map(|list| list.iter().any(|w| w.eq_ignore_ascii_case("none") || w.eq_ignore_ascii_case("false")))
        .unwrap_or_else(|| !crate::core::env::Env::auto_load_relations() && !col.auto_load_relations);
    if skip {
        return;
    }
    let Ok(all_relations) = crate::core::db::get_table_relations(pool, &col.name).await else {
        return;
    };
    for rel in all_relations {
        let is_active = if let Some(with_list) = with_refs {
            with_list.iter().any(|w| {
                if *w == "*" || w.eq_ignore_ascii_case("all") {
                    return true;
                }
                let name = w.split(':').next().unwrap_or(w).trim();
                name.eq_ignore_ascii_case(&rel.relation_name) || name.eq_ignore_ascii_case(&rel.column)
            })
        } else {
            true
        };
        if is_active && !fields.iter().any(|f| f.eq_ignore_ascii_case(&rel.relation_name)) {
            fields.push(rel.relation_name);
        }
    }
}

/// Resolve relations to load based on client ?with= query parameter (highest priority)
/// and admin Resource configuration per-endpoint (Level 2), which falls back to
/// table default auto_load_relations (Level 1) if None.
pub fn resolve_resource_relations(
    admin_resource_relations: Option<&[String]>,
    client_with: Option<Vec<String>>,
) -> Option<Vec<String>> {
    let clean_admin = admin_resource_relations.map(|rels| {
        rels.iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect::<Vec<String>>()
    });

    match (clean_admin, client_with) {
        (Some(admin_r), Some(client_r)) => {
            if admin_r.iter().any(|r| r == "*") {
                return Some(client_r);
            }
            if admin_r.is_empty() || admin_r.iter().any(|r| r.eq_ignore_ascii_case("none")) {
                return Some(vec!["none".to_string()]);
            }
            let intersected: Vec<String> = client_r
                .into_iter()
                .filter(|cr| {
                    let base = cr.split('(').next().unwrap_or(cr).trim();
                    admin_r.iter().any(|ar| {
                        let abase = ar.split('(').next().unwrap_or(ar).trim();
                        abase.eq_ignore_ascii_case(base)
                    })
                })
                .collect();
            if intersected.is_empty() {
                Some(vec!["none".to_string()])
            } else {
                Some(intersected)
            }
        }
        (Some(admin_r), None) => {
            if !admin_r.is_empty() {
                Some(admin_r)
            } else {
                Some(vec!["none".to_string()])
            }
        }
        (None, Some(client_r)) => Some(client_r),
        (None, None) => None,
    }
}

pub fn validate_role_against_list(
    valid_roles: &[String],
    auth: Option<&crate::core::auth::Claims>,
    payload: &Map<String, Value>,
) -> Result<(), (StatusCode, Json<Value>)> {
    if auth.map(|c| c.is_admin()).unwrap_or(false) {
        return Ok(());
    }
    if let Some(role_val) = payload.get("role") {
        if let Some(role_str) = role_val.as_str() {
            let trimmed = role_str.trim();
            if !trimmed.is_empty() && !valid_roles.iter().any(|r| r.eq_ignore_ascii_case(trimmed)) {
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
    Ok(())
}

pub async fn validate_role_if_present(
    db: &crate::core::db::DbPool,
    auth: Option<&crate::core::auth::Claims>,
    payload: &Map<String, Value>,
) -> Result<(), (StatusCode, Json<Value>)> {
    if auth.map(|c| c.is_admin()).unwrap_or(false) {
        return Ok(());
    }
    if let Some(role_val) = payload.get("role") {
        if let Some(role_str) = role_val.as_str() {
            if !role_str.trim().is_empty() {
                let valid_roles = crate::core::db::get_available_roles(db).await;
                return validate_role_against_list(&valid_roles, auth, payload);
            }
        }
    }
    Ok(())
}

pub fn resolve_all_sort_and_filter(params: &AllParams) -> (Option<String>, Option<String>) {
    let sort_clause = if let Some(ref s) = params.sort {
        Some(s.clone())
    } else {
        let sort_col = params
            .sort_by
            .as_deref()
            .or(params.sort_by_snake.as_deref())
            .or(params.order_by.as_deref())
            .or(params.order_by_snake.as_deref());
        if let Some(col_name) = sort_col {
            let is_desc = params
                .order
                .as_deref()
                .map(|o| o.eq_ignore_ascii_case("desc"))
                .unwrap_or(false);
            if is_desc {
                Some(format!("-{}", col_name))
            } else {
                Some(format!("+{}", col_name))
            }
        } else {
            None
        }
    };

    let filter_clause = if let Some(ref f) = params.filter {
        Some(f.clone())
    } else if let Some(ref s) = params.search {
        if !s.trim().is_empty() {
            Some(s.clone())
        } else {
            None
        }
    } else if let Some(ref q) = params.q {
        if !q.trim().is_empty() {
            Some(q.clone())
        } else {
            None
        }
    } else {
        None
    };

    (sort_clause, filter_clause)
}

pub fn resolve_list_sort_and_filter(params: &ListParams) -> (Option<String>, Option<String>) {
    let sort_clause = if let Some(ref s) = params.sort {
        Some(s.clone())
    } else {
        let sort_col = params
            .sort_by
            .as_deref()
            .or(params.sort_by_snake.as_deref())
            .or(params.order_by.as_deref())
            .or(params.order_by_snake.as_deref());
        if let Some(col_name) = sort_col {
            let is_desc = params
                .order
                .as_deref()
                .map(|o| o.eq_ignore_ascii_case("desc"))
                .unwrap_or(false);
            if is_desc {
                Some(format!("-{}", col_name))
            } else {
                Some(format!("+{}", col_name))
            }
        } else {
            None
        }
    };

    let filter_clause = if let Some(ref f) = params.filter {
        Some(f.clone())
    } else if let Some(ref s) = params.search {
        if !s.trim().is_empty() {
            Some(s.clone())
        } else {
            None
        }
    } else if let Some(ref q) = params.q {
        if !q.trim().is_empty() {
            Some(q.clone())
        } else {
            None
        }
    } else {
        None
    };

    (sort_clause, filter_clause)
}

pub async fn list(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Query(params): Query<ListParams>,
    headers: axum::http::HeaderMap,
) -> Result<Response, (StatusCode, Json<Value>)> {
    let col = get_collection_by_name_or_id(&state.db, &collection_name)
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

    let auth = authenticate_headers(&headers)?;
    if auth.is_some() {
        check_session(&state, &headers).await?;
    }
    check_permission(RecordAction::List, &col, auth.as_ref(), None)?;

    let (sort_clause, client_filter) = resolve_list_sort_and_filter(&params);
    let filter_clause = build_row_level_security_filter(
        col.list_rule.as_deref(),
        auth.as_ref(),
        client_filter.as_deref(),
    );
    let client_with = parse_with_param(params.with.as_deref(), params.expand.as_deref(), params.auto_load);
    let with_vec = resolve_resource_relations(col.effective_resource_relations(Some("list")), client_with);
    let with_refs: Option<Vec<&str>> = with_vec.as_ref().map(|v| v.iter().map(String::as_str).collect());
    let client_fields = parse_fields_param(params.fields.as_deref(), params.select.as_deref());
    let mut fields_vec = resolve_resource_fields(col.effective_resource_fields(Some("list")), client_fields.as_deref());
    if client_fields.is_none() {
        if let Some(ref mut fv) = fields_vec {
            append_active_relation_names(&state.db, &col, with_refs.as_deref(), fv).await;
        }
    }
    let fields_refs: Option<Vec<&str>> = fields_vec.as_ref().map(|v| v.iter().map(String::as_str).collect());

    let search_ttl = crate::core::cache::Cache::record_search_ttl_secs();
    let cache_key = if search_ttl > 0 {
        Some(build_search_cache_key(
            &col.name,
            auth.as_ref(),
            &params,
            sort_clause.as_deref(),
            filter_clause.as_deref(),
            &with_vec,
            &fields_vec,
        ))
    } else {
        None
    };

    if let Some(ref key) = cache_key {
        if let Some(cached) = crate::core::cache::Cache::get(key).await {
            if let Ok(val) = serde_json::from_str::<Value>(&cached) {
                return Ok(Json(val).into_response());
            }
        }
    }

    let effective_per_page = params
        .per_page
        .or(params.per_page_snake)
        .or(params.limit.map(|l| l as i64));

    if params.all.unwrap_or(false) || matches!(effective_per_page, Some(v) if v <= 0) {
        let requested_limit = params.limit;
        let effective_limit = match requested_limit {
            Some(l) if l > 0 => std::cmp::min(l, 5000),
            _ => 5000,
        };

        let mut records = get_all_records_with_limit_auth(
            &state.db,
            &col,
            sort_clause.as_deref(),
            filter_clause.as_deref(),
            with_refs.as_deref(),
            Some(effective_limit),
            None,
            auth.as_ref(),
        )
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": format!("Query error: {}", e) })),
            )
        })?;

        if let Some(ref f_refs) = fields_refs {
            for rec in &mut records {
                project_record_fields(rec, Some(f_refs));
            }
        }

        let total = records.len() as i64;
        let payload = serde_json::to_value(PaginatedRecords {
            page: 1,
            per_page: total,
            total_items: total,
            total_pages: 1,
            items: records,
        })
        .unwrap_or_default();
        if let Some(ref key) = cache_key {
            let _ = crate::core::cache::Cache::set(key, &payload.to_string(), search_ttl).await;
        }
        return Ok(Json(payload).into_response());
    }

    let skip_total = params.skip_total.or(params.skip_total_snake).unwrap_or(false);
    let mut res = list_records_with_options(
        &state.db,
        &col,
        params.page.unwrap_or(1).max(1),
        effective_per_page.unwrap_or(30).clamp(1, 5000),
        sort_clause.as_deref(),
        filter_clause.as_deref(),
        with_refs.as_deref(),
        auth.as_ref(),
        skip_total,
    )
    .await
    .map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": format!("Query error: {}", e) })),
        )
    })?;

    if let Some(ref f_refs) = fields_refs {
        for rec in &mut res.items {
            project_record_fields(rec, Some(f_refs));
        }
    }

    if let Some(ref key) = cache_key {
        let payload = serde_json::to_value(&res).unwrap_or_default();
        let _ = crate::core::cache::Cache::set(key, &payload.to_string(), search_ttl).await;
        return Ok(Json(payload).into_response());
    }

    Ok(Json(res).into_response())
}

fn build_search_cache_key(
    table: &str,
    auth: Option<&Claims>,
    params: &ListParams,
    sort: Option<&str>,
    filter: Option<&str>,
    with_vec: &Option<Vec<String>>,
    fields_vec: &Option<Vec<String>>,
) -> String {
    use sha2::{Digest, Sha256};

    let auth_key = auth
        .map(|a| {
            format!(
                "{}:{}:{}:{}",
                a.sub,
                a.role,
                if a.is_admin() { "1" } else { "0" },
                a.collection_id.as_deref().unwrap_or("_admins")
            )
        })
        .unwrap_or_else(|| "anon".to_string());
    let raw = serde_json::json!({
        "auth": auth_key,
        "all": params.all,
        "page": params.page,
        "per_page": params.per_page,
        "perPage": params.per_page_snake,
        "limit": params.limit,
        "sort": sort,
        "filter": filter,
        "with": with_vec,
        "fields": fields_vec,
        "skipTotal": params.skip_total.or(params.skip_total_snake),
    })
    .to_string();
    let digest = hex::encode(Sha256::digest(raw.as_bytes()));
    format!("search:{}:{}", table, &digest[..24])
}

pub(crate) async fn invalidate_table_search_cache(table: &str) {
    if crate::core::cache::Cache::record_search_ttl_secs() > 0 {
        let _ = crate::core::cache::Cache::del_prefix(&format!("search:{}:", table)).await;
    }
}

pub async fn all(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Query(params): Query<AllParams>,
    headers: axum::http::HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col = get_collection_by_name_or_id(&state.db, &collection_name)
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

    let auth = authenticate_headers(&headers)?;
    if auth.is_some() {
        check_session(&state, &headers).await?;
    }
    check_permission(RecordAction::All, &col, auth.as_ref(), None)?;

    let (sort_clause, client_filter) = resolve_all_sort_and_filter(&params);
    let all_or_list_rule = col.all_rule.as_deref().or(col.list_rule.as_deref());
    let filter_clause = build_row_level_security_filter(
        all_or_list_rule,
        auth.as_ref(),
        client_filter.as_deref(),
    );
    let client_with = parse_with_param(params.with.as_deref(), params.expand.as_deref(), params.auto_load);
    let with_vec = resolve_resource_relations(col.effective_resource_relations(Some("all")), client_with);
    let with_refs: Option<Vec<&str>> = with_vec.as_ref().map(|v| v.iter().map(String::as_str).collect());
    let client_fields = parse_fields_param(params.fields.as_deref(), params.select.as_deref());
    let mut fields_vec = resolve_resource_fields(col.effective_resource_fields(Some("all")), client_fields.as_deref());
    if client_fields.is_none() {
        if let Some(ref mut fv) = fields_vec {
            append_active_relation_names(&state.db, &col, with_refs.as_deref(), fv).await;
        }
    }
    let fields_refs: Option<Vec<&str>> = fields_vec.as_ref().map(|v| v.iter().map(String::as_str).collect());

    // Capped at maximum 5000 records to prevent excessive data fetching, while allowing user to specify a custom limit <= 5000
    let requested_limit = params.limit.or(params.per_page).or(params.per_page_camel);
    let effective_limit = match requested_limit {
        Some(l) if l > 0 => std::cmp::min(l, 5000),
        _ => 5000,
    };
    let offset = params.offset.or(params.skip);

    let search_ttl = crate::core::cache::Cache::record_search_ttl_secs();
    let cache_key = if search_ttl > 0 {
        use sha2::{Digest, Sha256};
        let auth_key = auth
            .as_ref()
            .map(|a| {
                format!(
                    "{}:{}:{}:{}",
                    a.sub,
                    a.role,
                    if a.is_admin() { "1" } else { "0" },
                    a.collection_id.as_deref().unwrap_or("_admins")
                )
            })
            .unwrap_or_else(|| "anon".to_string());
        let raw = serde_json::json!({
            "endpoint": "all",
            "auth": auth_key,
            "limit": effective_limit,
            "offset": offset,
            "sort": sort_clause,
            "filter": filter_clause,
            "with": with_vec,
            "fields": fields_vec,
        })
        .to_string();
        let digest = hex::encode(Sha256::digest(raw.as_bytes()));
        Some(format!("search:{}:all:{}", col.name, &digest[..24]))
    } else {
        None
    };

    if let Some(ref key) = cache_key {
        if let Some(cached_str) = crate::core::cache::Cache::get(key).await {
            if let Ok(cached_json) = serde_json::from_str::<Value>(&cached_str) {
                return Ok(Json(cached_json).into_response());
            }
        }
    }

    let mut records = get_all_records_with_limit_auth(
        &state.db,
        &col,
        sort_clause.as_deref(),
        filter_clause.as_deref(),
        with_refs.as_deref(),
        Some(effective_limit),
        offset,
        auth.as_ref(),
    )
    .await
    .map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": format!("Query error: {}", e) })),
        )
    })?;

    if let Some(ref f_refs) = fields_refs {
        for rec in &mut records {
            project_record_fields(rec, Some(f_refs));
        }
    }

    let payload = serde_json::to_value(&records).unwrap_or_default();
    if let Some(ref key) = cache_key {
        let _ = crate::core::cache::Cache::set(key, &payload.to_string(), search_ttl).await;
    }

    Ok(Json(payload).into_response())
}

pub async fn count(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Query(params): Query<AllParams>,
    headers: axum::http::HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col = get_collection_by_name_or_id(&state.db, &collection_name)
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

    let auth = authenticate_headers(&headers)?;
    if auth.is_some() {
        check_session(&state, &headers).await?;
    }
    check_permission(RecordAction::List, &col, auth.as_ref(), None)?;

    let (_, client_filter) = resolve_all_sort_and_filter(&params);
    let all_or_list_rule = col.all_rule.as_deref().or(col.list_rule.as_deref());
    let filter_clause = build_row_level_security_filter(
        all_or_list_rule,
        auth.as_ref(),
        client_filter.as_deref(),
    );
    let total = count_records(&state.db, &col, filter_clause.as_deref())
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": format!("Query error: {}", e) })),
            )
        })?;

    Ok(Json(json!({
        "collection": col.name,
        "count": total,
        "total": total
    })))
}

pub async fn first(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    Query(params): Query<AllParams>,
    headers: axum::http::HeaderMap,
) -> Result<Response, (StatusCode, Json<Value>)> {
    let col = get_collection_by_name_or_id(&state.db, &collection_name)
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

    let auth = authenticate_headers(&headers)?;
    if auth.is_some() {
        check_session(&state, &headers).await?;
    }
    check_permission(RecordAction::View, &col, auth.as_ref(), None)?;

    let (sort_clause, client_filter) = resolve_all_sort_and_filter(&params);
    let filter_clause = build_row_level_security_filter(
        col.view_rule.as_deref(),
        auth.as_ref(),
        client_filter.as_deref(),
    );
    let client_with = parse_with_param(params.with.as_deref(), params.expand.as_deref(), params.auto_load);
    let with_vec = resolve_resource_relations(col.effective_resource_relations(Some("view")), client_with);
    let with_refs: Option<Vec<&str>> = with_vec.as_ref().map(|v| v.iter().map(String::as_str).collect());
    let client_fields = parse_fields_param(params.fields.as_deref(), params.select.as_deref());
    let mut fields_vec = resolve_resource_fields(col.effective_resource_fields(Some("view")), client_fields.as_deref());
    if client_fields.is_none() {
        if let Some(ref mut fv) = fields_vec {
            append_active_relation_names(&state.db, &col, with_refs.as_deref(), fv).await;
        }
    }
    let fields_refs: Option<Vec<&str>> = fields_vec.as_ref().map(|v| v.iter().map(String::as_str).collect());

    let mut records = get_all_records_with_limit_auth(
        &state.db,
        &col,
        sort_clause.as_deref(),
        filter_clause.as_deref(),
        with_refs.as_deref(),
        Some(1),
        None,
        auth.as_ref(),
    )
    .await
    .map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": format!("Query error: {}", e) })),
        )
    })?;

    if let Some(mut record) = records.pop() {
        check_permission(RecordAction::View, &col, auth.as_ref(), Some(&record.data))?;
        if let Some(ref f_refs) = fields_refs {
            project_record_fields(&mut record, Some(f_refs));
        }
        Ok(Json(record).into_response())
    } else {
        Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "code": 404, "message": "Record not found." })),
        ))
    }
}

pub async fn get_one(
    State(state): State<AppState>,
    Path((collection_name, id)): Path<(String, String)>,
    Query(params): Query<SingleParams>,
    headers: axum::http::HeaderMap,
) -> Result<Response, (StatusCode, Json<Value>)> {
    if id.eq_ignore_ascii_case("all") {
        return all(
            State(state),
            Path(collection_name),
            Query(AllParams {
                with: params.with,
                expand: params.expand,
                auto_load: params.auto_load,
                limit: params.limit,
                fields: params.fields,
                select: params.select,
                filter: params.filter,
                search: params.search,
                q: params.q,
                sort: params.sort,
                ..Default::default()
            }),
            headers,
        )
        .await
        .map(|r| r.into_response());
    }
    if id.eq_ignore_ascii_case("count") {
        return count(
            State(state),
            Path(collection_name),
            Query(AllParams {
                filter: params.filter,
                search: params.search,
                q: params.q,
                ..Default::default()
            }),
            headers,
        )
        .await
        .map(|r| r.into_response());
    }
    if id.eq_ignore_ascii_case("first") {
        return first(
            State(state),
            Path(collection_name),
            Query(AllParams {
                with: params.with,
                expand: params.expand,
                auto_load: params.auto_load,
                fields: params.fields,
                select: params.select,
                filter: params.filter,
                search: params.search,
                q: params.q,
                sort: params.sort,
                ..Default::default()
            }),
            headers,
        )
        .await;
    }

    let col = get_collection_by_name_or_id(&state.db, &collection_name)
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

    let auth = authenticate_headers(&headers)?;
    if auth.is_some() {
        check_session(&state, &headers).await?;
    }
    check_permission(RecordAction::View, &col, auth.as_ref(), None)?;

    let client_with = parse_with_param(params.with.as_deref(), params.expand.as_deref(), params.auto_load);
    let with_vec = resolve_resource_relations(col.effective_resource_relations(Some("view")), client_with);
    let with_refs: Option<Vec<&str>> = with_vec.as_ref().map(|v| v.iter().map(String::as_str).collect());
    let client_fields = parse_fields_param(params.fields.as_deref(), params.select.as_deref());
    let mut fields_vec = resolve_resource_fields(col.effective_resource_fields(Some("view")), client_fields.as_deref());
    if client_fields.is_none() {
        if let Some(ref mut fv) = fields_vec {
            append_active_relation_names(&state.db, &col, with_refs.as_deref(), fv).await;
        }
    }
    let fields_refs: Option<Vec<&str>> = fields_vec.as_ref().map(|v| v.iter().map(String::as_str).collect());

    let mut record = get_record_with_auth(&state.db, &col, &id, with_refs.as_deref(), auth.as_ref())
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
                Json(json!({ "code": 404, "message": "Record not found." })),
            )
        })?;

    check_permission(RecordAction::View, &col, auth.as_ref(), Some(&record.data))?;

    if let Some(ref f_refs) = fields_refs {
        project_record_fields(&mut record, Some(f_refs));
    }

    Ok(Json(record).into_response())
}

async fn parse_request_payload(
    req: axum::extract::Request,
    state: &AppState,
    col: &Collection,
) -> Result<(Map<String, Value>, Vec<(String, String, Vec<u8>)>), (StatusCode, Json<Value>)> {
    let is_multipart = req
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.starts_with("multipart/form-data"))
        .unwrap_or(false);

    if is_multipart {
        use axum::extract::FromRequest;
        let mut multipart = axum::extract::Multipart::from_request(req, state)
            .await
            .map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "code": 400, "message": format!("Invalid multipart form: {}", e) })),
                )
            })?;

        let mut payload = Map::new();
        let mut files = Vec::new();
        let max_bytes = crate::api::files::max_file_bytes();

        while let Some(field) = multipart.next_field().await.map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": format!("Invalid multipart field: {}", e) })),
            )
        })? {
            let field_name = field.name().unwrap_or("").to_string();
            if field_name.is_empty() {
                continue;
            }

            let file_name = field.file_name().map(String::from);
            if let Some(orig_name) = file_name {
                if !orig_name.trim().is_empty() {
                    let safe_name = crate::api::files::sanitize_filename(&orig_name);
                    let bytes = field.bytes().await.map_err(|e| {
                        (
                            StatusCode::BAD_REQUEST,
                            Json(json!({ "code": 400, "message": format!("Failed to read uploaded file: {}", e) })),
                        )
                    })?;
                    if bytes.len() > max_bytes {
                        return Err((
                            StatusCode::PAYLOAD_TOO_LARGE,
                            Json(json!({
                                "code": 413,
                                "message": format!("File exceeds maximum size of {} MB.", max_bytes / 1024 / 1024)
                            })),
                        ));
                    }
                    files.push((field_name.clone(), safe_name.clone(), bytes.to_vec()));
                    payload.insert(field_name, Value::String(safe_name));
                }
            } else {
                let text = field.text().await.map_err(|e| {
                    (
                        StatusCode::BAD_REQUEST,
                        Json(json!({ "code": 400, "message": format!("Failed to read form field: {}", e) })),
                    )
                })?;
                let schema_type = col
                    .schema
                    .iter()
                    .find(|f| f.name == field_name)
                    .map(|f| &f.field_type);
                let val = match schema_type {
                    Some(FieldType::Text | FieldType::Email | FieldType::Url | FieldType::Date | FieldType::Select) => {
                        if text.eq_ignore_ascii_case("null") {
                            Value::Null
                        } else {
                            Value::String(text)
                        }
                    }
                    Some(FieldType::Bool) => {
                        if text.eq_ignore_ascii_case("true") || text == "1" {
                            Value::Bool(true)
                        } else if text.eq_ignore_ascii_case("false") || text == "0" {
                            Value::Bool(false)
                        } else if text.eq_ignore_ascii_case("null") {
                            Value::Null
                        } else {
                            Value::String(text)
                        }
                    }
                    Some(FieldType::Number) => {
                        if text.eq_ignore_ascii_case("null") {
                            Value::Null
                        } else if let Ok(n) = text.parse::<i64>() {
                            Value::from(n)
                        } else if let Ok(f) = text.parse::<f64>() {
                            if f.is_finite() {
                                Value::from(f)
                            } else {
                                Value::String(text)
                            }
                        } else {
                            Value::String(text)
                        }
                    }
                    _ => {
                        if text.eq_ignore_ascii_case("true") {
                            Value::Bool(true)
                        } else if text.eq_ignore_ascii_case("false") {
                            Value::Bool(false)
                        } else if text.eq_ignore_ascii_case("null") {
                            Value::Null
                        } else if let Ok(n) = text.parse::<i64>() {
                            Value::from(n)
                        } else if let Ok(f) = text.parse::<f64>() {
                            if f.is_finite() {
                                Value::from(f)
                            } else {
                                Value::String(text)
                            }
                        } else if text.starts_with('{') || text.starts_with('[') {
                            serde_json::from_str(&text).unwrap_or(Value::String(text))
                        } else {
                            Value::String(text)
                        }
                    }
                };
                payload.insert(field_name, val);
            }
        }

        Ok((payload, files))
    } else {
        let bytes = axum::body::to_bytes(req.into_body(), crate::api::files::max_file_bytes() + 1024 * 1024)
            .await
            .map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "code": 400, "message": format!("Failed to read request body: {}", e) })),
                )
            })?;

        let payload: Map<String, Value> = if bytes.is_empty() {
            Map::new()
        } else {
            serde_json::from_slice(&bytes).map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "code": 400, "message": format!("Invalid JSON payload: {}", e) })),
                )
            })?
        };

        Ok((payload, Vec::new()))
    }
}

pub async fn create(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    req: axum::extract::Request,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col = get_collection_by_name_or_id(&state.db, &collection_name)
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

    let auth = authenticate_headers(req.headers())?;
    if auth.is_some() {
        check_session(&state, req.headers()).await?;
    }
    check_permission(RecordAction::Create, &col, auth.as_ref(), None)?;

    let (mut payload, mut pending_files) = parse_request_payload(req, &state, &col).await?;
    retain_file_fields(&col, &mut payload, &mut pending_files);
    strip_privileged_fields(&col, auth.as_ref(), &mut payload);
    validate_role_if_present(&state.db, auth.as_ref(), &payload).await?;

    // Skip auto-populating blame columns for Studio superusers (`_admins`) so admin IDs
    // never collide with or violate FK constraints referencing app `users`.
    let auth_user_id = auth.as_ref().filter(|c| !c.is_admin()).map(|c| c.sub.clone());
    if col.blameable || col.collection_type == crate::core::schema::CollectionType::Auth {
        if let Some(ref uid) = auth_user_id {
            if !payload.contains_key("created_by") {
                payload.insert("created_by".to_string(), Value::String(uid.clone()));
            }
            if !payload.contains_key("updated_by") {
                payload.insert("updated_by".to_string(), Value::String(uid.clone()));
            }
        }
    }

    let mut record = create_record(&state.db, &col, payload)
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": format!("Failed to create record: {}", e) })),
            )
        })?;

    // Save pending uploaded files to storage
    if !pending_files.is_empty() {
        crate::api::files::enforce_storage_quota(&state).await?;
        let rec_id = record.id.clone();
        if !crate::api::files::is_safe_segment(&rec_id) {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": "Invalid record id for file upload." })),
            ));
        }
        let rec_dir = state.storage_dir.join(&col.name).join(&rec_id);
        tokio::fs::create_dir_all(&rec_dir).await.map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": format!("Failed to create storage directory: {}", e) })),
            )
        })?;
        let mut file_updates = Map::new();

        for (field_name, safe_name, data) in pending_files {
            let dest = rec_dir.join(&safe_name);
            tokio::fs::write(&dest, &data).await.map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "code": 500, "message": format!("Failed to save uploaded file: {}", e) })),
                )
            })?;
            file_updates.insert(field_name, Value::String(safe_name));
        }

        if !file_updates.is_empty() {
            if let Ok(updated) = update_record(&state.db, &col, &rec_id, file_updates).await {
                record = updated;
            }
        }
    }

    // Realtime broadcast event (only if enabled on this collection)
    if col.realtime {
        state.realtime.broadcast(RealtimeMessage::new(
            "create",
            &col.name,
            serde_json::to_value(&record).unwrap_or_default(),
        ));
    }
    invalidate_table_search_cache(&col.name).await;

    Ok((StatusCode::CREATED, Json(record)))
}

pub async fn update(
    State(state): State<AppState>,
    Path((collection_name, id)): Path<(String, String)>,
    req: axum::extract::Request,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col = get_collection_by_name_or_id(&state.db, &collection_name)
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

    let auth = authenticate_headers(req.headers())?;
    if auth.is_some() {
        check_session(&state, req.headers()).await?;
    }

    let existing = get_record_raw(&state.db, &col, &id)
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
                Json(json!({ "code": 404, "message": "Record not found." })),
            )
        })?;

    let existing_map = serde_json::to_value(&existing)
        .ok()
        .and_then(|v| v.as_object().cloned());

    check_permission(
        RecordAction::Update,
        &col,
        auth.as_ref(),
        existing_map.as_ref(),
    )?;

    let (mut payload, mut pending_files) = parse_request_payload(req, &state, &col).await?;
    retain_file_fields(&col, &mut payload, &mut pending_files);
    strip_privileged_fields(&col, auth.as_ref(), &mut payload);
    validate_role_if_present(&state.db, auth.as_ref(), &payload).await?;

    let safe_id = crate::api::files::is_safe_segment(&id);
    // Track replaced/cleared files so we only delete them AFTER `update_record` succeeds.
    let mut stale_files: Vec<String> = Vec::new();

    // Save any uploaded files directly to storage for this record
    if !pending_files.is_empty() && safe_id {
        crate::api::files::enforce_storage_quota(&state).await?;
        let rec_dir = state.storage_dir.join(&col.name).join(&id);
        tokio::fs::create_dir_all(&rec_dir).await.map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": format!("Failed to create storage directory: {}", e) })),
            )
        })?;

        for (field_name, safe_name, data) in pending_files {
            if let Some(old_val) = existing.data.get(&field_name).and_then(|v| v.as_str()) {
                if crate::api::files::is_safe_segment(old_val) && old_val != safe_name {
                    stale_files.push(old_val.to_string());
                }
            }

            let dest = rec_dir.join(&safe_name);
            tokio::fs::write(&dest, &data).await.map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "code": 500, "message": format!("Failed to save uploaded file: {}", e) })),
                )
            })?;
            payload.insert(field_name, Value::String(safe_name));
        }
    }

    // Check if any file field was explicitly set to null/empty string to remove the file
    if safe_id {
        for field in &col.schema {
            if field.field_type == crate::core::schema::FieldType::File {
                if let Some(new_val) = payload.get(&field.name) {
                    if new_val.is_null() || new_val.as_str() == Some("") {
                        if let Some(old_val) = existing.data.get(&field.name).and_then(|v| v.as_str()) {
                            if crate::api::files::is_safe_segment(old_val) {
                                stale_files.push(old_val.to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    let auth_user_id = auth.as_ref().filter(|c| !c.is_admin()).map(|c| c.sub.clone());
    if col.blameable || col.collection_type == crate::core::schema::CollectionType::Auth {
        if let Some(ref uid) = auth_user_id {
            payload.insert("updated_by".to_string(), Value::String(uid.clone()));
        }
    }

    let record = update_record(&state.db, &col, &id, payload)
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(json!({ "code": 400, "message": format!("Failed to update record: {}", e) })),
            )
        })?;

    if !stale_files.is_empty() && safe_id {
        let rec_dir = state.storage_dir.join(&col.name).join(&id);
        for old_val in stale_files {
            let old_dest = rec_dir.join(old_val);
            if tokio::fs::try_exists(&old_dest).await.unwrap_or(false) {
                let _ = tokio::fs::remove_file(&old_dest).await;
            }
        }
    }

    // Realtime broadcast event (only if enabled on this collection)
    if col.realtime {
        state.realtime.broadcast(RealtimeMessage::new(
            "update",
            &col.name,
            serde_json::to_value(&record).unwrap_or_default(),
        ));
    }
    invalidate_table_search_cache(&col.name).await;

    Ok(Json(record))
}

pub async fn delete(
    State(state): State<AppState>,
    Path((collection_name, id)): Path<(String, String)>,
    headers: axum::http::HeaderMap,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col = get_collection_by_name_or_id(&state.db, &collection_name)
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

    let auth = authenticate_headers(&headers)?;
    if auth.is_some() {
        check_session(&state, &headers).await?;
    }

    let existing = get_record_raw(&state.db, &col, &id)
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
                Json(json!({ "code": 404, "message": "Record not found." })),
            )
        })?;

    let existing_map = serde_json::to_value(&existing)
        .ok()
        .and_then(|v| v.as_object().cloned());

    check_permission(
        RecordAction::Delete,
        &col,
        auth.as_ref(),
        existing_map.as_ref(),
    )?;

    let deleted = delete_record(&state.db, &col, &id).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    if deleted {
        // Remove storage directory for this record to clean up all uploaded files
        if crate::api::files::is_safe_segment(&id) {
            let rec_dir = state.storage_dir.join(&col.name).join(&id);
            if tokio::fs::try_exists(&rec_dir).await.unwrap_or(false) {
                let _ = tokio::fs::remove_dir_all(&rec_dir).await;
            }
        }

        // Realtime broadcast event (only if enabled on this collection)
        if col.realtime {
            state.realtime.broadcast(RealtimeMessage::new(
                "delete",
                &col.name,
                serde_json::to_value(&existing).unwrap_or_default(),
            ));
        }
        invalidate_table_search_cache(&col.name).await;

        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "code": 404, "message": "Record not found." })),
        ))
    }
}

pub async fn export_records(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: axum::http::HeaderMap,
) -> Result<Response, (StatusCode, Json<Value>)> {
    let col = get_collection_by_name_or_id(&state.db, &collection_name)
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

    // Exporting dumps the whole table, so it needs at least the collection's list permission.
    let auth = authenticate_headers(&headers)?;
    if auth.is_some() {
        check_session(&state, &headers).await?;
    }
    check_permission(RecordAction::All, &col, auth.as_ref(), None)?;
    let all_or_list_rule = col.all_rule.as_deref().or(col.list_rule.as_deref());
    let filter_clause = build_row_level_security_filter(all_or_list_rule, auth.as_ref(), None);

    let items = get_all_records_with_limit_auth(
        &state.db,
        &col,
        Some("+created"),
        filter_clause.as_deref(),
        Some(&["none"]),
        Some(MAX_EXPORT_ROWS),
        None,
        auth.as_ref(),
    )
    .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    let mut items = items;
    if let Some(mut fields_vec) = resolve_resource_fields(col.effective_resource_fields(Some("all")), None) {
        append_active_relation_names(&state.db, &col, None, &mut fields_vec).await;
        let f_refs: Vec<&str> = fields_vec.iter().map(String::as_str).collect();
        for rec in &mut items {
            project_record_fields(rec, Some(&f_refs));
        }
    }

    let json_bytes = serde_json::to_vec(&items).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": e.to_string() })),
        )
    })?;

    let filename = format!("{}_export.json", col.name);
    let disposition = format!("attachment; filename=\"{}\"", filename);

    let response = Response::builder()
        .header(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))
        .header(
            header::CONTENT_DISPOSITION,
            HeaderValue::from_str(&disposition).unwrap_or(HeaderValue::from_static("attachment")),
        )
        .header(
            header::CACHE_CONTROL,
            HeaderValue::from_static("private, no-store"),
        )
        .header(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        )
        .body(Body::from(json_bytes))
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    Ok(response)
}

pub async fn import_records(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: axum::http::HeaderMap,
    Json(items): Json<Vec<Map<String, Value>>>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col = get_collection_by_name_or_id(&state.db, &collection_name)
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

    let auth = authenticate_headers(&headers)?;
    if auth.is_some() {
        check_session(&state, &headers).await?;
    }
    check_permission(RecordAction::Create, &col, auth.as_ref(), None)?;

    if items.len() > MAX_BATCH_ITEMS {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({ "code": 413, "message": format!("Too many rows (max {} per request).", MAX_BATCH_ITEMS) })),
        ));
    }

    let valid_roles = crate::core::db::get_available_roles(&state.db).await;
    let mut imported_count = 0;
    let mut errors = Vec::new();

    for (index, mut payload) in items.into_iter().enumerate() {
        strip_privileged_fields(&col, auth.as_ref(), &mut payload);
        validate_role_against_list(&valid_roles, auth.as_ref(), &payload)?;
        match create_record(&state.db, &col, payload).await {
            Ok(rec) => {
                imported_count += 1;
                if col.realtime {
                    state.realtime.broadcast(RealtimeMessage::new(
                        "create",
                        &col.name,
                        serde_json::to_value(&rec).unwrap_or_default(),
                    ));
                }
            }
            Err(e) => {
                errors.push(format!("Row #{}: {}", index + 1, e));
            }
        }
    }

    if imported_count > 0 {
        invalidate_table_search_cache(&col.name).await;
    }

    Ok(Json(json!({
        "success": true,
        "imported": imported_count,
        "errors": errors,
        "message": format!("Successfully imported {} records", imported_count)
    })))
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum BatchIdsPayload {
    Object { ids: Vec< Value > },
    Array(Vec<Value>),
}

/// Delete multiple records in a single batch (`POST /api/{collection}/delete-batch` or `POST /api/{collection}/batch-delete`).
pub async fn delete_batch(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: axum::http::HeaderMap,
    Json(payload): Json<BatchIdsPayload>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col = get_collection_by_name_or_id(&state.db, &collection_name)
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

    let auth = authenticate_headers(&headers)?;
    if auth.is_some() {
        check_session(&state, &headers).await?;
    }
    let raw_ids = match payload {
        BatchIdsPayload::Object { ids } => ids,
        BatchIdsPayload::Array(ids) => ids,
    };

    let ids: Vec<String> = raw_ids
        .into_iter()
        .filter_map(|v| match v {
            Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        })
        .collect();

    if ids.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "No record IDs provided for batch deletion." })),
        ));
    }
    if ids.len() > MAX_BATCH_ITEMS {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({ "code": 413, "message": format!("Too many ids (max {} per request).", MAX_BATCH_ITEMS) })),
        ));
    }

    // Fetch existing records in bulk (avoids N+1 queries) and check delete permission on each
    let existing_records = get_records_raw_by_ids(&state.db, &col, &ids)
        .await
        .unwrap_or_default();
    let mut existing_by_id: std::collections::HashMap<String, crate::core::record::Record> =
        existing_records.into_iter().map(|r| (r.id.clone(), r)).collect();

    let mut authorized_ids = Vec::with_capacity(ids.len());
    for id in &ids {
        if let Some(existing) = existing_by_id.remove(id) {
            let existing_map = serde_json::to_value(&existing)
                .ok()
                .and_then(|v| v.as_object().cloned());
            check_permission(
                RecordAction::Delete,
                &col,
                auth.as_ref(),
                existing_map.as_ref(),
            )?;
            authorized_ids.push((id.clone(), existing));
        } else {
            // Also verify general collection-level delete permission if record doesn't exist
            check_permission(RecordAction::Delete, &col, auth.as_ref(), None)?;
        }
    }

    let id_strings: Vec<String> = authorized_ids.iter().map(|(id, _)| id.clone()).collect();
    let deleted_count = delete_records_batch(&state.db, &col, &id_strings)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "code": 500, "message": e.to_string() })),
            )
        })?;

    for (id, existing) in authorized_ids {
        if crate::api::files::is_safe_segment(&id) {
            let rec_dir = state.storage_dir.join(&col.name).join(&id);
            if tokio::fs::try_exists(&rec_dir).await.unwrap_or(false) {
                let _ = tokio::fs::remove_dir_all(&rec_dir).await;
            }
        }
        if col.realtime {
            state.realtime.broadcast(RealtimeMessage::new(
                "delete",
                &col.name,
                serde_json::to_value(&existing).unwrap_or_default(),
            ));
        }
    }

    invalidate_table_search_cache(&col.name).await;

    Ok(Json(json!({
        "deleted": deleted_count,
        "ids": id_strings,
        "message": format!("Successfully deleted {} records", deleted_count)
    })))
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum BatchCreatePayload {
    Object { items: Vec<Map<String, Value>> },
    Array(Vec<Map<String, Value>>),
}

/// Create multiple records in a single batch (`POST /api/{collection}/create-batch` or `POST /api/{collection}/batch-create`).
pub async fn create_batch(
    State(state): State<AppState>,
    Path(collection_name): Path<String>,
    headers: axum::http::HeaderMap,
    Json(payload): Json<BatchCreatePayload>,
) -> Result<impl IntoResponse, (StatusCode, Json<Value>)> {
    let col = get_collection_by_name_or_id(&state.db, &collection_name)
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

    let auth = authenticate_headers(&headers)?;
    if auth.is_some() {
        check_session(&state, &headers).await?;
    }
    check_permission(RecordAction::Create, &col, auth.as_ref(), None)?;

    let items = match payload {
        BatchCreatePayload::Object { items } => items,
        BatchCreatePayload::Array(items) => items,
    };

    if items.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": 400, "message": "No records provided for batch creation." })),
        ));
    }
    if items.len() > MAX_BATCH_ITEMS {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({ "code": 413, "message": format!("Too many rows (max {} per request).", MAX_BATCH_ITEMS) })),
        ));
    }

    let auth_user_id = auth.as_ref().filter(|c| !c.is_admin()).map(|c| c.sub.clone());
    let valid_roles = crate::core::db::get_available_roles(&state.db).await;
    let mut created_records = Vec::with_capacity(items.len());

    let mut tx = state.db.begin().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": format!("Failed to start batch transaction: {}", e) })),
        )
    })?;

    for mut item in items {
        strip_privileged_fields(&col, auth.as_ref(), &mut item);
        validate_role_against_list(&valid_roles, auth.as_ref(), &item)?;
        if col.blameable || col.collection_type == crate::core::schema::CollectionType::Auth {
            if let Some(ref uid) = auth_user_id {
                if !item.contains_key("created_by") {
                    item.insert("created_by".to_string(), Value::String(uid.clone()));
                }
                if !item.contains_key("updated_by") {
                    item.insert("updated_by".to_string(), Value::String(uid.clone()));
                }
            }
        }
        let rec = crate::core::record::create_record_tx(&mut tx, &state.db, &col, item)
            .await
            .map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "code": 400, "message": format!("Failed to create record in batch: {}", e) })),
                )
            })?;
        created_records.push(rec);
    }

    tx.commit().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": 500, "message": format!("Failed to commit batch transaction: {}", e) })),
        )
    })?;

    if col.realtime {
        for rec in &created_records {
            state.realtime.broadcast(RealtimeMessage::new(
                "create",
                &col.name,
                serde_json::to_value(rec).unwrap_or_default(),
            ));
        }
    }

    invalidate_table_search_cache(&col.name).await;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "created": created_records.len(),
            "items": created_records
        })),
    ))
}
