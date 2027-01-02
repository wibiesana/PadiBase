use anyhow::{anyhow, Result};
use rquickjs::{CatchResultExt, CaughtError, Context, Ctx, Exception, Function, Runtime};
use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, RwLock};
use std::time::{Duration, Instant, UNIX_EPOCH};
use tokio::runtime::Handle;
use uuid::Uuid;

use crate::api::records::{resolve_resource_fields, resolve_resource_relations};
use crate::core::db::{get_collection_by_name_or_id, list_collections, DbPool, DbTx, Val};
use crate::core::env::Env;
use crate::core::record::{
    count_records, create_record, create_record_tx, delete_record, delete_record_tx, get_record_tx,
    get_record_with, list_records_with_options, project_record_fields, update_record,
    update_record_tx,
};
use crate::core::realtime::{RealtimeHub, RealtimeMessage};
use crate::core::schema::{Collection, FieldType};
use crate::core::sql_helpers::{is_select_statement, strip_trailing_limit_offset};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionConfig {
    pub methods: Vec<String>,
    pub rule: String,
    pub timeout_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<String>,
    #[serde(default)]
    pub description: String,
}

impl Default for FunctionConfig {
    fn default() -> Self {
        Self {
            methods: vec!["GET".to_string(), "POST".to_string()],
            rule: "public".to_string(),
            timeout_ms: 10_000,
            route: None,
            description: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionMeta {
    pub name: String,
    pub path: String,
    pub endpoint: String,
    pub methods: Vec<String>,
    pub rule: String,
    pub timeout_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<String>,
    #[serde(default)]
    pub description: String,
    pub size_bytes: u64,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionRequest {
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub params: Map<String, Value>,
    pub query: Map<String, Value>,
    pub headers: Map<String, Value>,
    pub body: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionAuth {
    pub id: String,
    pub email: String,
    pub role: String,
    pub is_admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionExecResult {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Value,
    pub logs: Vec<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone)]
pub struct FunctionRawResult {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body_json: String,
    pub logs: Vec<String>,
    pub duration_ms: u64,
}

static FUNCTION_HTTP_CLIENT: std::sync::LazyLock<reqwest::Client> =
    std::sync::LazyLock::new(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .redirect(crate::core::net_guard::redirect_policy())
            .dns_resolver(crate::core::net_guard::resolver())
            .build()
            .unwrap_or_else(|_| reqwest::Client::new())
    });

/// Validate and normalize a function name (e.g. "checkout" or "reports/dashboard").
pub fn sanitize_function_name(raw: &str) -> Result<String> {
    let mut s = raw.trim().replace('\\', "/");
    while s.starts_with('/') {
        s.remove(0);
    }
    while s.ends_with('/') {
        s.pop();
    }
    if let Some(stripped) = s.strip_suffix(".js") {
        s = stripped.to_string();
    }
    if s.is_empty() {
        return Err(anyhow!("Function name cannot be empty."));
    }
    if s.contains("..") {
        return Err(anyhow!("Invalid function name: '..' is not allowed."));
    }

    let mut clean_segments = Vec::new();
    for seg in s.split('/') {
        if seg.is_empty() || seg.starts_with('.') || seg.starts_with('_') {
            return Err(anyhow!(
                "Invalid function path segment '{}': cannot be empty or start with '.' or '_'.",
                seg
            ));
        }
        if !seg
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Err(anyhow!(
                "Invalid character in function name '{}': only alphanumeric, '_', '-', and '/' are allowed.",
                seg
            ));
        }
        clean_segments.push(seg);
    }

    Ok(clean_segments.join("/"))
}

pub fn resolve_function_file(functions_dir: &Path, name: &str) -> Result<(String, PathBuf)> {
    let clean = sanitize_function_name(name)?;
    let mut path = functions_dir.to_path_buf();
    for seg in clean.split('/') {
        path.push(seg);
    }
    path.set_extension("js");
    Ok((clean, path))
}

fn split_top_level_config_entries(block: &str) -> Vec<String> {
    let mut entries = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut bracket_depth: i32 = 0;
    let mut chars = block.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\\' && (in_single || in_double) {
            cur.push(c);
            if let Some(next_c) = chars.next() {
                cur.push(next_c);
            }
            continue;
        }
        if c == '\'' && !in_double {
            in_single = !in_single;
            cur.push(c);
            continue;
        }
        if c == '"' && !in_single {
            in_double = !in_double;
            cur.push(c);
            continue;
        }
        if !in_single && !in_double {
            if c == '/' && chars.peek() == Some(&'/') {
                while let Some(&nc) = chars.peek() {
                    chars.next();
                    if nc == '\n' {
                        break;
                    }
                }
                continue;
            }
            if c == '[' {
                bracket_depth += 1;
            } else if c == ']' && bracket_depth > 0 {
                bracket_depth -= 1;
            } else if (c == ',' || c == '\n') && bracket_depth == 0 {
                let t = cur.trim();
                if !t.is_empty() {
                    entries.push(t.to_string());
                }
                cur.clear();
                continue;
            }
        }
        cur.push(c);
    }
    let t = cur.trim();
    if !t.is_empty() {
        entries.push(t.to_string());
    }
    entries
}

/// Extract `methods`, `rule`, `timeoutMs`, `route`, and `description` from comment directives or `export const config = { ... }`.
pub fn parse_function_config(code: &str) -> FunctionConfig {
    let mut cfg = FunctionConfig::default();

    // 1. Comment directives: // @methods POST,GET  // @rule ...  // @timeout 10000  // @route ... // @description ...
    for line in code.lines().take(60) {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("//") {
            let directive = rest.trim();
            if let Some(val) = directive.strip_prefix("@methods") {
                let methods: Vec<String> = val
                    .split([',', ' '])
                    .map(|s| s.trim().to_uppercase())
                    .filter(|s| !s.is_empty())
                    .collect();
                if !methods.is_empty() {
                    cfg.methods = methods;
                }
            } else if let Some(val) = directive.strip_prefix("@rule") {
                let r = val.trim();
                if !r.is_empty() {
                    cfg.rule = r.to_string();
                }
            } else if let Some(val) = directive.strip_prefix("@timeout") {
                if let Ok(ms) = val.trim().parse::<u64>() {
                    cfg.timeout_ms = ms.clamp(100, 60_000);
                }
            } else if let Some(val) = directive.strip_prefix("@route") {
                let r = val.trim().trim_matches('/').to_string();
                if !r.is_empty() {
                    cfg.route = Some(format!("/{}", r));
                }
            } else if let Some(val) = directive.strip_prefix("@description") {
                let d = val.trim();
                if !d.is_empty() {
                    cfg.description = d.to_string();
                }
            }
        }
    }

    // 2. `export const config = { ... }` / `const config = { ... }` extraction (supports both single-line and multi-line)
    if let Some(cfg_idx) = code
        .find("export const config")
        .or_else(|| code.find("const config"))
    {
        let slice = &code[cfg_idx..];
        if let Some(block) = extract_braced_object(slice) {
            for entry in split_top_level_config_entries(block) {
                if let Some((k, v)) = entry.split_once(':') {
                    let key = k.trim().trim_matches('"').trim_matches('\'');
                    let val = v.trim();
                    match key {
                        "rule" => {
                            let unquoted = val.trim_matches('"').trim_matches('\'').trim();
                            if !unquoted.is_empty() {
                                cfg.rule = unquoted.to_string();
                            }
                        }
                        "timeoutMs" | "timeout_ms" => {
                            if let Ok(ms) = val.parse::<u64>() {
                                cfg.timeout_ms = ms.clamp(100, 60_000);
                            }
                        }
                        "route" => {
                            let unquoted = val.trim_matches('"').trim_matches('\'').trim();
                            if unquoted.is_empty() || unquoted == "null" || unquoted == "undefined" {
                                cfg.route = None;
                            } else {
                                let norm = unquoted.trim_matches('/');
                                cfg.route = if norm.is_empty() {
                                    None
                                } else {
                                    Some(format!("/{}", norm))
                                };
                            }
                        }
                        "description" => {
                            let unquoted = val.trim_matches('"').trim_matches('\'').trim();
                            cfg.description = unquoted.to_string();
                        }
                        "methods" => {
                            let inner = val.trim_start_matches('[').trim_end_matches(']');
                            let methods: Vec<String> = inner
                                .split(',')
                                .map(|m| {
                                    m.trim()
                                        .trim_matches('"')
                                        .trim_matches('\'')
                                        .trim()
                                        .to_uppercase()
                                })
                                .filter(|m| !m.is_empty())
                                .collect();
                            if !methods.is_empty() {
                                cfg.methods = methods;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    cfg
}

/// Extract the body of the first `{ ... }` object literal in `slice`, respecting
/// string literals (`'...'`, `"..."`, `` `...` `` with `\` escapes) and JS comments.
fn extract_braced_object(slice: &str) -> Option<&str> {
    let bytes = slice.as_bytes();
    let open = slice.find('{')?;
    let mut i = open + 1;
    let mut depth: i32 = 1;
    let mut in_str: Option<u8> = None;
    let mut escape = false;

    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = in_str {
            if escape {
                escape = false;
            } else if b == b'\\' {
                escape = true;
            } else if b == q {
                in_str = None;
            }
            i += 1;
            continue;
        }
        if b == b'/' && i + 1 < bytes.len() {
            if bytes[i + 1] == b'/' {
                i += 2;
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            } else if bytes[i + 1] == b'*' {
                i += 2;
                while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                i = (i + 2).min(bytes.len());
                continue;
            }
        }
        match b {
            b'\'' | b'"' | b'`' => in_str = Some(b),
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&slice[open + 1..i]);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn collect_js_files_recursive(
    root: &Path,
    current: &Path,
    out: &mut Vec<FunctionMeta>,
) -> Result<()> {
    if !current.exists() {
        return Ok(());
    }
    let mut entries: Vec<_> = std::fs::read_dir(current)?.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let path = entry.path();
        let file_name = entry.file_name();
        let fname = file_name.to_string_lossy();
        if fname.starts_with('.') || fname.starts_with('_') {
            continue;
        }
        if path.is_dir() {
            collect_js_files_recursive(root, &path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("js") {
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let name = rel.strip_suffix(".js").unwrap_or(&rel).to_string();
            let code = std::fs::read_to_string(&path).unwrap_or_default();
            let cfg = parse_function_config(&code);
            let meta = std::fs::metadata(&path)?;
            let updated_at = meta
                .modified()
                .ok()
                .map(|t| DateTime::<Utc>::from(t).to_rfc3339())
                .unwrap_or_else(|| Utc::now().to_rfc3339());

            out.push(FunctionMeta {
                endpoint: format!("/api/fn/{}", name),
                path: rel,
                name,
                methods: cfg.methods,
                rule: cfg.rule,
                timeout_ms: cfg.timeout_ms,
                route: cfg.route,
                description: cfg.description,
                size_bytes: meta.len(),
                updated_at,
            });
        }
    }
    Ok(())
}

#[derive(Debug, Clone)]
struct OverrideFunctionEntry {
    name: String,
    file_path: PathBuf,
    route: String,
    methods: Vec<String>,
}

static OVERRIDE_ROUTES: LazyLock<RwLock<Vec<OverrideFunctionEntry>>> =
    LazyLock::new(|| RwLock::new(Vec::new()));
static HAS_OVERRIDE_FUNCTIONS: AtomicBool = AtomicBool::new(false);

/// Computes all equivalent route path aliases for route overrides.
pub fn collection_route_aliases(path: &str) -> Vec<String> {
    let clean = path.trim().trim_matches('/').to_lowercase();
    let mut aliases = Vec::with_capacity(8);

    let mut add = |s: String| {
        if !aliases.contains(&s) {
            aliases.push(s);
        }
    };

    add(clean.clone());
    if let Some(without_api) = clean.strip_prefix("api/") {
        add(without_api.to_string());
    } else {
        add(format!("api/{}", clean));
    }

    let is_system = clean.starts_with("api/admins")
        || clean.starts_with("admins")
        || clean.starts_with("api/settings")
        || clean.starts_with("settings")
        || clean.starts_with("api/backups")
        || clean.starts_with("backups")
        || clean.starts_with("api/functions")
        || clean.starts_with("functions")
        || clean.starts_with("api/cron")
        || clean.starts_with("cron")
        || clean.starts_with("api/health")
        || clean.starts_with("health")
        || clean.starts_with("api/storage")
        || clean.starts_with("storage")
        || clean.starts_with("api/export")
        || clean.starts_with("api/auth")
        || clean.starts_with("auth")
        || clean.starts_with("_padibase")
        || clean.starts_with("dashboard");

    if !is_system {
        let col_opt = if let Some(rest) = clean
            .strip_prefix("api/collections/")
            .or_else(|| clean.strip_prefix("collections/"))
        {
            if let Some(col) = rest.strip_suffix("/records") {
                if !col.contains('/') { Some(col.to_string()) } else { None }
            } else if !rest.contains('/') {
                Some(rest.to_string())
            } else {
                None
            }
        } else if let Some(rest) = clean
            .strip_prefix("api/tables/")
            .or_else(|| clean.strip_prefix("tables/"))
        {
            if let Some(col) = rest.strip_suffix("/records") {
                if !col.contains('/') { Some(col.to_string()) } else { None }
            } else if !rest.contains('/') {
                Some(rest.to_string())
            } else {
                None
            }
        } else if let Some(rest) = clean.strip_prefix("api/") {
            if let Some(col) = rest.strip_suffix("/records") {
                if !col.contains('/') { Some(col.to_string()) } else { None }
            } else if !rest.contains('/') {
                Some(rest.to_string())
            } else {
                None
            }
        } else if let Some(col) = clean.strip_suffix("/records") {
            if !col.contains('/') { Some(col.to_string()) } else { None }
        } else if !clean.contains('/') {
            Some(clean.clone())
        } else {
            None
        };

        if let Some(col) = col_opt {
            if !col.is_empty() {
                add(format!("api/{}", col));
                add(col.clone());
                add(format!("api/{}/records", col));
                add(format!("{}/records", col));
                add(format!("api/collections/{}/records", col));
                add(format!("collections/{}/records", col));
                add(format!("api/tables/{}/records", col));
                add(format!("tables/{}/records", col));
            }
        }
    }

    aliases
}

/// Scans `functions_dir` and updates the in-memory route override table.
pub fn refresh_override_routes(functions_dir: &Path) {
    let mut entries = Vec::new();
    if functions_dir.exists() {
        let mut metas = Vec::new();
        if collect_js_files_recursive(functions_dir, functions_dir, &mut metas).is_ok() {
            for m in metas {
                if let Some(ref r) = m.route {
                    let clean_route = r.trim().trim_matches('/').to_string();
                    if !clean_route.is_empty() {
                        if let Ok((_, file_path)) = resolve_function_file(functions_dir, &m.name) {
                            entries.push(OverrideFunctionEntry {
                                name: m.name,
                                file_path,
                                route: clean_route,
                                methods: m.methods,
                            });
                        }
                    }
                }
            }
        }
    }
    let has_any = !entries.is_empty();
    if let Ok(mut guard) = OVERRIDE_ROUTES.write() {
        *guard = entries;
    }
    HAS_OVERRIDE_FUNCTIONS.store(has_any, Ordering::Release);
}

fn method_matches(methods: &[String], method_upper: &str) -> bool {
    methods
        .iter()
        .any(|m| m == "*" || m == "ANY" || m.eq_ignore_ascii_case(method_upper))
}

/// Matches an incoming HTTP request against any JS function with `config.route`.
pub fn match_override_function(
    http_method: &str,
    request_path: &str,
) -> Option<(String, PathBuf, HashMap<String, String>)> {
    if !HAS_OVERRIDE_FUNCTIONS.load(Ordering::Relaxed) {
        return None;
    }

    let norm = request_path.trim().trim_matches('/');
    let lower = norm.to_lowercase();

    // Never override core admin/function/system management routes so the Dashboard and API cannot be hijacked
    if lower.is_empty()
        || lower.starts_with("_padibase")
        || lower.starts_with("dashboard")
        || lower.starts_with("api/functions")
        || lower.starts_with("api/admins")
        || lower.starts_with("api/settings")
        || lower.starts_with("api/backups")
        || lower.starts_with("api/auth")
        || lower.starts_with("api/cron")
        || lower.starts_with("api/sql")
        || lower.starts_with("api/storage")
        || lower.starts_with("api/realtime")
        || lower.starts_with("api/api-collection")
        || lower.starts_with("api/export")
        || lower.starts_with("api/health")
    {
        return None;
    }

    let guard = OVERRIDE_ROUTES.read().ok()?;
    if guard.is_empty() {
        return None;
    }

    let method_upper = http_method.trim().to_uppercase();
    let req_aliases = collection_route_aliases(&lower);

    // 1. Exact path & collection alias lookup
    for entry in guard.iter() {
        if entry.route.contains('{') || entry.route.contains(':') {
            continue;
        }
        if !method_matches(&entry.methods, &method_upper) {
            continue;
        }
        let route_lower = entry.route.to_lowercase();
        if req_aliases.contains(&route_lower) {
            return Some((entry.name.clone(), entry.file_path.clone(), HashMap::new()));
        }
    }

    // 2. Pattern matching for routes with `{param}` or `:param`
    let mut candidate_target_segs: Vec<Vec<&str>> = Vec::new();
    candidate_target_segs.push(norm.split('/').collect());
    if let Some(without_api) = norm.strip_prefix("api/") {
        candidate_target_segs.push(without_api.split('/').collect());
    }

    let req_segs = norm.split('/').collect::<Vec<_>>();
    let col_record_id: Option<(&str, &str)> = if req_segs.len() == 3 && req_segs[0].eq_ignore_ascii_case("api") {
        Some((req_segs[1], req_segs[2]))
    } else if req_segs.len() == 2 {
        Some((req_segs[0], req_segs[1]))
    } else if req_segs.len() == 5
        && req_segs[0].eq_ignore_ascii_case("api")
        && req_segs[1].eq_ignore_ascii_case("collections")
        && req_segs[3].eq_ignore_ascii_case("records")
    {
        Some((req_segs[2], req_segs[4]))
    } else if req_segs.len() == 4
        && req_segs[0].eq_ignore_ascii_case("collections")
        && req_segs[2].eq_ignore_ascii_case("records")
    {
        Some((req_segs[1], req_segs[3]))
    } else {
        None
    };

    let synth_api_col_records;
    let synth_col_records;
    let synth_api_col;
    let synth_col;
    if let Some((col, id)) = col_record_id {
        synth_api_col_records = vec!["api", "collections", col, "records", id];
        synth_col_records = vec!["collections", col, "records", id];
        synth_api_col = vec!["api", col, id];
        synth_col = vec![col, id];
        candidate_target_segs.push(synth_api_col_records);
        candidate_target_segs.push(synth_col_records);
        candidate_target_segs.push(synth_api_col);
        candidate_target_segs.push(synth_col);
    }

    for entry in guard.iter() {
        if !entry.route.contains('{') && !entry.route.contains(':') {
            continue;
        }
        if !method_matches(&entry.methods, &method_upper) {
            continue;
        }

        let pat_segments: Vec<&str> = entry.route.trim_matches('/').split('/').collect();
        for target_segs in &candidate_target_segs {
            if pat_segments.len() != target_segs.len() {
                continue;
            }
            let mut matched = true;
            let mut extracted = HashMap::new();
            for (p_seg, r_seg) in pat_segments.iter().zip(target_segs.iter()) {
                if let Some(name) = p_seg.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                    extracted.insert(name.to_string(), (*r_seg).to_string());
                } else if let Some(name) = p_seg.strip_prefix(':') {
                    extracted.insert(name.to_string(), (*r_seg).to_string());
                } else if !p_seg.eq_ignore_ascii_case(r_seg) {
                    matched = false;
                    break;
                }
            }
            if matched {
                return Some((entry.name.clone(), entry.file_path.clone(), extracted));
            }
        }
    }

    None
}

pub fn list_functions(functions_dir: &Path) -> Result<Vec<FunctionMeta>> {
    if !functions_dir.exists() {
        std::fs::create_dir_all(functions_dir)?;
    }
    let mut out = Vec::new();
    collect_js_files_recursive(functions_dir, functions_dir, &mut out)?;
    refresh_override_routes_from_metas(functions_dir, &out);
    Ok(out)
}

fn refresh_override_routes_from_metas(functions_dir: &Path, metas: &[FunctionMeta]) {
    let mut entries = Vec::new();
    for m in metas {
        if let Some(ref r) = m.route {
            let clean_route = r.trim().trim_matches('/').to_string();
            if !clean_route.is_empty() {
                if let Ok((_, file_path)) = resolve_function_file(functions_dir, &m.name) {
                    entries.push(OverrideFunctionEntry {
                        name: m.name.clone(),
                        file_path,
                        route: clean_route,
                        methods: m.methods.clone(),
                    });
                }
            }
        }
    }
    let has_any = !entries.is_empty();
    if let Ok(mut guard) = OVERRIDE_ROUTES.write() {
        *guard = entries;
    }
    HAS_OVERRIDE_FUNCTIONS.store(has_any, Ordering::Release);
}

pub fn read_function_source(functions_dir: &Path, name: &str) -> Result<(FunctionMeta, String)> {
    let (clean, file_path) = resolve_function_file(functions_dir, name)?;
    if !file_path.exists() {
        return Err(anyhow!("Function '{}' not found.", clean));
    }
    let code = std::fs::read_to_string(&file_path)?;
    let cfg = parse_function_config(&code);
    let meta = std::fs::metadata(&file_path)?;
    let updated_at = meta
        .modified()
        .ok()
        .map(|t| DateTime::<Utc>::from(t).to_rfc3339())
        .unwrap_or_else(|| Utc::now().to_rfc3339());

    Ok((
        FunctionMeta {
            name: clean.clone(),
            path: format!("{}.js", clean),
            endpoint: format!("/api/fn/{}", clean),
            methods: cfg.methods,
            rule: cfg.rule,
            timeout_ms: cfg.timeout_ms,
            route: cfg.route,
            description: cfg.description,
            size_bytes: meta.len(),
            updated_at,
        },
        code,
    ))
}

static PROCESS_START: LazyLock<Instant> = LazyLock::new(Instant::now);

#[inline]
fn now_ms() -> u64 {
    PROCESS_START.elapsed().as_millis() as u64
}

#[derive(Debug)]
pub struct CachedSource {
    pub mtime_nanos: u128,
    pub size_bytes: u64,
    pub updated_at: String,
    pub config: FunctionConfig,
    pub preprocessed_code: String,
    pub checked_at_ms: AtomicU64,
}

static FUNCTION_SOURCE_CACHE: LazyLock<RwLock<HashMap<PathBuf, Arc<CachedSource>>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

/// Clears the cached JS function sources so added, modified, or deleted files in
/// `padi_functions/` are reloaded immediately on the next request.
pub fn clear_function_cache() -> usize {
    if let Ok(mut guard) = FUNCTION_SOURCE_CACHE.write() {
        let count = guard.len();
        guard.clear();
        return count;
    }
    0
}

pub fn get_cached_function(
    functions_dir: &Path,
    name: &str,
) -> Result<(String, PathBuf, Arc<CachedSource>)> {
    let (clean, file_path) = resolve_function_file(functions_dir, name)?;
    let now = now_ms();

    // Fast path: 0 disk syscalls within 500ms TTL window
    if let Ok(guard) = FUNCTION_SOURCE_CACHE.read() {
        if let Some(cached) = guard.get(&file_path) {
            if now.saturating_sub(cached.checked_at_ms.load(Ordering::Relaxed)) < 500 {
                return Ok((clean, file_path, cached.clone()));
            }
        }
    }

    if !file_path.exists() {
        return Err(anyhow!("Function '{}' not found.", clean));
    }

    let meta = std::fs::metadata(&file_path)?;
    let size_bytes = meta.len();
    let modified = meta.modified().ok();
    let mtime_nanos = modified
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    if let Ok(guard) = FUNCTION_SOURCE_CACHE.read() {
        if let Some(cached) = guard.get(&file_path) {
            if cached.mtime_nanos == mtime_nanos && cached.size_bytes == size_bytes {
                cached.checked_at_ms.store(now, Ordering::Relaxed);
                return Ok((clean, file_path, cached.clone()));
            }
        }
    }

    let code = std::fs::read_to_string(&file_path)?;
    let config = parse_function_config(&code);
    let preprocessed_code = preprocess_js_module(&code);
    let updated_at = modified
        .map(|t| DateTime::<Utc>::from(t).to_rfc3339())
        .unwrap_or_else(|| Utc::now().to_rfc3339());

    let entry = Arc::new(CachedSource {
        mtime_nanos,
        size_bytes,
        updated_at,
        config,
        preprocessed_code,
        checked_at_ms: AtomicU64::new(now),
    });

    if let Ok(mut guard) = FUNCTION_SOURCE_CACHE.write() {
        guard.insert(file_path.clone(), entry.clone());
    }

    Ok((clean, file_path, entry))
}

pub fn save_function_source(functions_dir: &Path, name: &str, code: &str) -> Result<FunctionMeta> {
    let (clean, file_path) = resolve_function_file(functions_dir, name)?;
    if let Some(parent) = file_path.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::write(&file_path, code)?;
    if let Ok(mut guard) = FUNCTION_SOURCE_CACHE.write() {
        guard.remove(&file_path);
    }
    HANDLER_GENERATION.fetch_add(1, Ordering::Relaxed);
    let (meta, _) = read_function_source(functions_dir, &clean)?;
    refresh_override_routes(functions_dir);
    Ok(meta)
}

pub fn delete_function(functions_dir: &Path, name: &str) -> Result<bool> {
    let (_, file_path) = resolve_function_file(functions_dir, name)?;
    if let Ok(mut guard) = FUNCTION_SOURCE_CACHE.write() {
        guard.remove(&file_path);
    }
    HANDLER_GENERATION.fetch_add(1, Ordering::Relaxed);
    if file_path.exists() {
        std::fs::remove_file(&file_path)?;
        refresh_override_routes(functions_dir);
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Rename/move a server-side JS function file and return its updated metadata.
pub fn rename_function(
    functions_dir: &Path,
    old_name: &str,
    new_name: &str,
) -> Result<FunctionMeta> {
    let (old_clean, old_path) = resolve_function_file(functions_dir, old_name)?;
    let (new_clean, new_path) = resolve_function_file(functions_dir, new_name)?;

    if !old_path.exists() {
        return Err(anyhow!("Function '{}' not found.", old_clean));
    }

    if old_clean == new_clean {
        let (meta, _) = read_function_source(functions_dir, &old_clean)?;
        return Ok(meta);
    }

    // Allow case-only renames on case-insensitive filesystems (e.g. Windows/macOS).
    let is_case_only_rename = old_clean.eq_ignore_ascii_case(&new_clean);
    if !is_case_only_rename && new_path.exists() {
        return Err(anyhow!("Function '{}' already exists.", new_clean));
    }

    if let Some(parent) = new_path.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent)?;
        }
    }

    std::fs::rename(&old_path, &new_path)?;

    // Clean up empty parent directories left behind under functions_dir.
    let mut dir_cursor = old_path.parent().map(|p| p.to_path_buf());
    while let Some(dir) = dir_cursor {
        if dir == functions_dir {
            break;
        }
        let is_empty = std::fs::read_dir(&dir)
            .map(|mut it| it.next().is_none())
            .unwrap_or(false);
        if is_empty {
            let _ = std::fs::remove_dir(&dir);
            dir_cursor = dir.parent().map(|p| p.to_path_buf());
        } else {
            break;
        }
    }

    if let Ok(mut guard) = FUNCTION_SOURCE_CACHE.write() {
        guard.remove(&old_path);
        guard.remove(&new_path);
    }

    let (meta, _) = read_function_source(functions_dir, &new_clean)?;
    refresh_override_routes(functions_dir);
    Ok(meta)
}

// ============================================================================
// AI-READY CONTEXT GENERATOR (padibase.d.ts & AGENTS.md)
// ============================================================================

fn to_pascal_case(name: &str) -> String {
    name.split(['_', '-', '/'])
        .filter(|s| !s.is_empty())
        .map(|seg| {
            let mut chars = seg.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect()
}

fn field_type_to_ts(ft: &FieldType) -> &'static str {
    match ft {
        FieldType::Number => "number",
        FieldType::Bool => "boolean",
        FieldType::Json => "any",
        _ => "string",
    }
}

fn generate_dts(collections: &[Collection]) -> String {
    let mut out = String::from(
        r#"// Auto-generated by PadiBase. Do not edit manually.
// Re-synced automatically on startup and whenever table schemas change.

export interface PadiRequest {
  method: "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | string;
  path: string;
  /** Path parameters extracted from `config.route` (e.g. `/api/orders/:id` -> `req.params.id`). */
  params: Record<string, string>;
  query: Record<string, string>;
  headers: Record<string, string>;
  body: any;
}

export interface PadiAuth {
  id: string;
  email: string;
  role: string;
  isAdmin: boolean;
}

export interface PadiExecuteResult {
  rowsAffected: number;
  lastInsertId: number | null;
}

export interface PadiPaginateOptions {
  page?: number;
  perPage?: number;
}

export interface PadiDbReader {
  query<T = Record<string, any>>(sql: string, params?: any[]): T[];
  queryOne<T = Record<string, any>>(sql: string, params?: any[]): T | null;
  /** Runs a SELECT query with automatic total count & LIMIT/OFFSET pagination (`{ page, perPage, totalItems, totalPages, items }`). */
  paginate<T = Record<string, any>>(sql: string, params?: any[], opts?: PadiPaginateOptions): PadiPaginatedRecords<T>;
  execute(sql: string, params?: any[]): PadiExecuteResult;
  /** Active Record handle for a table. Mutations auto-broadcast realtime SSE events when table realtime is enabled (or after `db.transaction` commits). */
  table<T = Record<string, any>>(name: string): PadiCollection<T>;
}

export interface PadiDb extends PadiDbReader {
  transaction<T>(fn: (tx: PadiDbReader) => T): T;
}

export interface PadiPaginatedRecords<T = Record<string, any>> {
  page: number;
  perPage: number;
  totalItems: number;
  totalPages: number;
  items: T[];
}

export interface PadiListOptions {
  page?: number;
  perPage?: number;
  sort?: string;
  filter?: string;
  expand?: string | string[];
  with?: string | string[];
  fields?: string | string[];
  select?: string | string[];
  skipTotal?: boolean;
  raw?: boolean;
}

export interface PadiGetOneOptions {
  expand?: string | string[];
  with?: string | string[];
  fields?: string | string[];
  select?: string | string[];
  raw?: boolean;
}

export interface PadiMutationOptions extends PadiGetOneOptions {
  /** Override collection realtime setting for this mutation (`true` = force broadcast SSE, `false` = skip broadcast). */
  realtime?: boolean;
}

export interface PadiDeleteOptions {
  /** Override collection realtime setting for this delete (`true` = force broadcast SSE, `false` = skip broadcast). */
  realtime?: boolean;
}

export interface PadiDeleteResult {
  deleted: boolean;
  id: string;
}

export interface PadiCollectionQuery<T = Record<string, any>> {
  where(filter: string): PadiCollectionQuery<T>;
  sort(expr: string): PadiCollectionQuery<T>;
  orderBy(expr: string): PadiCollectionQuery<T>;
  expand(rel: string | string[]): PadiCollectionQuery<T>;
  with(rel: string | string[]): PadiCollectionQuery<T>;
  fields(cols: string | string[]): PadiCollectionQuery<T>;
  select(cols: string | string[]): PadiCollectionQuery<T>;
  raw(flag?: boolean): PadiCollectionQuery<T>;
  page(n: number): PadiCollectionQuery<T>;
  perPage(n: number): PadiCollectionQuery<T>;
  limit(n: number): PadiCollectionQuery<T>;
  skipTotal(flag?: boolean): PadiCollectionQuery<T>;
  list(opts?: PadiListOptions): PadiPaginatedRecords<T>;
  get(opts?: PadiListOptions): PadiPaginatedRecords<T>;
  first(opts?: PadiListOptions): T | null;
  count(): number;
}

export interface PadiCollection<T = Record<string, any>> {
  list(opts?: PadiListOptions): PadiPaginatedRecords<T>;
  getOne(id: string | number, opts?: PadiGetOneOptions): T | null;
  findById(id: string | number, opts?: PadiGetOneOptions): T | null;
  first(filter?: string | PadiListOptions, opts?: PadiListOptions): T | null;
  create(data: Partial<T> & Record<string, any>, opts?: PadiMutationOptions): T;
  update(id: string | number, data: Partial<T> & Record<string, any>, opts?: PadiMutationOptions): T;
  save(data: Partial<T> & Record<string, any>, opts?: PadiMutationOptions): T;
  delete(id: string | number, opts?: PadiDeleteOptions): PadiDeleteResult;
  remove(id: string | number, opts?: PadiDeleteOptions): PadiDeleteResult;
  count(filter?: string): number;
  where(filter: string): PadiCollectionQuery<T>;
  sort(expr: string): PadiCollectionQuery<T>;
  orderBy(expr: string): PadiCollectionQuery<T>;
  expand(rel: string | string[]): PadiCollectionQuery<T>;
  with(rel: string | string[]): PadiCollectionQuery<T>;
  fields(cols: string | string[]): PadiCollectionQuery<T>;
  select(cols: string | string[]): PadiCollectionQuery<T>;
  raw(flag?: boolean): PadiCollection<T>;
  realtime(flag?: boolean): PadiCollection<T>;
  page(n: number): PadiCollectionQuery<T>;
  perPage(n: number): PadiCollectionQuery<T>;
  limit(n: number): PadiCollectionQuery<T>;
}

export interface PadiHttpResponse {
  status: number;
  ok: boolean;
  headers: Record<string, string>;
  body: any;
  text: string;
}

export interface PadiHttpOptions {
  headers?: Record<string, string>;
  body?: any;
}

export interface PadiHttp {
  request(method: string, url: string, options?: PadiHttpOptions): PadiHttpResponse;
  get(url: string, options?: PadiHttpOptions): PadiHttpResponse;
  post(url: string, options?: PadiHttpOptions): PadiHttpResponse;
  put(url: string, options?: PadiHttpOptions): PadiHttpResponse;
  patch(url: string, options?: PadiHttpOptions): PadiHttpResponse;
  delete(url: string, options?: PadiHttpOptions): PadiHttpResponse;
}

export interface PadiCrypto {
  hmacSha256(secret: string, data: string): string;
  sha256(data: string): string;
  uuid(): string;
}

export interface PadiCache {
  /** Get a cached value by key (returns `null` on miss). Uses Redis when `REDIS_URL` is set, otherwise RAM. */
  get<T = any>(key: string): T | null;
  /** Store a JSON-serializable value in cache with optional TTL in seconds (default: `60`, `0` = no expiry). */
  set(key: string, value: any, ttlSeconds?: number): void;
  /** Delete a cached key. */
  del(key: string): void;
  /** Delete all cached keys matching `prefix` (returns number of removed keys). */
  delPrefix(prefix: string): number;
  /** Return cached value if present; otherwise run `fn()`, store its result for `ttlSeconds`, and return it. */
  remember<T = any>(key: string, ttlSeconds: number, fn: () => T): T;
  /** Returns `true` when backed by Redis (`REDIS_URL`), or `false` when using in-memory fallback. */
  isRedis(): boolean;
}

export interface PadiResponse {
  __padi_response: true;
  status: number;
  headers?: Record<string, string>;
  body: any;
}

export interface PadiContext {
  auth: PadiAuth | null;
  db: PadiDb;
  http: PadiHttp;
  crypto: PadiCrypto;
  cache: PadiCache;
  table<T = Record<string, any>>(name: string): PadiCollection<T>;
  env(key: string, fallback?: string): string;
  log(...args: any[]): void;
  json(data: any, status?: number, headers?: Record<string, string>): PadiResponse;
  error(message: string, status?: number): PadiResponse;
}

export interface PadiFunctionConfig {
  methods?: string[];
  rule?: "public" | '@request.auth.id != ""' | "admin" | string;
  timeoutMs?: number;
  /** Optional custom route or built-in route override (e.g. `"/api/orders/:id"` or `"/api/collections/orders/records"`). */
  route?: string;
  /** Short description shown in Dashboard & OpenAPI/Postman exports. */
  description?: string;
}

// ================= AUTO-GENERATED TABLE INTERFACES =================
"#,
    );

    for col in collections {
        let iface_name = format!("{}Record", to_pascal_case(&col.name));
        out.push_str(&format!("\nexport interface {} {{\n", iface_name));
        out.push_str("  id: string | number;\n");
        for f in &col.schema {
            if f.name.eq_ignore_ascii_case("id") {
                continue;
            }
            let ts_type = field_type_to_ts(&f.field_type);
            let opt = if f.required { "" } else { "?" };
            out.push_str(&format!("  {}{}: {};\n", f.name, opt, ts_type));
        }
        out.push_str("  created_at?: string;\n");
        out.push_str("  updated_at?: string;\n");
        out.push_str("}\n");
    }

    out
}

fn format_roles_display(roles: &[String]) -> String {
    if roles.is_empty() {
        "`admin`, `user`".to_string()
    } else {
        roles
            .iter()
            .map(|r| format!("`{}`", r))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn generate_agents_index_md(roles: &[String]) -> String {
    let roles_display = format_roles_display(roles);
    format!(
        r#"---
name: padibase
description: >-
  Auto-generated PadiBase project context covering active database tables, schemas, relations,
  REST & Auth APIs, server-side JS functions (`padi_functions/`), `padibase` JS SDK,
  schema migrations, RBAC roles, security/performance guardrails, and reverse-proxy/SSE setup.
  Use whenever working with this PadiBase backend, API endpoints, database tables, migrations, or functions.
---

# PadiBase Skill Context (`.agents/skills/padibase/`)

> **Auto-generated by PadiBase** on startup, whenever table schemas or RBAC roles change, via `padibase migrate`, `padibase role ...`, or `POST /api/functions/sync-types`.

## Core Rule: Built-in API / CRUD First (Avoid Unnecessary JS Functions)

**ALWAYS prioritize PadiBase's built-in REST API & JS SDK (`padibase`) over custom server-side JS functions (`padi_functions/`):**
- **DO NOT** create `padi_functions/*.js` for operations that the built-in API already handles: standard CRUD (`GET`, `POST`, `PATCH`, `PUT`, `DELETE`), pagination, sorting, filtering, relation expansion (`?expand=` / `?with=`), batch create/delete, count/first, export/import, auth (`/api/auth/*`), file storage (`/api/storage/*`, `/api/files/*`), or Realtime SSE (`/api/realtime`).
- **ONLY** use `padi_functions/*.js` for operations that **cannot** be done with the built-in API, such as:
  - Multi-table atomic transactions (`ctx.db.transaction(...)`) with custom business logic
  - Dashboard aggregations, analytics, and complex reporting queries (`SUM`, `COUNT`, `GROUP BY`, `JOIN`)
  - Custom validation, computed fields, or side effects before/after writes
  - Third-party HTTP integrations (`ctx.http.*`) and incoming webhooks
  - Custom endpoints or route overrides that transform payloads across multiple tables

## Documentation Map

| File | Purpose |
|---|---|
| [tables.md](tables.md) | Active database tables, column names, types, and relations |
| [api-list.md](api-list.md) | Built-in REST API endpoints, per-table CRUD routes, functions, realtime, and storage |
| [auth-api.md](auth-api.md) | User & Admin Auth APIs (login, register, me, refresh, OTP, OAuth2, Google Authenticator/TOTP, MFA, JS examples, and `padibase auth` CLI) |
| [migrations.md](migrations.md) | How to create and run schema migrations (`padibase migrate`) with JSON examples |
| [js-examples.md](js-examples.md) | Server-side JS functions (`padi_functions/`), runtime APIs, and Patterns 0–6 |
| [js-sdk.md](js-sdk.md) | Client-side usage guide for `padi_js_sdk` (`padibase` npm package) |
| [roles.md](roles.md) | Active RBAC roles, `config.rule` expressions, and `padibase role` CLI commands |
| [security-and-performance.md](security-and-performance.md) | Guardrails for safe, fast, and lightweight PadiBase functions, queries, auth, and `.env` |
| [reverse-proxy.md](reverse-proxy.md) | Reverse proxy (Nginx, Caddy/FrankenPHP), CDN (`TRUST_PROXY`, `TRUST_PROXY_HOPS`), and SSE troubleshooting |

- TypeScript definitions for `padi_functions/*.js` IDE autocomplete live at `../../../padi_functions/padibase.d.ts` (use `@param {{import('./padibase').PadiRequest}} req`).

## Quick Reference

- **Active Roles:** {roles_display}
- **Runtime Folders (Production):** `padi_data/`, `padi_functions/`, `padi_public/` *(dev-only: `.agents/`, `migrations/`, `api_collection/`)*
- **CLI Commands:**
  - `padibase init` — Interactive setup wizard (`.env`, database driver/credentials, super admin)
  - `padibase serve` — Start PadiBase server (auto-runs `init` on first run if `.env` is missing)
  - `padibase refresh [--url <url>] [--token <jwt>]` — Refresh running server's in-memory schema/settings/cron cache, JS function source cache, and AI context without restarting (`POST /api/admins/cache/refresh`)
  - `padibase role list` / `padibase role add <name>` / `padibase role remove <name>` — Manage RBAC roles
  - `padibase resource get <table>` / `padibase resource set <table> --mode <disabled|all|custom> [--fields "id,name"] [--hide-fk true|false]` — Configure table resource fields, relation mode, and optional raw FK hiding (`hideForeignKeys`)
  - `padibase realtime status [table]` / `padibase realtime on|off <table|--all>` — Inspect or toggle Realtime SSE per table or for all tables
  - `padibase blameable status [table]` / `padibase blameable on|off <table|--all>` — Inspect or toggle Blameable Behaviour (`created_by` / `updated_by`) per table or for all tables
  - `padibase table list|sync|indexes <table>|rules get|set <table>|rename <old> <new>|delete <table> --yes` — Manage tables, sync DB schema, inspect indexes, update access rules, rename, or drop tables
  - `padibase record list|get|create|update|delete <table> ...` — Direct record CRUD from CLI
  - `padibase admin list|create|delete|passwd|2fa status|disable <email|id>` — Manage super admins and recover 2FA
  - `padibase backup list|create|restore <filename>` — Manage backups via running server
  - `padibase sql "<query>" [--execute]` — Run raw SQL queries or statements
  - `padibase fn list|sync-types|test <name> [--body <json>]` — List, sync types, or test JS functions
  - `padibase settings get|set <key> <value>` — Inspect or update top-level system settings
  - `padibase storage bucket-create|bucket-delete|delete` — Create/delete storage buckets and delete stored files
  - `padibase auth show|register|password|otp|totp|oauth2|oauth2-set|oauth2-remove|mfa|session --table users` — Configure auth table `authOptions` including session policy (`multi`, `single`, `single_per_device`; development mode only)
  - `padibase email show|set|reset` — Inspect, customize, and reset email templates (development mode only)
  - `padibase cron list` / `padibase cron add <name> -s <schedule> -t <sql|http|function>` / `run` / `remove` / `enable` / `disable` — Manage scheduled cron jobs
  - `padibase storage info` / `padibase storage list [bucket]` / `padibase storage read <path>` — Inspect storage buckets & read stored files
  - `padibase seed [table] --count 10 [--fresh]` (alias: `mock`) — Generate context-aware mock data (product names for product/item/menu tables, categories, group names for chat/room tables, person names for user/customer columns; development mode only)
  - `padibase migrate make <name>` — Generate a numbered schema migration in `./migrations/`
  - `padibase migrate` — Apply pending schema migrations (development mode only)
  - `padibase api-collection [--include-admin]` — Export Postman v2.1.0 collection, Postman Environment (`padi_base_environment.json`), and Insomnia v4 Workspace with Environment (`padi_base_api_collection_insomnia.json`) (excludes Admin/Schema endpoints by default)

> **Important (Agent Rule — Always Run `padibase refresh` After CLI Changes):** Whenever you modify tables, roles, resource settings, auth options, email templates, cron jobs, migrations, or JS functions via **console/CLI commands** (`padibase role add|remove`, `padibase resource set`, `padibase auth ...`, `padibase email set|reset`, `padibase migrate`, etc.), **always run `padibase refresh`** at the end so the running server immediately reloads schema/settings/cron caches, JS function sources, and AI context without needing a restart. *(If you modify `.env`, ask the user to manually restart `padibase serve`.)*

## Environment Safety Matrix (Development vs Production)

| Command | Environment | Notes |
|---|---|---|
| `padibase serve` | **Dev & Prod** | Safe for prod; refuses to boot in prod if `JWT_SECRET` < 32 chars. |
| `padibase refresh` | **Dev & Prod** | Zero-downtime cache refresh (tables, settings, cron, JS functions, AI context) via `POST /api/admins/cache/refresh`. |
| `padibase version` | **Dev & Prod** | Read-only version check. |
| `padibase init` | **Initial Setup** | Safe for first-time setup when `.env` is missing; overwriting an existing `.env` is blocked when `APP_ENV=production`. |
| `padibase admin create` | **Dev & Prod** | Safe for bootstrapping/updating super admin accounts. |
| `padibase role list\|add\|remove` | **Dev & Prod** | Safe; `list` is read-only, `add`/`remove` updates RBAC roles in `_params`. |
| `padibase resource get\|set` | **Dev & Prod** | Safe; configures exposed fields & relation mode (`disabled` / `all` / `custom`) for a table. |
| `padibase realtime status\|on\|off` | **Dev & Prod** | Safe; toggles Realtime SSE per table or `--all` (run `padibase refresh` afterward). |
| `padibase blameable status\|on\|off` | **Dev & Prod** | Safe; toggles Blameable Behaviour (`created_by` / `updated_by`) per table or `--all` (run `padibase refresh` afterward). |
| `padibase cron list\|add\|enable\|disable\|remove\|run` | **Dev & Prod** | Safe for managing scheduled jobs; double-check SQL/function before `cron run` in prod. |
| `padibase storage info\|list\|read` | **Dev & Prod** | Read-only inspection of storage buckets and files (supports local & S3). |
| `padibase table list\|sync\|indexes\|rules get` | **Dev & Prod** | Safe schema inspection & DB sync. |
| `padibase admin list\|create\|passwd\|2fa status\|disable` | **Dev & Prod** | Safe for ops & SSH 2FA recovery. |
| `padibase backup list\|create\|restore` | **Dev & Prod** | Safe for ops backup & disaster recovery. |
| `padibase fn list\|sync-types` / `settings get` | **Dev & Prod** | Safe read-only inspection & type sync. |
| `padibase sql` / `padibase record` | **Dev Only (Blocked in Prod)** | Enforced by `Env::is_development()`; bypasses REST RBAC/validation. |
| `padibase table rules set\|rename\|delete` | **Dev Only (Blocked in Prod)** | Enforced by `Env::is_development()`; destructive DDL / rule mutation. |
| `padibase admin delete` / `settings set` / `fn test` | **Dev Only (Blocked in Prod)** | Enforced by `Env::is_development()`; use Studio UI in prod. |
| `padibase storage bucket-delete\|delete` | **Dev Only (Blocked in Prod)** | Enforced by `Env::is_development()`; permanent file deletion. |
| `padibase api-collection` | **Dev Only (Blocked in Prod)** | Enforced by `Env::is_development()`; refused when `APP_ENV=production`. |
| `padibase auth show\|register\|password\|otp\|totp\|oauth2\|oauth2-set\|oauth2-remove\|mfa\|session` | **Dev Only (Blocked in Prod)** | Enforced by `Env::is_development()`; modifies `_tables.options.authOptions` and masks `clientSecret` by default. |
| `padibase email show\|set\|reset` | **Dev Only (Blocked in Prod)** | Enforced by `Env::is_development()`; manages `email_templates` in system settings (`--subject`, `--body`, `--body-file`). |
| `padibase migrate` / `migrate make` | **Dev Only (Blocked in Prod)** | Enforced by `Env::is_development()`; refused when `APP_ENV=production`. |
| `padibase seed` / `mock` (`--fresh`) | **Dev Only (Blocked in Prod)** | Enforced by `Env::is_development()`; `--fresh` deletes existing rows before seeding. |
"#
    )
}

fn generate_roles_md(roles: &[String]) -> String {
    let roles_display = format_roles_display(roles);
    format!(
        r#"# PadiBase RBAC Roles & Auth Rules

> **Auto-generated by PadiBase.**

## Active Roles in this Project

{roles_display}

## Managing Roles via CLI

```bash
# List all active RBAC roles
padibase role list

# Add a new role (automatically updates system settings & regenerates .agents/ docs)
padibase role add manager
padibase role add cashier

# Remove a custom role (built-in 'admin' role cannot be removed)
padibase role remove cashier
```

## Auth Rules Reference (`export const config.rule` & Collection Rules)

| Rule Value | Who Can Access |
|---|---|
| `"public"` or `"*"` | Anyone (no authentication required) |
| `"admin"` | Superusers / admins only |
| `@request.auth.role = "admin"` | Users with exact role `admin` |
| `@request.auth.role = "admin" \|\| @request.auth.role = "manager"` | Multiple allowed roles |
| `@request.auth.id != ""` | Any logged-in user or admin (valid JWT) |
| `@request.auth.id = user_id` | Owner check against query/body/record field `user_id` |
"#
    )
}

fn sample_json_val_for_field(f: &crate::core::schema::SchemaField) -> Value {
    match f.field_type {
        FieldType::Number => json!(10),
        FieldType::Bool => json!(true),
        FieldType::Email => json!("user@example.com"),
        FieldType::Url => json!("https://example.com"),
        FieldType::Date => json!("2026-01-01 00:00:00"),
        FieldType::Select => f
            .options
            .get("values")
            .and_then(|v| v.as_array())
            .and_then(|arr| arr.first())
            .cloned()
            .unwrap_or_else(|| json!("option_1")),
        FieldType::Json => json!({}),
        FieldType::File => json!("file.png"),
        FieldType::Relation => json!("rec_1234567890"),
        FieldType::Text => json!("string"),
    }
}

fn format_opt_list(label: &str, list: Option<&[String]>) -> String {
    match list {
        Some(items) if !items.is_empty() => format!(
            "{}: {}",
            label,
            items
                .iter()
                .map(|s| format!("`{}`", s))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Some(_) => format!("{}: _(empty)_", label),
        None => String::new(),
    }
}

fn generate_tables_md(
    collections: &[Collection],
    relations_map: &HashMap<String, Vec<crate::core::db::DetectedRelation>>,
) -> String {
    let global_auto_load = crate::core::env::Env::auto_load_relations();
    let mut summary_section = String::new();
    let mut details_section = String::new();

    if collections.is_empty() {
        summary_section.push_str("_No collections created yet._\n");
    } else {
        summary_section.push_str("| Table | Type | Realtime | Relation Mode | Columns |\n|---|---|---|---|---|\n");
        for col in collections {
            let mut cols: Vec<String> = vec!["id".to_string()];
            for f in &col.schema {
                if !f.name.eq_ignore_ascii_case("id") {
                    cols.push(f.name.clone());
                }
            }
            let ctype = match col.collection_type {
                crate::core::schema::CollectionType::Auth => "auth",
                crate::core::schema::CollectionType::View => "view",
                crate::core::schema::CollectionType::Base => "base",
            };
            let realtime_label = if col.realtime { "on" } else { "off" };
            let eff_rels = col.effective_resource_relations(Some("list"));
            let rel_mode = match eff_rels {
                Some(list) if list.is_empty() => "disabled",
                Some(list) if list.len() == 1 && list[0] == "*" => "all",
                Some(_) => "custom",
                None => {
                    if col.auto_load_relations || global_auto_load {
                        "all"
                    } else {
                        "disabled"
                    }
                }
            };
            summary_section.push_str(&format!(
                "| `{}` | `{}` | `{}` | `{}` | {} |\n",
                col.name,
                ctype,
                realtime_label,
                rel_mode,
                cols.iter()
                    .map(|c| format!("`{}`", c))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));

            details_section.push_str(&format!("\n### `{}` (`{}`)\n\n", col.name, ctype));
            if col.schema.is_empty() {
                details_section.push_str("_Only system columns (`id`, `created`, `updated`)._\n");
            } else {
                details_section.push_str("| Column | Type | Required | Unique | Notes |\n|---|---|---|---|---|\n");
                for f in &col.schema {
                    let ftype = format!("{:?}", f.field_type).to_lowercase();
                    let req = if f.required { "yes" } else { "no" };
                    let uniq = if f.unique { "yes" } else { "no" };
                    let notes = f
                        .options
                        .get("collectionId")
                        .and_then(|v| v.as_str())
                        .map(|rel| format!("relation -> `{}`", rel))
                        .unwrap_or_default();
                    details_section.push_str(&format!(
                        "| `{}` | `{}` | {} | {} | {} |\n",
                        f.name, ftype, req, uniq, notes
                    ));
                }
            }

            // Resource & Relation projection configuration
            details_section.push_str("\n**Resource & Relation Config:**\n");
            details_section.push_str(&format!(
                "- **Realtime SSE:** {}\n",
                if col.realtime { "ON (`realtime: true`)" } else { "OFF (`realtime: false`)" }
            ));
            let mode_desc = match rel_mode {
                "custom" => "Custom Relations (`resourceRelations`)",
                "all" if col.auto_load_relations => "All Relations (`*`) via `autoLoadRelations: true`",
                "all" => "All Relations (`*`) via global `AUTO_LOAD_RELATIONS=true`",
                _ => "Disabled (`autoLoadRelations: false`)",
            };
            details_section.push_str(&format!("- **Embedded Relations Mode:** {}\n", mode_desc));

            let eff_fields = col.effective_resource_fields(Some("list"));
            if let Some(rf) = eff_fields {
                details_section.push_str(&format!(
                    "- **Resource Fields (Projected):** {}\n",
                    rf.iter().map(|s| format!("`{}`", s)).collect::<Vec<_>>().join(", ")
                ));
            } else {
                details_section.push_str("- **Resource Fields:** All columns (`*`)\n");
            }

            let mut custom_rel_parts: Vec<String> = Vec::new();
            for (lbl, opt) in [
                ("default", col.resource_relations.as_deref()),
                ("list", col.list_relations.as_deref()),
                ("view", col.view_relations.as_deref()),
                ("all", col.all_relations.as_deref()),
            ] {
                let s = format_opt_list(lbl, opt);
                if !s.is_empty() {
                    custom_rel_parts.push(s);
                }
            }
            if !custom_rel_parts.is_empty() {
                details_section.push_str(&format!(
                    "- **Custom Relations (`resourceRelations`):** {}\n",
                    custom_rel_parts.join(" | ")
                ));
            }

            if let Some(ref rel_fields) = col.resource_relation_fields {
                if !rel_fields.is_empty() {
                    let parts: Vec<String> = rel_fields
                        .iter()
                        .map(|(k, v)| {
                            format!(
                                "`{}` -> [{}]",
                                k,
                                v.iter().map(|f| format!("`{}`", f)).collect::<Vec<_>>().join(", ")
                            )
                        })
                        .collect();
                    details_section.push_str(&format!(
                        "- **Custom Relation Fields:** {}\n",
                        parts.join(", ")
                    ));
                }
            }

            // Expected JSON Response Shape preview for GET /api/{table}
            let mut sample = serde_json::Map::new();
            let allow_field = |name: &str| -> bool {
                if name.eq_ignore_ascii_case("passwordHash")
                    || name.eq_ignore_ascii_case("tokenKey")
                    || name.eq_ignore_ascii_case("password")
                {
                    return false;
                }
                match eff_fields {
                    Some(list) => list.iter().any(|x| x == "*" || x.eq_ignore_ascii_case(name)),
                    None => true,
                }
            };

            if allow_field("id") {
                sample.insert("id".to_string(), json!("rec_1234567890"));
            }
            for f in &col.schema {
                if f.name.eq_ignore_ascii_case("id") || !allow_field(&f.name) {
                    continue;
                }
                sample.insert(f.name.clone(), sample_json_val_for_field(f));
            }
            if allow_field("created") {
                sample.insert("created".to_string(), json!("2026-01-01T00:00:00Z"));
            }
            if allow_field("updated") {
                sample.insert("updated".to_string(), json!("2026-01-01T00:00:00Z"));
            }

            let detected_rels = relations_map
                .get(&col.name)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let mut loaded_any_rel = false;
            for rel in detected_rels {
                let should_load = match eff_rels {
                    Some(list) => list.iter().any(|r| {
                        r == "*"
                            || r.eq_ignore_ascii_case(&rel.column)
                            || r.eq_ignore_ascii_case(&rel.relation_name)
                    }),
                    None => col.auto_load_relations || global_auto_load,
                };
                if should_load {
                    loaded_any_rel = true;
                    let mut rel_obj = serde_json::Map::new();
                    if let Some(sub_fields) = col
                        .effective_relation_fields(&rel.relation_name)
                        .or_else(|| col.effective_relation_fields(&rel.column))
                    {
                        for sf in sub_fields {
                            rel_obj.insert(
                                sf.clone(),
                                json!(if sf.eq_ignore_ascii_case(&rel.target_pk) {
                                    "rec_1234567890"
                                } else {
                                    "..."
                                }),
                            );
                        }
                    } else {
                        // All Relations (*) default: target_pk + display_col only (matches record.rs & UI)
                        rel_obj.insert(rel.target_pk.clone(), json!("rec_1234567890"));
                        if !rel.display_col.eq_ignore_ascii_case(&rel.target_pk) {
                            rel_obj.insert(rel.display_col.clone(), json!("string"));
                        }
                    }
                    sample.insert(rel.relation_name.clone(), Value::Object(rel_obj));
                }
            }

            let sample_json = serde_json::to_string_pretty(&Value::Object(sample))
                .unwrap_or_else(|_| "{}".to_string());
            details_section.push_str("\n**Expected Record Shape (`GET /api/");
            details_section.push_str(&col.name);
            details_section.push_str("`):**\n```json\n");
            details_section.push_str(&sample_json);
            details_section.push_str("\n```\n");
            if !detected_rels.is_empty() && !loaded_any_rel {
                details_section.push_str("_Note: Relations are OFF by default for this table; pass `?expand=<rel>` or `?with=<rel>` to load nested objects._\n");
            }
        }
    }

    format!(
        r#"# PadiBase Active Database Tables

> **Auto-generated by PadiBase.** See `../padi_functions/padibase.d.ts` for full TypeScript interfaces.

## Table Summary

{summary_section}
## Column & Resource Details
{details_section}
"#
    )
}

fn generate_migrations_md() -> String {
    r#"# PadiBase Schema Migrations (`padibase migrate`)

> **Strictly Development-Only:** Refuses to run unless `APP_ENV` is `development`, `dev`, or `local`.

## Workflow

AI agents can create or update tables declaratively by generating a numbered JSON file in `./migrations/*.json` and running `padibase migrate`:

```bash
# 1. Generate a numbered migration file (e.g. ./migrations/001_create_posts.json)
padibase migrate make create_posts

#    Optional: override derived table name
padibase migrate make add_blog_entries --table posts

# 2. Edit the generated JSON schema, then apply pending migrations
padibase migrate

# 3. Re-apply already recorded migrations if needed
padibase migrate --force
```

**What `padibase migrate` does automatically:**
- Creates or alters the physical SQL table (SQLite, MySQL, MariaDB, PostgreSQL).
- Automatically creates single-column indexes for explicit `relation` fields (never guessed by `_id` suffix) and standard columns (`created_at`, `updated_at`, `created_by`, `updated_by`, `user_id`, `status`, `role`) across SQLite, PostgreSQL, MySQL, and MariaDB (with safe `(64)` prefixing for `TEXT`/`BLOB` columns on MySQL/MariaDB).
- Supports optional `"indexes"` arrays for composite and unique indexes.
- Registers or updates table metadata in `_tables`.
- Records the applied file in `_migrations`.
- Regenerates `.agents/skills/padibase/` docs (`SKILL.md`, `tables.md`, etc.) and `padi_functions/padibase.d.ts`.

### Optional Custom / Composite Indexes (`"indexes"`)
Add an `"indexes"` array on any table definition in `./migrations/*.json`:
```json
"indexes": [
  { "name": "idx_orders_tenant_store_created", "columns": ["tenant_id", "store_id", "created_at"] },
  { "columns": ["tenant_id", "code"], "unique": true },
  ["store_id", "status"]
]
```

**Default Access Rules** (when omitted on a new collection):
- `listRule`: `"public"`
- `viewRule`: `"public"`
- `createRule`, `updateRule`, `deleteRule`: `"@request.auth.id != \"\""`

## Supported Field Types

`text`, `number`, `bool`, `email`, `url`, `date`, `json`, `select` (alias: `enum`), `file`, `relation`

*(Aliases like `varchar`, `char`, `string`, `int`, `integer`, `bigint`, `decimal` are accepted; to preserve exact SQL column length/type in Studio UI and cross-DB length validation, include `"options": { "sqlType": "VARCHAR(50)", "length": 50 }` or `"options": { "sqlType": "INT" }`.)*

### Select / Enum Field Format
```json
{
  "name": "status",
  "type": "select",
  "required": true,
  "options": {
    "values": ["draft", "active", "archived"]
  }
}
```
> Note: `padibase seed` and `padibase api-collection` read `options.values` automatically. If you need strict server-side enum enforcement on writes, validate against the allowed list in a `padi_functions/` handler.

## Examples

### Example 1: Create a New Table with Relation (`./migrations/001_create_posts.json`)

```json
{
  "name": "posts",
  "type": "base",
  "realtime": true,
  "blameable": true,
  "listRule": "public",
  "viewRule": "public",
  "createRule": "@request.auth.id != \"\"",
  "updateRule": "@request.auth.id = author_id || @request.auth.role = \"admin\"",
  "deleteRule": "@request.auth.role = \"admin\"",
  "schema": [
    { "name": "title", "type": "text", "required": true },
    { "name": "slug", "type": "text", "required": true, "unique": true },
    { "name": "is_published", "type": "bool" },
    { "name": "views", "type": "number" },
    { "name": "author_id", "type": "relation", "options": { "collectionId": "users" } }
  ]
}
```

### Example 2: Multi-Table Migration (`./migrations/002_create_orders.json`)

You can also place an array of collections (or `{ "collections": [...] }`) in a single migration file:

```json
[
  {
    "name": "orders",
    "type": "base",
    "realtime": true,
    "schema": [
      { "name": "order_number", "type": "text", "required": true, "unique": true },
      { "name": "total", "type": "number", "required": true },
      { "name": "status", "type": "text" },
      { "name": "customer_id", "type": "relation", "options": { "collectionId": "users" } }
    ]
  },
  {
    "name": "order_items",
    "type": "base",
    "schema": [
      { "name": "order_id", "type": "relation", "required": true, "options": { "collectionId": "orders" } },
      { "name": "product_name", "type": "text", "required": true },
      { "name": "qty", "type": "number", "required": true },
      { "name": "price", "type": "number", "required": true }
    ]
  }
]
```
"#
    .to_string()
}

fn generate_js_examples_md() -> String {
    r#"# PadiBase Server-Side JS Functions (`padi_functions/`)

Each `.js` file in `padi_functions/` is automatically **hot-reloaded**, pre-compiled in an in-memory worker pool, and exposed at `/api/fn/<filename>`.
See `../padi_functions/padibase.d.ts` for exact API signatures and auto-generated database table interfaces.

---

## File Structure & IDE Autocomplete

```js
export const config = {
  methods: ["POST"],       // Allowed HTTP methods (default: ["GET", "POST"])
  rule: '@request.auth.id != ""',   // See roles.md for Auth Rules
  timeoutMs: 10000,        // Max execution time in ms (100 - 60000)
  // route: "/api/custom-path/:id", // Optional: expose at a custom route or override a built-in route
  // description: "Short summary",  // Optional: shown in Dashboard & API exports
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  return ctx.json({ ok: true });
}
```

### Runtime Notes
- **Active Record (`ctx.table(name)`)** is the recommended way for CRUD: it uses PadiBase's native record engine (auto IDs, schema defaults, timestamps, relations), returns the **exact same JSON shape as PadiBase's built-in REST API** (`PaginatedRecords` / full `Record`), and **automatically broadcasts Realtime SSE events** when `realtime` is enabled on the table (mutations inside `ctx.db.transaction(...)` broadcast only after commit). Pass `{ realtime: true }` or `{ realtime: false }` in `create`/`update`/`save`/`delete` options (or chain `.realtime(true/false)`) to override the table setting per call.
- **Route Overrides (`config.route`)**: set `route: "/api/collections/sales/records"` or `route: "/api/sales/:id"` to handle custom URLs or override built-in REST routes; matched path segments are available in `req.params`.
- **Paginated SQL (`ctx.db.paginate(sql, params, { page, perPage })`)**: automatically strips any trailing `LIMIT`/`OFFSET`, counts `totalItems`/`totalPages`, and returns `{ page, perPage, totalItems, totalPages, items }`.
- `ctx.db.*`, `ctx.table(name).*`, and `ctx.http.*` are **synchronous** inside PadiBase's embedded JS runtime (no `async`/`await` needed).
- **Automatic Payload Normalization**: `ctx.table(name).create/update` and `tx.table(name).create/update` (as well as REST CRUD) automatically coerce `""` (empty string) to `null` on nullable numeric/boolean/date/uuid columns, coerce boolean/integer strings cleanly (avoiding strict-mode MariaDB `1366` errors), and return descriptive validation errors for invalid values or empty `NOT NULL` columns.
- Always use `?` placeholders in raw SQL queries (`ctx.db.query("SELECT * FROM sales WHERE customer_id = ?", [req.query.customer_id])`).
- Any uncaught `throw new Error(...)` inside `ctx.db.transaction((tx) => { ... })` automatically rolls back the entire transaction (both raw SQL and `tx.table(...)`) and discards queued realtime events.

---

## Active Record (`ctx.table()`) Quick Reference

Use `ctx.table(name)` (or `tx.table(name)` inside `ctx.db.transaction`) for fluent, synchronous queries and mutations:

| Method | Purpose | Example |
|---|---|---|
| `.where(filter)` | Filter rows (PadiBase filter syntax) | `.where('status = "paid" && total >= 100')` |
| `.sort(expr)` / `.orderBy(expr)` | Sort (`-col` = DESC, `col` = ASC) | `.sort("-created_at,name")` |
| `.fields(cols)` / `.select(cols)` | Return only specific primary columns | `.fields("id,name,status")` |
| `.expand(rel)` / `.with(rel)` | Embed Many-to-One FK relations (`{}` / `null`, No N+1) | `.expand("user,category")` |
| `.page(n)` / `.perPage(n)` / `.limit(n)` | Pagination or row cap | `.page(1).perPage(20)` |
| `.skipTotal(true)` | Skip `COUNT(*)` for faster large lists | `.skipTotal(true).list()` |
| `.list(opts?)` / `.get(opts?)` | Return `PaginatedRecords` (`{ page, perPage, totalItems, totalPages, item }`) | `.list()` |
| `.first(filterOrOpts?)` | Return first matching record or `null` | `.where('email = "a@b.com"').first()` |
| `.getOne(id, opts?)` / `.findById(id, opts?)` | Fetch single record by ID (`{ expand, fields }`) | `.getOne(req.params.id, { expand: "user" })` |
| `.count(filter?)` | Return total matching rows as `number` | `.where('status = "active"').count()` |
| `.create(data, opts?)` | Insert record (auto ID, defaults, timestamps, SSE) | `.create({ title: "Hi" })` |
| `.update(id, data, opts?)` | Partial update by ID | `.update(id, { status: "done" })` |
| `.save(data, opts?)` | Upsert (updates if `data.id` exists, otherwise creates) | `.save({ id, name: "Updated" })` |
| `.delete(id, opts?)` / `.remove(id, opts?)` | Delete by ID, returns `{ deleted, id }` | `.delete(id)` |
| `.raw(true)` | Return plain raw rows without resource masking | `.raw(true).list()` |
| `.realtime(false)` | Override table Realtime SSE broadcast per call | `.realtime(false).create(data)` |

### Active Record Common Patterns

#### 1. Count & Existence Check
```js
const orders = ctx.table("orders");
const totalAll = orders.count();
const totalPaid = orders.where('status = "paid"').count();
const latest = orders.where(`user_id = "${ctx.auth.id}"`).sort("-created_at").first();
```

#### 2. Many-to-One Relations (`.expand()` / `.with()`) & Field Projection
```js
// List with embedded relation objects (No N+1) + selected primary fields
const res = ctx.table("orders")
  .where('status = "paid"')
  .expand("customer,cashier")
  .fields("id,invoice_number,grand_total,customer_id")
  .sort("-id")
  .page(Number(req.query.page || 1))
  .perPage(Number(req.query.perPage || 30))
  .list();

// Single record by ID with expand + fields
const order = ctx.table("orders").getOne(req.params.id, {
  expand: "customer",
  fields: "id,invoice_number,grand_total,customer_id",
});
```

#### 3. One-to-Many Nested Array `[]` with Selected Relation Fields (2-Query Batch, No N+1)
When the foreign key lives on the child table (e.g. `question.question_bank_id -> question_bank.id`), combine `ctx.table(...)` for the parent page with one `ctx.db.query("... WHERE fk IN (...)")` batch query:
```js
const res = ctx.table("question_bank")
  .fields("id,name,status")
  .sort("-id")
  .page(Number(req.query.page || 1))
  .perPage(Number(req.query.perPage || 30))
  .list();

const ids = (res.item || []).map((r) => r.id).filter((v) => v != null);
if (ids.length > 0) {
  const ph = ids.map(() => "?").join(",");
  const rows = ctx.db.query(
    `SELECT id, type, question_bank_id FROM question WHERE question_bank_id IN (${ph})`,
    ids
  );
  const grouped = {};
  for (const row of rows) {
    if (!grouped[row.question_bank_id]) grouped[row.question_bank_id] = [];
    grouped[row.question_bank_id].push({ id: row.id, type: row.type });
  }
  for (const item of res.item) {
    item.question = grouped[item.id] || [];
  }
}
return res;
```

#### 4. Upsert (`save`), Raw Mode, & Per-Call Realtime Control
```js
// Upsert: updates if id exists, creates otherwise; disable SSE for bulk/internal sync
const saved = ctx.table("settings").realtime(false).save({ id: "site_cfg", theme: "dark" });

// Raw rows (bypasses resource field masking)
const rawRows = ctx.table("users").raw(true).where('role = "admin"').list();
```

---

## Examples

> **CRITICAL (Built-in API First vs JS Function):** **DO NOT** create a JS function in `padi_functions/` if the operation can be handled by PadiBase's built-in REST API (`/api/<table>`, `/api/<table>/:id`, `/api/auth/*`, `/api/storage/*`, `/api/realtime`) or the `padibase` JS SDK. Built-in endpoints require zero custom code, enforce collection access rules & field projections natively, and automatically broadcast Realtime SSE. **ONLY** write `padi_functions/*.js` for operations that the built-in API cannot do — such as multi-table atomic transactions (`ctx.db.transaction`), dashboard aggregations/reports (`GROUP BY`, `SUM`, `JOIN`), webhooks, third-party HTTP calls, or custom validation/side effects. The CRUD patterns below (`Pattern 0`, `0B`, `0C`) are **reference examples only** for when you must wrap or customize CRUD inside custom business logic.

### Pattern 0: Active Record CRUD with Native PadiBase Responses (`padi_functions/customer.js`)
```js
export const config = { methods: ["GET", "POST", "PATCH", "DELETE"], rule: '@request.auth.id != ""', timeoutMs: 10000 };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const customers = ctx.table("customer");

  if (req.method === "GET") {
    if (req.query.id) {
      const item = customers.getOne(req.query.id);
      return item || ctx.error("Customer not found", 404);
    }
    const q = String(req.query.q || "").replace(/['\\]/g, "");
    return customers
      .where(q ? `name LIKE '%${q}%'` : "")
      .sort("-id")
      .page(req.query.page || 1)
      .perPage(req.query.perPage || 30)
      .list();
  }

  if (req.method === "POST") {
    const created = customers.create(req.body);
    return ctx.json(created, 201);
  }

  if (req.method === "PATCH") {
    return customers.update(req.body?.id ?? req.query.id, req.body);
  }

  if (req.method === "DELETE") {
    return customers.delete(req.body?.id ?? req.query.id);
  }
}
```

### Pattern 0B: Standard Raw SQL CRUD (Without Active Record) (`padi_functions/items_raw.js`)
Use `ctx.db.query`, `ctx.db.queryOne`, `ctx.db.paginate`, and `ctx.db.execute` directly when you want full SQL control without Active Record (`ctx.collection`).
```js
export const config = {
  methods: ["GET", "POST", "PATCH", "DELETE"],
  rule: '@request.auth.id != ""',
  timeoutMs: 10000,
  description: "Standard Raw SQL CRUD without Active Record",
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  if (req.method === "GET") {
    if (req.query.id) {
      const item = ctx.db.queryOne(
        "SELECT id, code, name, stock, buy_price, sell_price FROM items WHERE id = ?",
        [req.query.id]
      );
      return item ? ctx.json(item) : ctx.error("Item not found", 404);
    }

    const q = (req.query.q || "").trim();
    const whereSql = q ? "WHERE name LIKE ? OR code LIKE ?" : "";
    const params = q ? [`%${q}%`, `%${q}%`] : [];
    return ctx.db.paginate(
      `SELECT id, code, name, stock, buy_price, sell_price FROM items ${whereSql} ORDER BY name ASC`,
      params,
      { page: Number(req.query.page || 1), perPage: Number(req.query.perPage || 20) }
    );
  }

  if (req.method === "POST") {
    const { code, name, stock = 0, buy_price = 0, sell_price = 0 } = req.body || {};
    if (!code || !name) return ctx.error("code and name are required", 400);

    const id = ctx.crypto.uuid().replace(/-/g, "").slice(0, 15);
    ctx.db.execute(
      "INSERT INTO items (id, code, name, stock, buy_price, sell_price) VALUES (?, ?, ?, ?, ?, ?)",
      [id, code, name, Number(stock), Number(buy_price), Number(sell_price)]
    );
    const created = ctx.db.queryOne("SELECT * FROM items WHERE id = ?", [id]);
    return ctx.json(created, 201);
  }

  if (req.method === "PATCH") {
    const id = req.body?.id ?? req.query.id;
    if (!id) return ctx.error("id is required", 400);

    const { name, stock, sell_price } = req.body || {};
    const res = ctx.db.execute(
      "UPDATE items SET name = COALESCE(?, name), stock = COALESCE(?, stock), sell_price = COALESCE(?, sell_price) WHERE id = ?",
      [name ?? null, stock ?? null, sell_price ?? null, id]
    );
    if (res.rowsAffected === 0) return ctx.error("Item not found", 404);
    return ctx.json(ctx.db.queryOne("SELECT * FROM items WHERE id = ?", [id]));
  }

  if (req.method === "DELETE") {
    const id = req.body?.id ?? req.query.id;
    if (!id) return ctx.error("id is required", 400);

    const res = ctx.db.execute("DELETE FROM items WHERE id = ?", [id]);
    if (res.rowsAffected === 0) return ctx.error("Item not found", 404);
    return ctx.json({ deleted: true, id });
  }
}
```

### Pattern 0C: Separate Single-Purpose Endpoints (`GET`, `CREATE`, `UPDATE`, `DELETE`)

#### 1. GET List & Detail (`padi_functions/items_get_ar.js`)
```js
export const config = { methods: ["GET"], rule: '@request.auth.id != ""', timeoutMs: 10000 };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const items = ctx.table("items");
  if (req.query.id) {
    const row = items.getOne(req.query.id);
    return row || ctx.error("Item not found", 404);
  }
  const q = String(req.query.q || "").replace(/['\\]/g, "");
  return items
    .where(q ? `name LIKE '%${q}%'` : "")
    .sort("name")
    .page(Number(req.query.page || 1))
    .perPage(Number(req.query.perPage || 20))
    .list();
}
```

#### 2. CREATE (`padi_functions/items_create_ar.js`)
```js
export const config = { methods: ["POST"], rule: '@request.auth.id != ""', timeoutMs: 10000 };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const { code, name, stock = 0, buy_price = 0, sell_price = 0 } = req.body || {};
  if (!code || !name) return ctx.error("code and name are required", 400);

  const created = ctx.table("items").create({
    code,
    name,
    stock: Number(stock),
    buy_price: Number(buy_price),
    sell_price: Number(sell_price),
  });
  return ctx.json(created, 201);
}
```

#### 3. UPDATE (`padi_functions/items_update_ar.js`)
```js
export const config = { methods: ["PATCH", "PUT"], rule: '@request.auth.id != ""', timeoutMs: 10000 };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const id = req.params.id ?? req.body?.id ?? req.query.id;
  if (!id) return ctx.error("id is required", 400);

  const updated = ctx.table("items").update(id, req.body || {});
  return ctx.json(updated);
}
```

#### 4. DELETE (`padi_functions/items_delete_ar.js`)
```js
export const config = { methods: ["DELETE"], rule: '@request.auth.id != ""', timeoutMs: 10000 };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const id = req.params.id ?? req.body?.id ?? req.query.id;
  if (!id) return ctx.error("id is required", 400);

  const result = ctx.table("items").delete(id);
  return ctx.json(result);
}
```

### Pattern 1: Atomic Multi-Table Transaction (`padi_functions/checkout.js`)
```js
export const config = { methods: ["POST"], rule: '@request.auth.id != ""', timeoutMs: 10000 };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const { customer_id, invoice_number, payment_method = "cash", items = [] } = req.body || {};
  if (!Array.isArray(items) || items.length === 0) {
    return ctx.error("Cart items are required", 400);
  }

  const sale = ctx.db.transaction((tx) => {
    let subTotal = 0;
    const lineItems = [];

    for (const row of items) {
      const item = tx.queryOne("SELECT id, name, stock, sell_price FROM items WHERE id = ?", [row.item_id]);
      if (!item || item.stock < row.quantity) {
        throw new Error(`Insufficient stock for item #${row.item_id}`);
      }
      const lineSub = (item.sell_price * row.quantity) - Number(row.discount || 0);
      subTotal += lineSub;
      lineItems.push({ ...row, unit_price: item.sell_price, discount: Number(row.discount || 0), sub_total: lineSub });
    }

    const primary = tx.table("sales").create({
      invoice_number: invoice_number || `INV-${Date.now()}`,
      sale_data: new Date().toISOString().slice(0, 10),
      sub_total: subTotal,
      discount_amount: 0,
      tax_amount: 0,
      grand_total: subTotal,
      payment_method,
      status: "paid",
      customer_id: customer_id || null,
    });

    for (const line of lineItems) {
      tx.table("sale_items").create({
        sale_id: primary.id,
        item_id: line.item_id,
        quantity: line.quantity,
        unit_price: line.unit_price,
        discount: line.discount,
        sub_total: line.sub_total,
      });
      tx.execute("UPDATE items SET stock = stock - ? WHERE id = ?", [line.quantity, line.item_id]);
    }
    return primary;
  });

  return ctx.json(sale, 201);
}
```

### Pattern 2: Multi-Query Dashboard Analytics (`padi_functions/dashboard.js`)
```js
export const config = {
  methods: ["GET"],
  rule: '@request.auth.role = "admin"',
  timeoutMs: 10000,
  description: "Executive dashboard KPIs, daily chart, top items, and recent sales",
};

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const startDate = req.query.start_date || "2000-01-01";
  const endDate = req.query.end_date || "2099-12-31";

  const kpi = ctx.db.queryOne(
    `SELECT
       COUNT(*) AS total_transactions,
       COALESCE(SUM(grand_total), 0) AS total_revenue,
       COALESCE(AVG(grand_total), 0) AS avg_order_value
     FROM sales
     WHERE DATE(sale_data) BETWEEN ? AND ?`,
    [startDate, endDate]
  );

  const inventory = ctx.db.queryOne(
    "SELECT COUNT(*) AS total_items, SUM(CASE WHEN stock <= 10 THEN 1 ELSE 0 END) AS low_stock_items FROM items"
  );

  const daily_chart = ctx.db.query(
    `SELECT DATE(sale_data) AS day, COUNT(*) AS orders, COALESCE(SUM(grand_total), 0) AS revenue
     FROM sales
     WHERE DATE(sale_data) BETWEEN ? AND ?
     GROUP BY DATE(sale_data)
     ORDER BY day DESC
     LIMIT 30`,
    [startDate, endDate]
  );

  return ctx.json({
    range: { startDate, endDate },
    kpi: { ...kpi, ...inventory },
    daily_chart,
  });
}
```

### Pattern 3: Paginated Search & Filter (`padi_functions/search_sales.js`)
```js
export const config = { methods: ["GET"], rule: '@request.auth.id != ""' };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const page = Math.max(1, Number(req.query.page || 1));
  const perPage = Math.min(100, Math.max(1, Number(req.query.perPage || 20)));
  const status = req.query.status || "paid";

  return ctx.db.paginate(
    "SELECT id, invoice_number, sale_data, grand_total, payment_method, status, customer_id FROM sales WHERE status = ? ORDER BY sale_data DESC, id DESC",
    [status],
    { page, perPage }
  );
}
```

### Pattern 4: External HTTP Call / Payment Gateway (`padi_functions/create_payment.js`)
```js
export const config = { methods: ["POST"], rule: '@request.auth.id != ""', timeoutMs: 15000 };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const { sale_id, amount } = req.body || {};
  const resp = ctx.http.post("https://api.payment.example/charge", {
    headers: { Authorization: `Bearer ${ctx.env("PAYMENT_SECRET_KEY")}` },
    body: { sale_id, amount, customer_email: ctx.auth.email },
  });

  if (!resp.ok) {
    ctx.log("Payment error:", resp.status, resp.text);
    return ctx.error("Failed to create payment", 502);
  }
  return ctx.json(resp.body);
}
```

### Pattern 5: Webhook HMAC-SHA256 Verification (`padi_functions/webhook.js`)
```js
export const config = { methods: ["POST"], rule: "public" };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const signature = req.headers["x-signature"] || "";
  const expected = ctx.crypto.hmacSha256(ctx.env("WEBHOOK_SECRET", "dev-secret"), JSON.stringify(req.body || {}));
  if (signature !== expected) {
    return ctx.error("Invalid signature", 401);
  }
  ctx.db.execute("UPDATE sales SET status = 'paid' WHERE id = ?", [req.body?.sale_id]);
  return ctx.json({ received: true });
}
```

### Pattern 6: Scheduled Cron Job Function (`padi_functions/daily_cleanup.js`)
> **Direct In-Process Execution:** Cron jobs with `job_type: "function"` execute the JS file directly in-process via `execute_function` (no HTTP call to `/api/fn/...`). Configure via **UI (`Settings -> Cron & Tasks -> JS Function`)** or **CLI (`padibase cron add "Daily Cleanup" -s "0 2 * * *" -t function --function "daily_cleanup.js"`)**. Set `rule: "admin"` or `rule: "locked"` to restrict HTTP access.
```js
export const config = { methods: ["POST"], rule: "admin" };

/**
 * Trigger via Settings -> Cron & Tasks (Job Type: JS Function).
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const res = ctx.db.execute("DELETE FROM sales WHERE status = 'draft' AND sale_data < date('now', '-30 days')", []);
  ctx.log("Cleaned old draft sales:", res.rowsAffected);
  return ctx.json({ deleted: res.rowsAffected });
}
```

### Pattern 7: Search & Query Caching with Redis / RAM (`padi_functions/search_products.js`)
> **Redis + Automatic RAM Fallback:** `ctx.cache` uses Redis automatically when `REDIS_URL` (or `REALTIME_REDIS_URL`) is set in `.env`, and transparently falls back to an in-memory TTL cache otherwise.
```js
export const config = { methods: ["GET"], rule: "public" };

/**
 * @param {import('./padibase').PadiRequest} req
 * @param {import('./padibase').PadiContext} ctx
 */
export default function handler(req, ctx) {
  const q = (req.query.q || "").trim().toLowerCase();
  const page = Math.max(1, Number(req.query.page || 1));
  const cacheKey = `search:items:${q}:p${page}`;

  const result = ctx.cache.remember(cacheKey, 60, () => {
    const whereSql = q ? "WHERE name LIKE ? OR code LIKE ?" : "";
    const params = q ? [`%${q}%`, `%${q}%`] : [];
    return ctx.db.paginate(
      `SELECT id, code, name, stock, sell_price FROM items ${whereSql} ORDER BY name ASC`,
      params,
      { page, perPage: 20 }
    );
  });

  return ctx.json(result);
}
```
"#
    .to_string()
}

fn generate_api_list_md(collections: &[Collection]) -> String {
    let mut table_routes = String::new();
    if collections.is_empty() {
        table_routes.push_str("_No collections created yet._\n");
    } else {
        table_routes.push_str("| Table | Type | List / Create | Detail / Update / Delete |\n|---|---|---|---|\n");
        for col in collections {
            let ctype = match col.collection_type {
                crate::core::schema::CollectionType::Auth => "auth",
                crate::core::schema::CollectionType::View => "view",
                crate::core::schema::CollectionType::Base => "base",
            };
            table_routes.push_str(&format!(
                "| `{name}` | `{ctype}` | `GET, POST /api/{name}` | `GET, PATCH, PUT, DELETE /api/{name}/{{id}}` |\n",
                name = col.name,
                ctype = ctype
            ));
        }
    }

    format!(
        r#"# PadiBase Built-in REST API List

> **Auto-generated by PadiBase.** All endpoints are served under `/api/*`. Export full Postman v2.1.0 JSON via `GET /api/api-collection` or `padibase api-collection`.

## 1. Active Table CRUD Endpoints

Each table automatically exposes short routes (`/api/{{table}}`) as well as `/api/tables/{{table}}/records`:

{table_routes}
### Standard Table Operations (`{{table}}` = table name)

| Method | Endpoint | Description |
|---|---|---|
| `GET` | `/api/{{table}}` | Paginated list (`?page=1&perPage=30&sort=-created&filter=...&expand=...`) |
| `POST` | `/api/{{table}}` | Create a new record |
| `GET` | `/api/{{table}}/{{id}}` | Get a single record by ID |
| `PATCH` / `PUT` | `/api/{{table}}/{{id}}` | Update a record by ID |
| `DELETE` | `/api/{{table}}/{{id}}` | Delete a record by ID |
| `GET` | `/api/{{table}}/all` | Fetch all records without pagination |
| `GET` | `/api/{{table}}/count` | Count records matching optional `filter` |
| `GET` | `/api/{{table}}/first` | Fetch first matching record |
| `POST` | `/api/{{table}}/create-batch` | Batch insert multiple records |
| `POST` | `/api/{{table}}/delete-batch` | Batch delete multiple records by IDs |
| `GET` | `/api/{{table}}/export` | Export records (JSON / CSV) |
| `POST` | `/api/{{table}}/import` | Import records |

---

## 2. Server-Side JS Functions (`padi_functions/`)

| Method | Endpoint | Description |
|---|---|---|
| `ANY` | `/api/fn/{{*path}}` | Execute hot-reloaded JS function (`padi_functions/<name>.js`) |
| `POST` | `/api/functions/sync-types` | Regenerate `padibase.d.ts` & `.agents/` docs (Admin) |
| `POST` | `/api/functions/test/{{*name}}` | Test-run a JS function from Studio (Admin) |

---

## 3. System, Tables, SQL, Realtime, Storage & Ops

| Method | Endpoint | Description |
|---|---|---|
| `GET` | `/api/health` | Server & database health check |
| `GET` | `/api/api-collection` | Export full Postman v2.1.0 API collection JSON |
| `GET` / `POST` | `/api/tables` | List or create tables (Admin) |
| `GET` / `POST` | `/api/tables/sync` | Introspect DB tables & sync `_tables` (Admin) |
| `PUT` | `/api/tables/import` | Import table schemas (Admin) |
| `POST` / `PATCH` | `/api/tables/{{name_or_id}}/rename` | Rename a table (Admin) |
| `GET` | `/api/tables/{{name_or_id}}/indexes` | List physical database indexes (`PRIMARY`, `UNIQUE`, `INDEX`) for a table (Admin; also `/api/collections/{{name_or_id}}/indexes`) |
| `POST` | `/api/transactions` (or `/api/batch`) | Atomic multi-operation transaction |
| `POST` | `/api/sql` (`/api/sql/query`, `/api/sql/execute`) | Execute raw SQL (Admin) |
| `GET` | `/api/realtime` | Subscribe to Realtime SSE events |
| `GET` | `/api/storage` (`/api/storage/files`, `/api/storage/buckets`) | List storage buckets & files (`?bucket=<name>&folder=<subpath>`) |
| `POST` | `/api/storage/buckets` | Create storage bucket (JSON `{{ "name": "..." }}`) |
| `POST` / `DELETE` | `/api/storage/buckets/{{bucket}}` | Create or delete a storage bucket |
| `POST` | `/api/storage/{{bucket}}` (or `/api/files/{{bucket}}`) | Upload file to a bucket (multipart, optional `?folder=<subpath>`) |
| `GET` / `DELETE` | `/api/storage/{{bucket}}/{{*path}}` | Download/view or delete a file in a bucket (supports nested subfolder paths) |
| `GET` / `POST` | `/api/cron/jobs` | List or create scheduled cron jobs (Admin) |
| `PATCH` / `DELETE` | `/api/cron/jobs/{{id}}` | Update or delete cron job (Admin) |
| `POST` | `/api/cron/jobs/{{id}}/run` | Trigger a cron job immediately (Admin) |
| `GET` / `POST` | `/api/backups` | List or create backups (Admin) |
| `POST` | `/api/backups/{{filename}}/restore` | Restore a backup (Admin) |
| `GET` / `POST` / `PATCH` | `/api/settings` | Read or update system settings & RBAC roles (Admin) |

---

## 4. Response Envelope (`RESPONSE_FORMAT`) & Query Parameters

- **`RESPONSE_FORMAT=full`** *(default)*: `{{"success": true, "message": "...", "message_code": "...", "item": ... | "items": [...], "meta": {{ "page", "perPage", "totalItems", "totalPages" }}, "debug": ...}}` (note: `debug` is only included when `APP_DEBUG=true`).
- **`RESPONSE_FORMAT=simple`**: `{{"success": true, "message": "...", "item": ... | "items": [...], "meta": ...}}`.
- **`RESPONSE_FORMAT=raw`**: Returns the raw JSON record/array directly without an envelope.
- **Common List Query Params** (`/api/{{table}}` & `/api/collections/{{table}}/records`): `page`, `perPage`, `sort` (e.g. `-created_at`), `filter` (e.g. `status="active"`), and `expand` (comma-separated relation fields).
"#
    )
}

fn generate_auth_api_md(collections: &[Collection]) -> String {
    let auth_cols: Vec<&str> = collections
        .iter()
        .filter(|c| matches!(c.collection_type, crate::core::schema::CollectionType::Auth))
        .map(|c| c.name.as_str())
        .collect();

    let auth_cols_display = if auth_cols.is_empty() {
        "`users`".to_string()
    } else {
        auth_cols
            .iter()
            .map(|c| format!("`{}`", c))
            .collect::<Vec<_>>()
            .join(", ")
    };

    format!(
        r#"# PadiBase Auth API Reference

> **Auto-generated by PadiBase.** Pass the returned JWT token in requests using `Authorization: Bearer <token>`.

**Active Auth Collections:** {auth_cols_display}

---

## 1. Direct User Auth Shortcuts (Default: `users`)

| Method | Endpoint | Description | Request Body / Notes |
|---|---|---|---|
| `GET` | `/api/auth/methods` | List enabled auth methods & public OAuth2 providers | Never exposes `clientSecret` |
| `POST` | `/api/auth/login` | Login with email/username & password | `{{ "identity": "...", "password": "...", "remember": true, "mfaId": "..." }}` (`remember` optional: `false` = 1d, `true` = `JWT_REMEMBER_DAYS`/30d, omitted = `JWT_EXPIRY_DAYS`/14d; `mfaId` optional for MFA step 2) |
| `POST` | `/api/auth/request-otp` | Request a one-time login code via email | `{{ "email": "..." }}` (returns `otpId`, `expiresIn`) |
| `POST` | `/api/auth/auth-with-otp` | Authenticate with OTP code | `{{ "otpId": "...", "password": "123456", "remember": true, "mfaId": "..." }}` (`password` or `code`) |
| `POST` | `/api/auth/auth-with-oauth2` | Authenticate with OAuth2 authorization code | `{{ "provider": "google", "code": "...", "redirectUrl": "...", "codeVerifier": "...", "mfaId": "..." }}` |
| `GET` | `/api/auth/totp/status` | Check current user's Authenticator App status | Requires `Authorization: Bearer <token>` |
| `POST` | `/api/auth/totp/setup` | Generate Base32 secret & `otpauth://` URI for QR code | Requires `Authorization: Bearer <token>` |
| `POST` | `/api/auth/totp/confirm` | Confirm TOTP setup with first 6-digit code | `{{ "code": "123456" }}` (requires Bearer token) |
| `POST` | `/api/auth/totp/disable` | Disable TOTP for current user | `{{ "code": "123456" }}` or `{{ "password": "..." }}` |
| `POST` | `/api/auth/auth-with-totp` | Authenticate with Google Authenticator / TOTP code | `{{ "identity": "...", "code": "123456" }}` or `{{ "mfaId": "...", "code": "123456" }}` |
| `POST` | `/api/auth/register` | Register a new user account (always public) | `{{ "email": "...", "password": "...", "passwordConfirm": "..." }}` (independent of `createRule`; non-admins forced to `role = "user"`) |
| `POST` | `/api/auth/logout` | Invalidate current session/token | Requires `Authorization: Bearer <token>` |
| `GET` | `/api/auth/me` (or `/api/auth/profile`) | Get current authenticated user | Requires `Authorization: Bearer <token>` |
| `PATCH` / `PUT` | `/api/auth/me` (or `/api/auth/profile`) | Update current user profile | Requires `Authorization: Bearer <token>` |
| `GET` / `POST` | `/api/auth/refresh` | Refresh JWT token & user payload | Requires `Authorization: Bearer <token>` (preserves initial session duration) |
| `POST` | `/api/auth/change-password` | Change current user password | `{{ "oldPassword": "...", "password": "...", "passwordConfirm": "..." }}` |
| `POST` | `/api/auth/forgot-password` | Request password reset email | `{{ "email": "..." }}` |
| `POST` | `/api/auth/reset-password` | Confirm password reset with token | `{{ "token": "...", "password": "...", "passwordConfirm": "..." }}` |
| `POST` | `/api/auth/request-verification` | Request email verification link | `{{ "email": "..." }}` |
| `GET` / `POST` | `/api/auth/confirm-verification` | Confirm email verification token | `token` query param or `{{ "token": "..." }}` |
| `POST` | `/api/auth/verify-user/{{id}}` | Manually verify a user (Admin) | Requires Admin Bearer token |
| `POST` | `/api/auth/send-verification/{{id}}` | Send verification email to user (Admin) | Requires Admin Bearer token |

---

## 2. Table-Scoped User Auth (`/api/{{table}}/...`)

For any `auth`-type table (e.g. `users`, `customers`, `members`), the following endpoints are also available under `/api/{{table}}/...` (and `/api/tables/{{table}}/...`):

| Method | Endpoint |
|---|---|
| `GET` | `/api/{{table}}/auth-methods` |
| `POST` | `/api/{{table}}/login` (alias: `/api/{{table}}/auth-with-password`) |
| `POST` | `/api/{{table}}/request-otp` |
| `POST` | `/api/{{table}}/auth-with-otp` |
| `POST` | `/api/{{table}}/auth-with-oauth2` |
| `GET` | `/api/{{table}}/totp/status` |
| `POST` | `/api/{{table}}/totp/setup` |
| `POST` | `/api/{{table}}/totp/confirm` |
| `POST` | `/api/{{table}}/totp/disable` |
| `POST` | `/api/{{table}}/auth-with-totp` |
| `POST` | `/api/{{table}}/register` |
| `POST` | `/api/{{table}}/logout` |
| `GET` / `PATCH` / `PUT` | `/api/{{table}}/me` (alias: `/api/{{table}}/profile`) |
| `GET` / `POST` | `/api/{{table}}/auth-refresh` |
| `POST` | `/api/{{table}}/change-password` |
| `POST` | `/api/{{table}}/forgot-password` (alias: `request-password-reset`) |
| `POST` | `/api/{{table}}/reset-password` (alias: `confirm-password-reset`) |
| `POST` | `/api/{{table}}/request-verification` |
| `POST` | `/api/{{table}}/confirm-verification` |
| `POST` | `/api/{{table}}/records/{{id}}/verify` (Admin) |
| `POST` | `/api/{{table}}/records/{{id}}/send-verification` (Admin) |

---

## 3. Super Admin Auth & Management

| Method | Endpoint | Description |
|---|---|---|
| `GET` | `/api/admins/has-admins` | Check if at least one super admin exists |
| `POST` | `/api/admins/auth-with-password` | Login as Super Admin (`{{ "identity": "...", "password": "...", "remember": true }}`; `false` = 1d, else `ADMIN_JWT_EXPIRY_DAYS`/7d) |
| `GET` / `POST` | `/api/admins` | List or create super admin accounts |
| `DELETE` | `/api/admins/{{id}}` | Delete a super admin account |
| `POST` | `/api/admins/users/{{id}}/verify` | Manually verify a user (Admin) |
| `POST` | `/api/admins/users/{{id}}/send-verification` | Send verification email to user (Admin) |

---

## 4. Multi-Method Auth & MFA Notes

- Auth method settings are stored per auth table in `_tables.options.authOptions` and managed via **Studio → Tables → API & Rules → Settings → Auth Methods**.
- **Public Registration (`allowRegister`)**: Defaults to `true` (ON). `POST .../register` is strictly for public self-signup and is independent of `createRule` (use `POST /api/:table` with `createRule` when admins/staff create users). When set to `false` (OFF), non-admin callers receive `403 Forbidden`.
- **Require Email Verification (`requireEmailVerification`) & Welcome Email (`sendWelcomeEmail`)**: Both default to `false` (OFF) per auth table and live inside **`AUTH & SECURITY → Register`**. When `requireEmailVerification` is `true`, `POST .../register` (for non-admins) sends a verification email (skipping Welcome Email) and returns `{{ verificationRequired: true, message, record }}` without a JWT token, while password/TOTP logins return `403 Forbidden` until `verified` is true. When `false`, Welcome Email is sent only if `sendWelcomeEmail` is `true`.
- **Superuser Created Email (`email_events.admin_created`)**: Defaults to `false` (OFF) and lives in **Settings → Superusers → Add New Superuser**, with optional custom recipient `email_events.admin_created_to` (empty = new superuser's email). All automatic emails run asynchronously (`tokio::spawn`, 15s SMTP timeout) and are skipped when `SMTP_ENABLED=false`.
- **Password (`password`)**: Configurable `enabled` toggle and allowed `identityFields` (validated against table metadata; exact `email` matches take priority).
- **Email OTP (`otp`)**: Backed by `_otps` (SHA-256 salted hash, single-use, max 5 attempts, expiry `30..=3600s`, length `4..=8` digits). Requires SMTP enabled for production delivery.
- **OAuth2 (`oauth2`)**: Built-in presets for `apple`, `google`, `microsoft`, `yandex`, `facebook`, `github`, `gitlab`, `bitbucket`, `discord`, `twitter`, `spotify`, `slack`, `twitch`, `linkedin`, and `kakao`, plus custom OAuth2/OIDC providers with optional PKCE. Account links are stored in `_external_auths`.
- **Google Authenticator / TOTP (`totp`)**: Pure-Rust RFC 6238 TOTP (6 digits, 30s period, ±30s skew, replay protection via `last_used_step`), backed by `_totp_secrets`. Users enroll via `POST .../totp/setup` → scan QR (`otpauthUrl`) → `POST .../totp/confirm`, and authenticate standalone or as MFA step 2 via `POST .../auth-with-totp`.
- **MFA (`mfa`)**: When enabled, completing factor 1 returns `401 Unauthorized` with `{{ "mfaId": "...", "expiresIn": 1800, "firstMethod": "password" }}`. Submit a **different** enabled auth method (`password`, `otp`, `totp`, or `oauth2`) with `{{ "mfaId": "..." }}` to consume the single-use `_mfas` session and receive the JWT. Set `mfa.skipForOAuth2: true` (default `true`) to allow standalone OAuth2 logins (without `mfaId`) to sign in directly without a second factor while password logins still require MFA.
- **Session Policy (`sessionMode`)**: Controls concurrent logins per auth table via **Studio → Tables → API & Rules → Settings → Session Policy** or `padibase auth session`. Modes: `multi` (default, unlimited concurrent sessions), `single` (only 1 active session across all devices; new login revokes previous sessions), and `single_per_device` (1 active session per device channel such as `web`, `mobile`, `desktop`, `tablet`, or custom channel via `deviceType` body field or `X-Device-Type` header — logging in on a second browser revokes only the previous `web` session while keeping `mobile` active). Changing or resetting a password always revokes all active channels.
- **Email Templates (`email_templates`)**: Subject and HTML body for `welcome`, `verification`, `otp`, `forgot_password`, `password_changed`, and `admin_created` emails are stored in system settings (`email_templates`) and editable live via **Studio → Settings → Mail & SMTP → Email Templates** (with clickable variable chips, **Load Example**, and **Reset to Default**). No restart required; test via `POST /api/settings/test-email` (supports `template: "otp"`, `"verification"`, `"welcome"`, `"forgot_password"`, `"password_changed"`, `"admin_created"`, `"test"`).

---

## 5. Client Code Examples (Fetch / JavaScript)

```js
const BASE = 'http://127.0.0.1:8085';
const TABLE = 'users';

// 5.1 Discover enabled auth methods & public OAuth2 providers (never returns clientSecret)
async function getAuthMethods() {{
  const res = await fetch(`${{BASE}}/api/${{TABLE}}/auth-methods`);
  return res.json();
}}

// 5.2 Email OTP login
async function requestEmailOtp(email) {{
  const res = await fetch(`${{BASE}}/api/${{TABLE}}/request-otp`, {{
    method: 'POST',
    headers: {{ 'Content-Type': 'application/json' }},
    body: JSON.stringify({{ email }}),
  }});
  return res.json(); // {{ otpId, expiresIn }}
}}

async function verifyEmailOtp(otpId, code, mfaId = undefined) {{
  const res = await fetch(`${{BASE}}/api/${{TABLE}}/auth-with-otp`, {{
    method: 'POST',
    headers: {{ 'Content-Type': 'application/json' }},
    body: JSON.stringify({{ otpId, code, mfaId, remember: true }}),
  }});
  return {{ status: res.status, data: await res.json() }};
}}

// 5.3 OAuth2 login (PKCE) — example with Google
async function startOAuth2Login(providerName = 'google') {{
  const methods = await getAuthMethods();
  const provider = methods.oauth2?.providers?.find((p) => p.name === providerName);
  if (!provider) throw new Error(`OAuth2 provider "${{providerName}}" is not enabled`);

  const redirectUrl = `${{window.location.origin}}/auth/callback`;
  const state = crypto.randomUUID();
  const verifier = crypto.randomUUID() + crypto.randomUUID();
  sessionStorage.setItem('oauth_state', state);
  sessionStorage.setItem('oauth_verifier', verifier);
  sessionStorage.setItem('oauth_provider', provider.name);

  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(verifier));
  const challenge = btoa(String.fromCharCode(...new Uint8Array(digest)))
    .replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');

  const params = new URLSearchParams({{
    client_id: provider.clientId,
    redirect_uri: redirectUrl,
    response_type: 'code',
    scope: provider.scopes,
    state,
    ...(provider.pkce ? {{ code_challenge: challenge, code_challenge_method: 'S256' }} : {{}}),
  }});
  window.location.href = `${{provider.authUrl}}?${{params.toString()}}`;
}}

async function completeOAuth2Callback() {{
  const qs = new URLSearchParams(window.location.search);
  const code = qs.get('code');
  const state = qs.get('state');
  if (!code || state !== sessionStorage.getItem('oauth_state')) {{
    throw new Error('Invalid OAuth2 state or code');
  }}
  const res = await fetch(`${{BASE}}/api/${{TABLE}}/auth-with-oauth2`, {{
    method: 'POST',
    headers: {{ 'Content-Type': 'application/json' }},
    body: JSON.stringify({{
      provider: sessionStorage.getItem('oauth_provider'),
      code,
      codeVerifier: sessionStorage.getItem('oauth_verifier'),
      redirectUrl: `${{window.location.origin}}/auth/callback`,
    }}),
  }});
  return {{ status: res.status, data: await res.json() }}; // {{ token, record, meta }} or 401 {{ mfaId }}
}}

// 5.4 Google Authenticator / TOTP enrollment (authenticated user)
async function getTotpStatus(token) {{
  const res = await fetch(`${{BASE}}/api/${{TABLE}}/totp/status`, {{
    headers: {{ Authorization: `Bearer ${{token}}` }},
  }});
  return res.json(); // {{ available, enabled }}
}}

async function setupTotp(token) {{
  const res = await fetch(`${{BASE}}/api/${{TABLE}}/totp/setup`, {{
    method: 'POST',
    headers: {{ Authorization: `Bearer ${{token}}` }},
  }});
  return res.json(); // Render `otpauthUrl` as a QR code; show `secret` for manual entry
}}

async function confirmTotp(token, code) {{
  const res = await fetch(`${{BASE}}/api/${{TABLE}}/totp/confirm`, {{
    method: 'POST',
    headers: {{ 'Content-Type': 'application/json', Authorization: `Bearer ${{token}}` }},
    body: JSON.stringify({{ code }}),
  }});
  return res.json();
}}

async function disableTotp(token, {{ code, password }}) {{
  const res = await fetch(`${{BASE}}/api/${{TABLE}}/totp/disable`, {{
    method: 'POST',
    headers: {{ 'Content-Type': 'application/json', Authorization: `Bearer ${{token}}` }},
    body: JSON.stringify({{ code, password }}),
  }});
  return res.json();
}}

// 5.5 Two-step MFA login (Password -> Google Authenticator / TOTP or Email OTP)
async function loginWithMfa(identity, password) {{
  const res = await fetch(`${{BASE}}/api/${{TABLE}}/auth-with-password`, {{
    method: 'POST',
    headers: {{ 'Content-Type': 'application/json' }},
    body: JSON.stringify({{ identity, password }}),
  }});
  const data = await res.json();
  if (res.status === 401 && data.mfaId) {{
    // Prompt user for 6-digit TOTP code (or call requestEmailOtp) and submit step 2:
    return {{ requiresMfa: true, mfaId: data.mfaId, firstMethod: data.firstMethod }};
  }}
  if (!res.ok) throw new Error(data.message);
  return {{ requiresMfa: false, token: data.token, record: data.record }};
}}

async function verifyTotpStep(code, {{ mfaId, identity }} = {{}}) {{
  const res = await fetch(`${{BASE}}/api/${{TABLE}}/auth-with-totp`, {{
    method: 'POST',
    headers: {{ 'Content-Type': 'application/json' }},
    body: JSON.stringify({{ mfaId, identity, code, remember: true }}),
  }});
  const data = await res.json();
  if (!res.ok) throw new Error(data.message);
  return data; // {{ token, record }}
}}
```

---

## 6. CLI Console for Auth Settings (`APP_ENV=development` Only)

Agents and developers can inspect and update per-table `authOptions` directly from the terminal. All `padibase auth` commands strictly refuse to run outside `APP_ENV=development`.

```bash
# Show current authOptions (OAuth2 clientSecret is masked unless --reveal-secrets is passed)
padibase auth show --table users

# Toggle public self-registration (default: enabled)
padibase auth register --table users --enable
padibase auth register --table users --require-verification true
padibase auth register --table users --disable

# Identity/Password options
padibase auth password --table users --enable --identity-fields email,username
padibase auth password --table users --disable

# Email OTP options
padibase auth otp --table users --enable --duration 180 --length 6

# Google Authenticator / TOTP options
padibase auth totp --table users --enable --issuer "MyApp"

# OAuth2 toggle & provider management (built-in preset URLs are auto-filled)
padibase auth oauth2 --table users --enable
padibase auth oauth2-set google --table users --client-id "..." --client-secret "..."
padibase auth oauth2-set github --table users --client-id "..." --client-secret "..." --pkce true
padibase auth oauth2-remove github --table users

# MFA (2FA) options (requires at least 2 distinct enabled auth methods)
padibase auth mfa --table users --enable --duration 1800 --skip-for-oauth2 true

# Session policy (concurrent login control: multi | single | single_per_device)
padibase auth session --table users --mode single_per_device
padibase auth session --table users --mode single
padibase auth session --table users --mode multi

# Email templates (development mode only)
padibase email show
padibase email show otp
padibase email set welcome --subject "Selamat datang di {{appName}}!"
padibase email set otp --subject "Kode Login {{APP_NAME}}" --body "<h2>{{OTP_CODE}}</h2><p>Berlaku {{EXPIRES_LABEL}}</p>"
padibase email set verification --body-file ./templates/verify.html
padibase email reset otp
padibase email reset all
```
"#
    )
}

fn generate_js_sdk_md() -> String {
    r#"# PadiBase Client JS/TS SDK (`padi_js_sdk` / `padibase`)

> **Auto-generated by PadiBase.** Official zero-dependency client SDK for Browsers, Vue, React, Svelte, Next.js, Nuxt, and Node.js 18+.

---

## 1. Installation & Singleton Setup

```bash
# Install PadiBase JS/TS SDK
npm i padibase
```

Create a shared singleton (`src/lib/padi.js` or `src/lib/padi.ts`):

```ts
import PadiBase from 'padibase';

export const padi = new PadiBase(
  import.meta.env?.VITE_PADIBASE_URL || 'http://127.0.0.1:8085'
);

export default padi;
```

- Automatically persists JWT & user session in `localStorage` (`padi.authStore`) with in-memory fallback for Node/SSR.
- Automatically injects `Authorization: Bearer <token>` on every request.
- Supports global interceptors (`beforeRequest`, `afterResponse`, `onError`) and `unwrap` control (`true` by default for `RESPONSE_FORMAT=full`; read `padi.lastMeta` / `padi.lastDebug` without extra helpers):

```ts
export const padi = new PadiBase(
  import.meta.env?.VITE_PADIBASE_URL || 'http://127.0.0.1:8085',
  {
    unwrap: true, // set false to receive raw { success, item, meta, debug } envelopes
    beforeRequest(ctx) {
      ctx.headers['X-Terminal-Id'] = localStorage.getItem('terminal_id') || '';
    },
    afterResponse(ctx) {
      if (import.meta.env?.DEV) {
        console.debug(`[PadiBase] ${ctx.method} ${ctx.path}`, ctx.status, ctx.debug);
      }
    },
    onError(ctx) {
      console.error(`[PadiBase Error] ${ctx.method} ${ctx.path}`, ctx.error);
    },
  }
);
```

---

## 2. Table & Records CRUD (`padi.table(name)` / `padi.from(name)`)

```ts
// Paginated list
const page1 = await padi.table('posts').getList(1, 20, {
  sort: '-created',
  filter: 'is_published = true',
});

// Fetch all records without pagination
const all = await padi.table('posts').getFullList({ sort: '-created' });

// Single record by ID
const post = await padi.table('posts').getOne('RECORD_ID');

// Create, Update, Delete
const created = await padi.table('posts').create({ title: 'Hello', is_published: true });
const updated = await padi.table('posts').update(created.id, { title: 'Updated' });
await padi.table('posts').delete(created.id);
```

> **Backend-Driven Relations:** When `autoLoadRelations` or `resourceRelations` is configured on the table (see `tables.md`), `getList` / `getOne` automatically return embedded relation objects without needing `?expand=` on the client.

---

## 3. Authentication (`padi.auth` & `padi.authStore`)

```ts
// 1. Login (default `users` table; optional { remember: true|false, deviceType: 'web'|'mobile'|'desktop'|'tablet' })
const authData = await padi.auth.login('user@example.com', 'password123', { remember: true, deviceType: 'web' });

// 2. Register
await padi.auth.register({
  email: 'new@example.com',
  username: 'newuser',
  name: 'New User',
  password: 'password123',
  passwordConfirm: 'password123',
});

// 3. Current session & profile
console.log(padi.authStore.isValid, padi.authStore.record);
const me = await padi.auth.getProfile();
await padi.auth.updateProfile({ name: 'Updated Name' });

// 4. Change Password (requires logged-in user)
await padi.auth.changePassword('oldPassword123', 'newPassword456', 'newPassword456');

// 5. Forgot Password & Reset Password
await padi.auth.requestPasswordReset('user@example.com');
await padi.auth.confirmPasswordReset('RESET_TOKEN_FROM_EMAIL', 'newPassword456', 'newPassword456');

// 6. Email Verification
await padi.auth.requestVerification('user@example.com');
await padi.auth.confirmVerification('VERIFY_TOKEN_FROM_EMAIL');

// 7. Refresh token & Logout
await padi.auth.refresh();
await padi.auth.logout();

// 8. Reactive auth state listener
const unsub = padi.authStore.onChange((token, record) => {
  console.log('Auth changed:', Boolean(token), record);
});
```

For custom `auth` tables (e.g. `customers`), use `padi.table('customers').authWithPassword(identity, password, { remember: true })`, `register(...)`, `requestPasswordReset(...)`, `confirmPasswordReset(...)`, `listAuthMethods()`, `requestOtp(...)`, `authWithOtp(...)`, `authWithOAuth2(...)`, `totpStatus()`, `totpSetup()`, `totpConfirm(...)`, `totpDisable(...)`, and `authWithTotp(...)`.

### Multi-Method Auth (OTP, OAuth2, Google Authenticator/TOTP & MFA)

> **SDK Version Check (For AI Agents):** If any method below (`listAuthMethods`, `requestOtp`, `authWithOtp`, `authWithOAuth2`, `totpStatus`, `totpSetup`, `totpConfirm`, `totpDisable`, `authWithTotp`) is missing in `node_modules/padibase` or throws `... is not a function`, the installed `padibase` JS SDK is outdated — notify the user to update it (`npm i padibase@latest` / rebuild `padi_js_sdk`) or use `padi.get(...)` / `padi.post(...)` against the REST endpoints in [auth-api.md](auth-api.md) as a fallback.

```ts
// 1. Discover enabled auth methods & public OAuth2 providers (never exposes clientSecret)
const methods = await padi.auth.listAuthMethods();
// or table-scoped: await padi.table('customers').listAuthMethods();

// 2. Email OTP login
const otpReq = await padi.auth.requestOtp('user@example.com');
await padi.auth.authWithOtp(otpReq.otpId, '123456', { remember: true });

// 3. OAuth2 login (after redirecting to provider.authUrl & receiving ?code=... callback)
const oauthRes = await padi.auth.authWithOAuth2({
  provider: 'google',
  code: callbackCode,
  codeVerifier: storedPkceVerifier,
  redirectUrl: `${window.location.origin}/auth/callback`,
});
console.log(oauthRes.meta?.provider, oauthRes.meta?.isNew);

// 4. Google Authenticator / TOTP enrollment (authenticated user)
const status = await padi.auth.totpStatus(); // { available, enabled }
const setup = await padi.auth.totpSetup();   // Render `setup.otpauthUrl` as QR code
await padi.auth.totpConfirm('123456');
await padi.auth.totpDisable({ code: '123456' }); // or { password: 'currentPassword' }

// 5. Two-step MFA login (Password -> Google Authenticator/TOTP or Email OTP)
try {
  await padi.auth.login('user@example.com', 'password123', { remember: true });
} catch (err: any) {
  if (err.status === 401 && err.data?.mfaId) {
    const mfaId = err.data.mfaId;
    // Complete step 2 using a DIFFERENT enabled method:
    await padi.auth.authWithTotp({ mfaId, code: '123456', remember: true });
    // OR Email OTP:
    // const otp = await padi.auth.requestOtp('user@example.com');
    // await padi.auth.authWithOtp(otp.otpId, '123456', { mfaId, remember: true });
  } else {
    throw err;
  }
}
```

---

## 4. Realtime SSE Subscriptions

```ts
// Subscribe to all events on a table ('*' or specific record ID)
const unsubscribe = await padi.table('posts').subscribe('*', (e) => {
  console.log(e.action, e.record); // 'create' | 'update' | 'delete'
});

// Later, clean up
await unsubscribe();
```

---

## 5. File Storage & Uploads

```ts
// Upload to a bucket (pass a File/Blob or FormData)
const uploaded = await padi.storage.upload('avatars', fileInput.files[0]);

// Upload to a nested subfolder inside a bucket
const page = await padi.storage.upload('chapters', fileInput.files[0], { folder: 'chapter-01' });

// Save the returned URL in any TEXT column
await padi.table('users').update(userId, { avatar_url: uploaded.url });

// Build storage file URL (supports nested paths)
const url = padi.storage.getUrl('avatars', 'avatar.png');
const nestedUrl = padi.storage.getUrl('chapters', 'chapter-01/page-1.jpg');
// Or shorthand / direct path:
const downloadUrl = padi.storage.getUrl('chapters/chapter-01/page-1.jpg', { download: 1 });

// List files inside a subfolder
const files = await padi.storage.list('chapters', undefined, { folder: 'chapter-01' });

// Delete file from bucket (supports nested paths)
await padi.storage.delete('chapters', 'chapter-01/page-1.jpg');
```

---

## 6. Calling Server-Side JS Functions & Direct HTTP

```ts
// Call custom JS function in padi_functions/
const checkout = await padi.fn('checkout', {
  method: 'POST',
  body: { items: [{ item_id: 'itm_1', quantity: 2 }] },
});

// Alias: padi.custom('path') calls /api/fn/path (or direct URL if starting with /api/)
const stats = await padi.custom('reports/monthly');

// Or direct HTTP helper
const health = await padi.get('/api/health');

// Atomic multi-table transaction
await padi.transaction([
  { action: 'create', table: 'posts', data: { title: 'First' } },
  { action: 'create', table: 'posts', data: { title: 'Second' } },
]);
```

---

## 7. Error Handling

```ts
import { ClientResponseError } from 'padibase';

try {
  await padi.table('posts').create({ title: '' });
} catch (err) {
  if (err instanceof ClientResponseError) {
    console.error(err.status, err.message, err.data);
  }
}
```
"#
    .to_string()
}

pub fn resolve_agents_dir(functions_dir: &Path) -> PathBuf {
    functions_dir
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.join(".agents"))
        .unwrap_or_else(|| PathBuf::from(".agents"))
}

pub fn resolve_padibase_skill_dir(functions_dir: &Path) -> PathBuf {
    resolve_agents_dir(functions_dir).join("skills").join("padibase")
}

fn generate_security_perf_md() -> &'static str {
    r#"# PadiBase Security, Performance & Lightweight Guide

> **Auto-generated by PadiBase.** Read this before writing `padi_functions/*.js`, frontend SDK calls, cron jobs, or `.env` settings.

---

## 1. Server-Side JS Functions (`padi_functions/*.js`)
- **Always set an explicit `rule`** in `export const config = { ... }`:
  - Require login: `rule: '@request.auth.id != ""'`
  - Admin or cron only: `rule: 'admin'` or `rule: 'locked'`
  - Never leave mutations or private data endpoints without a rule.
  - Braced route parameters (e.g. `route: "/api/orders/{id}"`) are safely supported by `parse_function_config`.
  - Protected system route prefixes cannot be overridden: `api/auth`, `api/cron`, `api/sql`, `api/storage`, `api/realtime`, `api/api-collection`, `api/export`, `api/health`, `api/admins`, `api/functions`, `api/settings`, `api/backups`, `_padibase`, `dashboard`.
- **Always parameterize SQL**: pass values in the parameter array (`ctx.db.query("SELECT * FROM orders WHERE user_id = ? LIMIT ?", [uid, 50])`), never concatenate `req.query` or `req.body` into SQL strings.
- **Prefer `ctx.db.paginate(...)` or `LIMIT`** over unbounded `ctx.db.query(...)` on large tables, and wrap multi-step writes in `ctx.db.transaction((tx) => { ... })`.
- **Sensitive env protection**: `ctx.env()` blocks core secrets (`JWT_SECRET`, `DATABASE_URL`, `DB_PASSWORD`, `REDIS_URL`, `SMTP_PASSWORD`, `S3_ACCESS_KEY`, `S3_SECRET_KEY`, `ADMIN_PASSWORD`) unless `FUNCTIONS_ALLOW_SENSITIVE_ENV=true`.
- **Keep memory, SSRF & timeouts lean**: QuickJS enforces a **64 MB** heap, **2 MB** stack, `timeoutMs` (100–60,000 ms), and a bounded shared MPMC worker queue (**256** queued jobs; already-cancelled requests are skipped). `ctx.log()` is capped at **200 entries / 64 KiB** (4 KiB/line), responses at **10 MiB**, and `ctx.http` enforces a **30s** timeout, max 3 redirects, and a **5 MiB** response body cap. Outbound requests in `ctx.http` and HTTP cron jobs pass through `net_guard` (blocks loopback, RFC 1918 private IPs, link-local / cloud metadata `169.254.169.254`, CGNAT, IPv6 unique-local/link-local, `localhost`, `*.local`, `*.internal` on URL, DNS, and redirects; relative `/api/...` self-calls remain allowed). Set `HTTP_ALLOW_PRIVATE_NETWORKS=true` only when internal targets are intentionally required.
- **Standard caching for JS function reads (`ctx.cache.remember`)**: For all read-heavy, aggregation, reporting, or lookup `padi_functions/*.js` endpoints, **always wrap queries in `ctx.cache.remember(key, ttlSeconds, () => ...)`** (automatically backed by RAM or Redis when `REDIS_URL` is configured). Include tenant/user/filter parameters in `key` to prevent cross-user leakage, and invalidate related keys via `ctx.cache.del(...)` / `ctx.cache.delPrefix(...)` after mutations.

## 2. Authentication, Queries & Session Safety
- **Session lifetimes & `remember`**:
  - User login (`/api/auth/login` or `/api/{table}/auth-with-password`) accepts optional `remember?: boolean`: `false` = **1 day**, `true` = `JWT_REMEMBER_DAYS` (default **30 days**), omitted = `JWT_EXPIRY_DAYS` (default **14 days**).
  - Admin login (`/api/admins/auth-with-password`) uses `ADMIN_JWT_EXPIRY_DAYS` (default **7 days**), or **1 day** when `remember: false`.
  - `auth-refresh` preserves the initial session duration. Session JWTs require a valid `tk` claim; logout, password change/reset, and admin deletion rotate `tokenKey` and revoke sessions immediately across all CRUD, batch, import, and live `/api/realtime` SSE streams.
- **Role isolation & Realtime SSE**: Non-admin auth-collection users with `role = "admin"` are **not** superusers (`_admins` only) and do not bypass role-specific rules. `/api/realtime` SSE re-validates JWT expiry and session state per event and enforces `list` `resourceFields` projection for non-admins.
- **Query, relation & write safety**:
  - REST filter expressions enforce balanced parentheses (max depth 16); `?sort=` rejects hidden sensitive columns (`passwordHash`, `password`, `tokenKey`, `remember_token`) and emits canonical column names.
  - Custom record `id` values must be safe path segments (no traversal characters).
  - `?with=`/`?expand=` is deduplicated (max 16) and intersected with admin `resourceRelations`.
  - `POST /api/{table}/create-batch` runs atomically inside a single DB transaction (`BEGIN IMMEDIATE` on SQLite); `GET /api/{table}/export` outputs compact projected JSON without auto-loaded relations.
- **One-time tokens & Admin 2FA**: password-reset and verification tokens are never returned in HTTP responses in production or when `APP_HOST` is not loopback. Verification (`role: "verification"`) and admin 2FA challenge (`role: "admin_2fa_pending"`) JWTs are rejected as Bearer session tokens. Admin 2FA endpoints (`/auth-verify-2fa`, `/2fa/verify-enable`, `/2fa/disable`) are rate-limited with a per-admin lockout (5 failed codes → 10 min). `ADMIN_2FA_SKIP_LOCAL` (default `true`) only applies to direct loopback requests with a loopback `Host` header, no forwarding headers, and `TRUST_PROXY=false`.
- **Studio UI CSP**: HTML responses served under `/_padibase/` send a strict same-origin `Content-Security-Policy` (no inline/eval scripts, `object-src 'none'`, `base-uri 'self'`, `form-action 'self'`, `frame-ancestors 'self'`). Public site (`padi_public`) responses are unchanged.
- **Email identity priority**: logins and reset lookups match exact `email` before `username` so usernames cannot shadow another user's email.

## 3. Storage, Cache, Backups & Cron
- **Bucket normalization & S3 streaming**: Bucket names are normalized to lowercase (`storage_rules` matched case-insensitively) with canonical path containment checks on deletion. S3 clients are pooled/cached and S3 downloads stream directly without buffering the entire file in RAM.
- **Upload limits & quota**: single files default to `MAX_UPLOAD_MB=50`. Set `STORAGE_MAX_TOTAL_MB` in `.env` (0 = unlimited) when public registration is enabled so local disk cannot be exhausted.
- **Active content sandbox**: `.html`, `.svg`, `.xml`, and `.js` uploads are stored as `application/octet-stream` on S3 and served as `attachment` with `X-Content-Type-Options: nosniff` and `Content-Security-Policy: default-src 'none'; sandbox`.
- **Bounded cache & safe backups**: In-memory cache is capped at **10,000 entries** (`1 MiB`/value, oldest-25% eviction), and Redis commands enforce a **5s** timeout with escaped glob patterns. `.json` backup upload validation streams via `IgnoredAny` (no DOM OOM), symlinks are skipped on zipping, and backup downloads set `Cache-Control: private, no-store` + `nosniff`.
- **Cron reliability**: slow jobs will not overlap on the same node; keep `CRON_DISTRIBUTED_LOCK=true` in multi-node setups. HTTP cron previews are capped at 8 KiB.
  ```bash
  # Scheduled SQL cleanup
  padibase cron add cleanup_logs -s "0 3 * * *" -t sql --target "DELETE FROM logs WHERE created_at < datetime('now', '-30 days')"
  # Scheduled JS function (padi_functions/daily_digest.js)
  padibase cron add daily_digest -s "0 8 * * *" -t function --target daily_digest
  # Scheduled HTTP webhook
  padibase cron add ping_health -s "*/5 * * * *" -t http --target "/api/health" --method GET
  ```

## 4. Production `.env` Checklist
- `APP_ENV=production` and `APP_DEBUG=false` (never expose SQL profiler blocks publicly).
- `JWT_SECRET` ≥ 32 random characters (startup fails in production if weak).
- Restrict `CORS_ALLOWED_ORIGINS` (avoid `*`), enable `RATE_LIMIT_PER_MINUTE`, and keep `AUTH_RATE_LIMIT_PER_MINUTE` tight (e.g. `15`).
- Restrict Studio/admin access via `ADMIN_UI_ENABLED=false` or `ADMIN_ALLOWED_IPS=...`.
- If hosting a frontend at `/`, set `PADI_PUBLIC_ENABLED=true` and place built static/SPA assets in `PADI_PUBLIC_DIR` (`./padi_public`); keep `PADI_PUBLIC_ENABLED=false` for API-only servers.
- Behind **any** reverse proxy (including same-host `127.0.0.1` Nginx/Caddy/FrankenPHP — loopback peers no longer auto-trust `X-Forwarded-For`), ensure the proxy appends `$proxy_add_x_forwarded_for` and set `TRUST_PROXY=true` + `TRUST_PROXY_HOPS=<proxy_count>` (PadiBase reads `X-Forwarded-For` from the **right**).
- Database pool defaults: `SQLITE_CACHE_SIZE_KB=8000` (120s `idle_timeout`, 10s `acquire_timeout`); graceful shutdown handles both `Ctrl+C` and Unix `SIGTERM` with SQLite `PRAGMA wal_checkpoint(TRUNCATE)`.
- **Per-database production tuning (4 GB VPS baseline):**
  - **SQLite:** local SSD/NVMe only (single writer), `SQLITE_CACHE_SIZE_KB=16000`–`64000`, `SCHEMA_CACHE_TTL_SECS=0`.
  - **MariaDB / MySQL:** `innodb_buffer_pool_size=1G`, `innodb_log_file_size=256M`, `max_connections=200`, private port `3306`, optional `CACHE_SEARCH_TTL_SECS=5`–`60` (or Redis) for hot lookup tables, backup with `mariadb-dump` / `mysqldump --single-transaction`.
  - **PostgreSQL:** `shared_buffers=1GB`, `effective_cache_size=2560MB`, `work_mem=16MB`, `random_page_cost=1.1` (SSD), private port `5432`, PgBouncer for multi-node, backup with `pg_dump -Fc`.
- **Recommended `CACHE_SEARCH_TTL_SECS` (auto-invalidated on REST/SDK writes for both `/api/{table}` and `/api/{table}/all`):** `10`–`15`s if occasional raw SQL/cron/external DB edits happen; **`30`s** *(recommended)* for POS/SaaS apps using PadiBase API/SDK; `60`s for very read-heavy PadiBase-only writes; `0` if external apps frequently write directly to the DB.
"#
}

fn generate_reverse_proxy_md() -> &'static str {
    r#"# PadiBase Reverse Proxy, CDN & Client IP Guide

> **Auto-generated by PadiBase.** Read this when diagnosing reverse proxy, CDN, client IP (`429` / `403`), or Realtime SSE (`/api/realtime`) issues.

---

## 1. Client IP Resolution (`TRUST_PROXY` & `TRUST_PROXY_HOPS`)
PadiBase's `resolve_client_ip` **only** trusts `X-Forwarded-For` / `X-Real-IP` when **`TRUST_PROXY=true`** (loopback peers `127.0.0.1` / `::1` no longer auto-trust forwarding headers).

- **Any reverse proxy (including same-host `127.0.0.1` Nginx/Caddy/FrankenPHP, Docker `172.x.x.x`, or separate VPS)**: You **must** set `TRUST_PROXY=true` in `.env`. Otherwise PadiBase ignores forwarding headers and sees every user as the proxy's IP—causing shared `429 Too Many Requests` rate limits across all users or `403` / allowlist mismatches on `ADMIN_ALLOWED_IPS`.
- **Proxy + CDN chains (`TRUST_PROXY_HOPS`)**: PadiBase reads `X-Forwarded-For` from the **right** so clients cannot spoof their IP:
  - Single proxy (`User -> FrankenPHP/Caddy/Nginx -> PadiBase`): `TRUST_PROXY_HOPS=1`
  - CDN + proxy (`User -> Cloudflare -> FrankenPHP/Nginx -> PadiBase`): `TRUST_PROXY_HOPS=2`
  - Always ensure the proxy **appends** to `X-Forwarded-For` rather than overwriting it.

## 2. Nginx Configuration (`/api/realtime` SSE & IP Forwarding)
If Realtime SSE events are delayed/stalled or client IPs are overwritten, check the Nginx virtual host (`/etc/nginx/sites-available/*.conf` on Ubuntu/Debian or `/etc/nginx/conf.d/*.conf` on RHEL/CentOS):

```nginx
server {
    listen 80;
    server_name api.yourdomain.com;

    client_max_body_size 64M;

    # Dedicated SSE block: must disable buffering & caching
    location /api/realtime {
        proxy_pass http://127.0.0.1:8085;
        proxy_http_version 1.1;
        proxy_set_header Connection '';
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;

        proxy_buffering off;
        proxy_cache off;
        proxy_read_timeout 24h;
    }

    location / {
        proxy_pass http://127.0.0.1:8085;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```
Validate and reload Nginx after editing:
```bash
sudo nginx -t && sudo systemctl reload nginx
```

## 3. Caddy / FrankenPHP Configuration
Exclude `/api/realtime*` from compression and set `flush_interval -1`:
```caddyfile
api.yourdomain.com {
    @not_sse {
        not path /api/realtime*
    }
    encode @not_sse zstd gzip

    reverse_proxy 127.0.0.1:8085 {
        flush_interval -1
    }
}
```

## 4. Public Static & SPA Hosting (`padi_public`)
- **Env flags**: Set `PADI_PUBLIC_ENABLED=true` and `PADI_PUBLIC_DIR=./padi_public` in `.env` to serve a built SPA or static site at `/`. If `index.html` is missing when enabled, PadiBase creates a lightweight *"Under Development"* `index.html` without overwriting existing files.
- **Static / SPA export only (no Node.js SSR)**: Frameworks like Next.js (`output: 'export'`), Nuxt (`ssr: false` / `nuxi generate`), Quasar SPA, Vite, or React must be built as static files (`base: '/'`).
- **Reserved prefixes**: Client-side routes must not start with `/api/*`, `/_padibase/*`, or `/dashboard/*`. Missing non-HTML asset extensions (e.g. `.js`, `.css`, `.png`) return `404` instead of falling back to `index.html`.
- **Caching & Favicons**: Static assets under `assets/`, `_app/`, and `.woff`/`.woff2` are served with `Cache-Control: public, max-age=31536000, immutable` and `ETag`. When `PADI_PUBLIC_ENABLED=true`, `/favicon.ico` and `/favicon.svg` only serve from `PADI_PUBLIC_DIR` (returning `404` if absent, never falling back to the Admin UI favicon).
"#
}

pub async fn sync_ai_context(pool: &DbPool, functions_dir: &Path) -> Result<()> {
    // Only generate `.agents/` and `padibase.d.ts` in development mode.
    if !crate::core::env::Env::is_development() {
        return Ok(());
    }
    if !functions_dir.exists() {
        std::fs::create_dir_all(functions_dir)?;
    }
    let agents_dir = resolve_agents_dir(functions_dir);
    let skill_dir = resolve_padibase_skill_dir(functions_dir);
    if !skill_dir.exists() {
        std::fs::create_dir_all(&skill_dir)?;
    }

    let collections = list_collections(pool).await?;
    let settings = crate::core::db::get_system_settings(pool)
        .await
        .unwrap_or_else(|_| json!({}));
    let roles: Vec<String> = settings
        .get("roles")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();

    let dts = generate_dts(&collections);
    std::fs::write(functions_dir.join("padibase.d.ts"), dts)?;

    // Remove legacy AGENTS.md from padi_functions/ and legacy flat docs from .agents/
    // now that PadiBase agent docs live in .agents/skills/padibase/SKILL.md.
    let legacy_agents_md = functions_dir.join("AGENTS.md");
    if legacy_agents_md.exists() {
        let _ = std::fs::remove_file(&legacy_agents_md);
    }
    const LEGACY_FLAT_DOCS: &[&str] = &[
        "AGENTS.md",
        "roles.md",
        "tables.md",
        "api-list.md",
        "auth-api.md",
        "migrations.md",
        "js-examples.md",
        "js-sdk.md",
        "security-and-performance.md",
        "reverse-proxy.md",
    ];
    for file in LEGACY_FLAT_DOCS {
        let legacy_path = agents_dir.join(file);
        if legacy_path.exists() {
            let _ = std::fs::remove_file(&legacy_path);
        }
    }

    let mut relations_map = HashMap::new();
    for col in &collections {
        let rels = crate::core::db::get_table_relations(pool, &col.name)
            .await
            .unwrap_or_default();
        relations_map.insert(col.name.clone(), rels);
    }

    std::fs::write(skill_dir.join("SKILL.md"), generate_agents_index_md(&roles))?;
    std::fs::write(skill_dir.join("roles.md"), generate_roles_md(&roles))?;
    std::fs::write(
        skill_dir.join("tables.md"),
        generate_tables_md(&collections, &relations_map),
    )?;
    std::fs::write(skill_dir.join("api-list.md"), generate_api_list_md(&collections))?;
    std::fs::write(skill_dir.join("auth-api.md"), generate_auth_api_md(&collections))?;
    std::fs::write(skill_dir.join("migrations.md"), generate_migrations_md())?;
    std::fs::write(skill_dir.join("js-examples.md"), generate_js_examples_md())?;
    std::fs::write(skill_dir.join("js-sdk.md"), generate_js_sdk_md())?;
    std::fs::write(
        skill_dir.join("security-and-performance.md"),
        generate_security_perf_md(),
    )?;
    std::fs::write(
        skill_dir.join("reverse-proxy.md"),
        generate_reverse_proxy_md(),
    )?;
    Ok(())
}

// ============================================================================
// EMBEDDED JS EXECUTION ENGINE (boa_engine)
// ============================================================================

fn json_params_to_vals(v: Value) -> Vec<Val> {
    let arr = match v {
        Value::Array(a) => a,
        Value::Null => return Vec::new(),
        other => vec![other],
    };
    arr.into_iter()
        .map(|item| match item {
            Value::Null => Val::Null,
            Value::Bool(b) => Val::Bool(b),
            Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    Val::Int(i)
                } else if let Some(f) = n.as_f64() {
                    Val::Float(f)
                } else {
                    Val::Str(n.to_string())
                }
            }
            Value::String(s) => Val::Str(s),
            other => Val::Str(other.to_string()),
        })
        .collect()
}

fn preprocess_js_module(code: &str) -> String {
    let mut out = String::with_capacity(code.len() + 64);
    for line in code.lines() {
        let trimmed = line.trim_start();
        let indent = &line[..line.len() - trimmed.len()];
        if let Some(rest) = trimmed.strip_prefix("export default async function ") {
            let fn_rest = rest.trim_start();
            if fn_rest.starts_with('(') {
                out.push_str(indent);
                out.push_str("function __padi_handler");
                out.push_str(fn_rest);
            } else if let Some(paren_idx) = fn_rest.find('(') {
                out.push_str(indent);
                out.push_str("function __padi_handler");
                out.push_str(&fn_rest[paren_idx..]);
            } else {
                out.push_str(line);
            }
        } else if let Some(rest) = trimmed.strip_prefix("export default function ") {
            let fn_rest = rest.trim_start();
            if fn_rest.starts_with('(') {
                out.push_str(indent);
                out.push_str("function __padi_handler");
                out.push_str(fn_rest);
            } else if let Some(paren_idx) = fn_rest.find('(') {
                out.push_str(indent);
                out.push_str("function __padi_handler");
                out.push_str(&fn_rest[paren_idx..]);
            } else {
                out.push_str(line);
            }
        } else if let Some(rest) = trimmed.strip_prefix("export default ") {
            out.push_str(indent);
            out.push_str("const __padi_handler = ");
            out.push_str(rest);
        } else if let Some(rest) = trimmed.strip_prefix("export const ") {
            out.push_str(indent);
            out.push_str("const ");
            out.push_str(rest);
        } else if let Some(rest) = trimmed.strip_prefix("export let ") {
            out.push_str(indent);
            out.push_str("let ");
            out.push_str(rest);
        } else if let Some(rest) = trimmed.strip_prefix("export function ") {
            out.push_str(indent);
            out.push_str("function ");
            out.push_str(rest);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

fn throw_js<'js>(ctx: &Ctx<'js>, msg: impl AsRef<str>) -> rquickjs::Error {
    Exception::throw_message(ctx, msg.as_ref())
}

fn format_caught(err: CaughtError<'_>) -> anyhow::Error {
    match err {
        CaughtError::Exception(exc) => {
            let msg = exc.message().unwrap_or_else(|| "JS Exception".to_string());
            if let Some(stack) = exc.stack() {
                if !stack.is_empty() {
                    return anyhow!("{} ({})", msg, stack.trim());
                }
            }
            anyhow!("{}", msg)
        }
        CaughtError::Value(val) => anyhow!("JS thrown value: {:?}", val),
        CaughtError::Error(e) => anyhow!("JS error: {}", e),
    }
}

const MAX_FUNCTION_LOGS: usize = 200;
const MAX_FUNCTION_LOG_BYTES: usize = 64 * 1024;
const MAX_FUNCTION_RESPONSE_BYTES: usize = 10 * 1024 * 1024;
static HANDLER_GENERATION: AtomicU64 = AtomicU64::new(0);

struct InvocationState {
    pool: DbPool,
    handle: Handle,
    realtime: Option<RealtimeHub>,
    pending_realtime_events: Vec<RealtimeMessage>,
    tx: Option<DbTx<'static>>,
    logs: Vec<String>,
    logs_bytes: usize,
    #[allow(dead_code)]
    deadline: Instant,
    resp_status: u16,
    resp_headers_json: String,
    resp_body_json: String,
}

impl InvocationState {
    fn emit_realtime_event(
        &mut self,
        col: &Collection,
        action: &str,
        record: Value,
        realtime_override: Option<bool>,
    ) {
        let should_emit = realtime_override.unwrap_or(col.realtime);
        if !should_emit || self.realtime.is_none() {
            return;
        }
        let msg = RealtimeMessage::new(action, &col.name, record);
        if self.tx.is_some() {
            self.pending_realtime_events.push(msg);
        } else if let Some(ref hub) = self.realtime {
            hub.broadcast(msg);
        }
    }
}

struct WorkerJob {
    cache_key: String,
    mtime_nanos: u128,
    size_bytes: u64,
    preprocessed_code: String,
    timeout_ms: u64,
    pool: DbPool,
    handle: Handle,
    realtime: Option<RealtimeHub>,
    query_log: Option<Arc<std::sync::Mutex<Vec<crate::core::db::QueryLog>>>>,
    req: FunctionRequest,
    auth: Option<FunctionAuth>,
    reply: tokio::sync::oneshot::Sender<Result<FunctionRawResult>>,
}

const MAX_JS_QUEUED_JOBS: usize = 256;

struct SharedJobQueue {
    queue: std::sync::Mutex<std::collections::VecDeque<WorkerJob>>,
    cvar: std::sync::Condvar,
}

impl SharedJobQueue {
    fn new() -> Self {
        Self {
            queue: std::sync::Mutex::new(std::collections::VecDeque::with_capacity(64)),
            cvar: std::sync::Condvar::new(),
        }
    }

    fn push(&self, job: WorkerJob) -> Result<()> {
        let mut q = self
            .queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if q.len() >= MAX_JS_QUEUED_JOBS {
            return Err(anyhow!("JS worker pool saturated (queue full)"));
        }
        q.push_back(job);
        drop(q);
        self.cvar.notify_one();
        Ok(())
    }

    fn pop(&self) -> WorkerJob {
        let mut q = self
            .queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        loop {
            if let Some(job) = q.pop_front() {
                return job;
            }
            q = self
                .cvar
                .wait(q)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
    }
}

struct JsWorkerPool {
    queue: Arc<SharedJobQueue>,
}

impl JsWorkerPool {
    fn dispatch(&self, job: WorkerJob) -> Result<()> {
        self.queue.push(job)
    }
}

static JS_WORKER_POOL: LazyLock<JsWorkerPool> = LazyLock::new(|| {
    let workers = std::thread::available_parallelism()
        .map(|n| n.get().clamp(4, 16))
        .unwrap_or(8);

    let queue = Arc::new(SharedJobQueue::new());
    for idx in 0..workers {
        let q = queue.clone();
        std::thread::Builder::new()
            .name(format!("padi-js-worker-{}", idx))
            .spawn(move || run_js_worker_loop(q))
            .expect("Failed to spawn padi-js-worker thread");
    }

    JsWorkerPool { queue }
});

fn parse_expand_list(opts: &Map<String, Value>) -> Option<Vec<String>> {
    let val = opts.get("expand").or_else(|| opts.get("with"))?;
    let list: Vec<String> = match val {
        Value::String(s) => s
            .split(',')
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        Value::Array(arr) => arr
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
            .filter(|x| !x.is_empty())
            .collect(),
        _ => Vec::new(),
    };
    if list.is_empty() {
        None
    } else {
        Some(list)
    }
}

fn parse_fields_list(opts: &Map<String, Value>) -> Option<Vec<String>> {
    let val = opts.get("fields").or_else(|| opts.get("select"))?;
    let list: Vec<String> = match val {
        Value::String(s) => s
            .split(',')
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        Value::Array(arr) => arr
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
            .filter(|x| !x.is_empty())
            .collect(),
        _ => Vec::new(),
    };
    if list.is_empty() {
        None
    } else {
        Some(list)
    }
}

#[inline]
fn is_raw_mode(opts: &Map<String, Value>) -> bool {
    opts.get("raw").and_then(|v| v.as_bool()).unwrap_or(false)
}

fn resolve_collection_sync(
    handle: &Handle,
    pool: &DbPool,
    name: &str,
) -> std::result::Result<Collection, String> {
    handle
        .block_on(get_collection_by_name_or_id(pool, name))
        .map_err(|e| format!("Failed to load collection '{}': {}", name, e))?
        .ok_or_else(|| format!("Collection '{}' not found.", name))
}

fn init_worker_context(
    state_cell: Rc<RefCell<Option<InvocationState>>>,
) -> Result<(Runtime, Context, Arc<AtomicU64>)> {
    let rt = Runtime::new().map_err(|e| anyhow!("Failed to create QuickJS runtime: {}", e))?;
    rt.set_memory_limit(64 * 1024 * 1024);
    rt.set_max_stack_size(2 * 1024 * 1024);

    let deadline_ms = Arc::new(AtomicU64::new(u64::MAX));
    {
        let dl = deadline_ms.clone();
        rt.set_interrupt_handler(Some(Box::new(move || now_ms() > dl.load(Ordering::Relaxed))));
    }

    let context =
        Context::full(&rt).map_err(|e| anyhow!("Failed to create QuickJS context: {}", e))?;

    context.with(|ctx| -> Result<()> {
        let globals = ctx.globals();

        // __padi_db_query(sql, paramsJson)
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, sql: String, params_str: String| -> rquickjs::Result<String> {
                let params_val: Value = if params_str.is_empty() {
                    Value::Array(vec![])
                } else {
                    serde_json::from_str(&params_str)
                        .map_err(|e| throw_js(&ctx, format!("Invalid SQL params JSON: {}", e)))?
                };
                let vals = json_params_to_vals(params_val);

                let mut borrow = st.borrow_mut();
                let inv = borrow
                    .as_mut()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                let p = &inv.pool;
                let h = &inv.handle;
                let rows = h
                    .block_on(async {
                        if let Some(ref mut tx) = inv.tx {
                            tx.fetch_all(p, &sql, &vals).await
                        } else {
                            p.fetch_all(&sql, &vals).await
                        }
                    })
                    .map_err(|e| throw_js(&ctx, format!("DB query error: {}", e)))?;

                serde_json::to_string(&rows)
                    .map_err(|e| throw_js(&ctx, format!("Serialization error: {}", e)))
            })
            .map_err(|e| anyhow!("Failed to create __padi_db_query: {}", e))?;
            globals
                .set("__padi_db_query", f)
                .map_err(|e| anyhow!("Failed to register __padi_db_query: {}", e))?;
        }

        // __padi_db_query_one(sql, paramsJson)
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, sql: String, params_str: String| -> rquickjs::Result<String> {
                let params_val: Value = if params_str.is_empty() {
                    Value::Array(vec![])
                } else {
                    serde_json::from_str(&params_str)
                        .map_err(|e| throw_js(&ctx, format!("Invalid SQL params JSON: {}", e)))?
                };
                let vals = json_params_to_vals(params_val);

                let mut borrow = st.borrow_mut();
                let inv = borrow
                    .as_mut()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                let p = &inv.pool;
                let h = &inv.handle;
                let row = h
                    .block_on(async {
                        if let Some(ref mut tx) = inv.tx {
                            tx.fetch_optional(p, &sql, &vals).await
                        } else {
                            p.fetch_optional(&sql, &vals).await
                        }
                    })
                    .map_err(|e| throw_js(&ctx, format!("DB queryOne error: {}", e)))?;

                serde_json::to_string(&row)
                    .map_err(|e| throw_js(&ctx, format!("Serialization error: {}", e)))
            })
            .map_err(|e| anyhow!("Failed to create __padi_db_query_one: {}", e))?;
            globals
                .set("__padi_db_query_one", f)
                .map_err(|e| anyhow!("Failed to register __padi_db_query_one: {}", e))?;
        }

        // __padi_db_paginate(sql, paramsJson, optsJson)
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, sql: String, params_str: String, opts_str: String| -> rquickjs::Result<String> {
                let trimmed = sql.trim().trim_end_matches(';').trim();
                if !is_select_statement(trimmed) {
                    return Err(throw_js(&ctx, "db.paginate() only supports SELECT / WITH queries"));
                }
                let params_val: Value = if params_str.is_empty() {
                    Value::Array(vec![])
                } else {
                    serde_json::from_str(&params_str)
                        .map_err(|e| throw_js(&ctx, format!("Invalid SQL params JSON: {}", e)))?
                };
                let vals = json_params_to_vals(params_val);

                let opts_val: Value = if opts_str.is_empty() {
                    json!({})
                } else {
                    serde_json::from_str(&opts_str)
                        .map_err(|e| throw_js(&ctx, format!("Invalid paginate options JSON: {}", e)))?
                };
                let page = opts_val
                    .get("page")
                    .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())))
                    .unwrap_or(1)
                    .max(1);
                let per_page = opts_val
                    .get("perPage")
                    .or_else(|| opts_val.get("per_page"))
                    .and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())))
                    .unwrap_or(30)
                    .clamp(1, 500);
                let offset = (page - 1) * per_page;

                let base_sql = strip_trailing_limit_offset(trimmed);
                let count_sql = format!("SELECT COUNT(*) AS _padi_cnt FROM ({}) AS _padi_sub", base_sql);
                let data_sql = format!("{} LIMIT {} OFFSET {}", base_sql, per_page, offset);

                let mut borrow = st.borrow_mut();
                let inv = borrow
                    .as_mut()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                let p = &inv.pool;
                let h = &inv.handle;

                let (total_items, rows) = h
                    .block_on(async {
                        let cnt_row = if let Some(ref mut tx) = inv.tx {
                            tx.fetch_optional(p, &count_sql, &vals).await?
                        } else {
                            p.fetch_optional(&count_sql, &vals).await?
                        };
                        let total = cnt_row
                            .and_then(|r| r.get("_padi_cnt").cloned())
                            .and_then(|v| match v {
                                Value::Number(n) => n.as_i64(),
                                Value::String(s) => s.trim().parse::<i64>().ok(),
                                _ => None,
                            })
                            .unwrap_or(0);
                        let items = if let Some(ref mut tx) = inv.tx {
                            tx.fetch_all(p, &data_sql, &vals).await?
                        } else {
                            p.fetch_all(&data_sql, &vals).await?
                        };
                        Ok::<(i64, Vec<Value>), anyhow::Error>((total, items))
                    })
                    .map_err(|e| throw_js(&ctx, format!("DB paginate error: {}", e)))?;

                let total_pages = if total_items <= 0 {
                    0
                } else {
                    (total_items + per_page - 1) / per_page
                };

                serde_json::to_string(&json!({
                    "page": page,
                    "perPage": per_page,
                    "totalItems": total_items,
                    "totalPages": total_pages,
                    "items": rows
                }))
                .map_err(|e| throw_js(&ctx, format!("Serialization error: {}", e)))
            })
            .map_err(|e| anyhow!("Failed to create __padi_db_paginate: {}", e))?;
            globals
                .set("__padi_db_paginate", f)
                .map_err(|e| anyhow!("Failed to register __padi_db_paginate: {}", e))?;
        }

        // __padi_db_execute(sql, paramsJson)
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, sql: String, params_str: String| -> rquickjs::Result<String> {
                let params_val: Value = if params_str.is_empty() {
                    Value::Array(vec![])
                } else {
                    serde_json::from_str(&params_str)
                        .map_err(|e| throw_js(&ctx, format!("Invalid SQL params JSON: {}", e)))?
                };
                let vals = json_params_to_vals(params_val);

                let mut borrow = st.borrow_mut();
                let inv = borrow
                    .as_mut()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                let p = &inv.pool;
                let h = &inv.handle;
                let (affected, last_id) = h
                    .block_on(async {
                        if let Some(ref mut tx) = inv.tx {
                            tx.execute(p, &sql, &vals).await
                        } else {
                            p.execute(&sql, &vals).await
                        }
                    })
                    .map_err(|e| throw_js(&ctx, format!("DB execute error: {}", e)))?;

                Ok(json!({
                    "rowsAffected": affected,
                    "lastInsertId": last_id,
                })
                .to_string())
            })
            .map_err(|e| anyhow!("Failed to create __padi_db_execute: {}", e))?;
            globals
                .set("__padi_db_execute", f)
                .map_err(|e| anyhow!("Failed to register __padi_db_execute: {}", e))?;
        }

        // __padi_db_tx_begin()
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>| -> rquickjs::Result<()> {
                let mut borrow = st.borrow_mut();
                let inv = borrow
                    .as_mut()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                if inv.tx.is_some() {
                    return Err(throw_js(&ctx, "Nested transactions are not supported."));
                }
                let tx = inv
                    .handle
                    .block_on(inv.pool.begin())
                    .map_err(|e| throw_js(&ctx, format!("Failed to begin transaction: {}", e)))?;
                inv.tx = Some(tx);
                inv.pending_realtime_events.clear();
                Ok(())
            })
            .map_err(|e| anyhow!("Failed to create __padi_db_tx_begin: {}", e))?;
            globals
                .set("__padi_db_tx_begin", f)
                .map_err(|e| anyhow!("Failed to register __padi_db_tx_begin: {}", e))?;
        }

        // __padi_db_tx_commit()
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>| -> rquickjs::Result<()> {
                let mut borrow = st.borrow_mut();
                let inv = borrow
                    .as_mut()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                let tx = inv
                    .tx
                    .take()
                    .ok_or_else(|| throw_js(&ctx, "No active transaction to commit."))?;
                if let Err(e) = inv.handle.block_on(tx.commit()) {
                    inv.pending_realtime_events.clear();
                    return Err(throw_js(&ctx, format!("Transaction commit failed: {}", e)));
                }
                let events = std::mem::take(&mut inv.pending_realtime_events);
                if let Some(ref hub) = inv.realtime {
                    for ev in events {
                        hub.broadcast(ev);
                    }
                }
                Ok(())
            })
            .map_err(|e| anyhow!("Failed to create __padi_db_tx_commit: {}", e))?;
            globals
                .set("__padi_db_tx_commit", f)
                .map_err(|e| anyhow!("Failed to register __padi_db_tx_commit: {}", e))?;
        }

        // __padi_db_tx_rollback()
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move || -> rquickjs::Result<()> {
                let mut borrow = st.borrow_mut();
                if let Some(inv) = borrow.as_mut() {
                    if let Some(tx) = inv.tx.take() {
                        let _ = inv.handle.block_on(tx.rollback());
                    }
                    inv.pending_realtime_events.clear();
                }
                Ok(())
            })
            .map_err(|e| anyhow!("Failed to create __padi_db_tx_rollback: {}", e))?;
            globals
                .set("__padi_db_tx_rollback", f)
                .map_err(|e| anyhow!("Failed to register __padi_db_tx_rollback: {}", e))?;
        }

        // __padi_ar_list(collection, optsJson)
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, col_name: String, opts_str: String| -> rquickjs::Result<String> {
                let opts_val: Value = if opts_str.is_empty() {
                    json!({})
                } else {
                    serde_json::from_str(&opts_str)
                        .map_err(|e| throw_js(&ctx, format!("Invalid list options JSON: {}", e)))?
                };
                let opts = opts_val.as_object().cloned().unwrap_or_default();

                let page = opts.get("page").and_then(|v| v.as_i64()).unwrap_or(1);
                let per_page = opts
                    .get("perPage")
                    .or_else(|| opts.get("per_page"))
                    .or_else(|| opts.get("limit"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(30);
                let sort = opts
                    .get("sort")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty());
                let filter = opts
                    .get("filter")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty());
                let skip_total = opts
                    .get("skipTotal")
                    .or_else(|| opts.get("skip_total"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let expand_vec = parse_expand_list(&opts);

                let borrow = st.borrow();
                let inv = borrow
                    .as_ref()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                let col = resolve_collection_sync(&inv.handle, &inv.pool, &col_name)
                    .map_err(|m| throw_js(&ctx, m))?;
                let with_vec = resolve_resource_relations(
                    col.effective_resource_relations(Some("list")),
                    expand_vec,
                );
                let with_refs: Option<Vec<&str>> = with_vec
                    .as_ref()
                    .map(|v| v.iter().map(|s| s.as_str()).collect());
                let mut paginated = inv
                    .handle
                    .block_on(list_records_with_options(
                        &inv.pool,
                        &col,
                        page,
                        per_page,
                        sort,
                        filter,
                        with_refs.as_deref(),
                        None,
                        skip_total,
                    ))
                    .map_err(|e| throw_js(&ctx, format!("Active Record list error: {}", e)))?;

                if !is_raw_mode(&opts) {
                    let client_fields = parse_fields_list(&opts);
                    let mut fields_vec = resolve_resource_fields(
                        col.effective_resource_fields(Some("list")),
                        client_fields.as_deref(),
                    );
                    if client_fields.is_none() {
                        if let Some(ref mut fv) = fields_vec {
                            inv.handle.block_on(crate::api::records::append_active_relation_names(
                                &inv.pool,
                                &col,
                                with_refs.as_deref(),
                                fv,
                            ));
                        }
                    }
                    if let Some(ref fv) = fields_vec {
                        let f_refs: Vec<&str> = fv.iter().map(String::as_str).collect();
                        for rec in &mut paginated.items {
                            project_record_fields(rec, Some(&f_refs));
                        }
                    }
                }

                serde_json::to_string(&paginated)
                    .map_err(|e| throw_js(&ctx, format!("Serialization error: {}", e)))
            })
            .map_err(|e| anyhow!("Failed to create __padi_ar_list: {}", e))?;
            globals
                .set("__padi_ar_list", f)
                .map_err(|e| anyhow!("Failed to register __padi_ar_list: {}", e))?;
        }

        // __padi_ar_get_one(collection, id, optsJson)
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, col_name: String, id: String, opts_str: String| -> rquickjs::Result<String> {
                let opts_val: Value = if opts_str.is_empty() {
                    json!({})
                } else {
                    serde_json::from_str(&opts_str)
                        .map_err(|e| throw_js(&ctx, format!("Invalid getOne options JSON: {}", e)))?
                };
                let opts = opts_val.as_object().cloned().unwrap_or_default();
                let expand_vec = parse_expand_list(&opts);

                let mut borrow = st.borrow_mut();
                let inv = borrow
                    .as_mut()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                let p = &inv.pool;
                let h = &inv.handle;
                let col = resolve_collection_sync(h, p, &col_name).map_err(|m| throw_js(&ctx, m))?;
                let with_vec = resolve_resource_relations(
                    col.effective_resource_relations(Some("view")),
                    expand_vec,
                );
                let with_refs: Option<Vec<&str>> = with_vec
                    .as_ref()
                    .map(|v| v.iter().map(|s| s.as_str()).collect());
                let mut rec_opt = h
                    .block_on(async {
                        if let Some(ref mut tx) = inv.tx {
                            get_record_tx(tx, p, &col, &id).await
                        } else {
                            get_record_with(p, &col, &id, with_refs.as_deref()).await
                        }
                    })
                    .map_err(|e| throw_js(&ctx, format!("Active Record getOne error: {}", e)))?;

                if !is_raw_mode(&opts) {
                    if let Some(ref mut rec) = rec_opt {
                        let client_fields = parse_fields_list(&opts);
                        let mut fields_vec = resolve_resource_fields(
                            col.effective_resource_fields(Some("view")),
                            client_fields.as_deref(),
                        );
                        if client_fields.is_none() {
                            if let Some(ref mut fv) = fields_vec {
                                h.block_on(crate::api::records::append_active_relation_names(
                                    p,
                                    &col,
                                    with_refs.as_deref(),
                                    fv,
                                ));
                            }
                        }
                        if let Some(ref fv) = fields_vec {
                            let f_refs: Vec<&str> = fv.iter().map(String::as_str).collect();
                            project_record_fields(rec, Some(&f_refs));
                        }
                    }
                }

                serde_json::to_string(&rec_opt)
                    .map_err(|e| throw_js(&ctx, format!("Serialization error: {}", e)))
            })
            .map_err(|e| anyhow!("Failed to create __padi_ar_get_one: {}", e))?;
            globals
                .set("__padi_ar_get_one", f)
                .map_err(|e| anyhow!("Failed to register __padi_ar_get_one: {}", e))?;
        }

        // __padi_ar_create(collection, dataJson, optsJson)
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, col_name: String, data_str: String, opts_str: String| -> rquickjs::Result<String> {
                let opts_val: Value = if opts_str.is_empty() {
                    json!({})
                } else {
                    serde_json::from_str(&opts_str)
                        .map_err(|e| throw_js(&ctx, format!("Invalid create options JSON: {}", e)))?
                };
                let opts = opts_val.as_object().cloned().unwrap_or_default();
                let data_val: Value = if data_str.is_empty() {
                    json!({})
                } else {
                    serde_json::from_str(&data_str)
                        .map_err(|e| throw_js(&ctx, format!("Invalid create payload JSON: {}", e)))?
                };
                let payload = data_val
                    .as_object()
                    .cloned()
                    .ok_or_else(|| throw_js(&ctx, "Active Record create() expects a JSON object payload"))?;

                let mut borrow = st.borrow_mut();
                let inv = borrow
                    .as_mut()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                let p = &inv.pool;
                let h = &inv.handle;
                let col = resolve_collection_sync(h, p, &col_name).map_err(|m| throw_js(&ctx, m))?;
                let mut created = h
                    .block_on(async {
                        if let Some(ref mut tx) = inv.tx {
                            create_record_tx(tx, p, &col, payload).await
                        } else {
                            create_record(p, &col, payload).await
                        }
                    })
                    .map_err(|e| throw_js(&ctx, format!("Active Record create error: {}", e)))?;

                let rt_override = opts.get("realtime").and_then(|v| v.as_bool());
                inv.emit_realtime_event(
                    &col,
                    "create",
                    serde_json::to_value(&created).unwrap_or_default(),
                    rt_override,
                );

                if !is_raw_mode(&opts) {
                    let client_fields = parse_fields_list(&opts);
                    let mut fields_vec = resolve_resource_fields(
                        col.effective_resource_fields(Some("view")),
                        client_fields.as_deref(),
                    );
                    if client_fields.is_none() {
                        if let Some(ref mut fv) = fields_vec {
                            inv.handle.block_on(crate::api::records::append_active_relation_names(
                                &inv.pool,
                                &col,
                                None,
                                fv,
                            ));
                        }
                    }
                    if let Some(ref fv) = fields_vec {
                        let f_refs: Vec<&str> = fv.iter().map(String::as_str).collect();
                        project_record_fields(&mut created, Some(&f_refs));
                    }
                }

                serde_json::to_string(&created)
                    .map_err(|e| throw_js(&ctx, format!("Serialization error: {}", e)))
            })
            .map_err(|e| anyhow!("Failed to create __padi_ar_create: {}", e))?;
            globals
                .set("__padi_ar_create", f)
                .map_err(|e| anyhow!("Failed to register __padi_ar_create: {}", e))?;
        }

        // __padi_ar_update(collection, id, dataJson, optsJson)
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, col_name: String, id: String, data_str: String, opts_str: String| -> rquickjs::Result<String> {
                let opts_val: Value = if opts_str.is_empty() {
                    json!({})
                } else {
                    serde_json::from_str(&opts_str)
                        .map_err(|e| throw_js(&ctx, format!("Invalid update options JSON: {}", e)))?
                };
                let opts = opts_val.as_object().cloned().unwrap_or_default();
                let data_val: Value = if data_str.is_empty() {
                    json!({})
                } else {
                    serde_json::from_str(&data_str)
                        .map_err(|e| throw_js(&ctx, format!("Invalid update payload JSON: {}", e)))?
                };
                let payload = data_val
                    .as_object()
                    .cloned()
                    .ok_or_else(|| throw_js(&ctx, "Active Record update() expects a JSON object payload"))?;

                let mut borrow = st.borrow_mut();
                let inv = borrow
                    .as_mut()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                let p = &inv.pool;
                let h = &inv.handle;
                let col = resolve_collection_sync(h, p, &col_name).map_err(|m| throw_js(&ctx, m))?;
                let mut updated = h
                    .block_on(async {
                        if let Some(ref mut tx) = inv.tx {
                            update_record_tx(tx, p, &col, &id, payload).await
                        } else {
                            update_record(p, &col, &id, payload).await
                        }
                    })
                    .map_err(|e| throw_js(&ctx, format!("Active Record update error: {}", e)))?;

                let rt_override = opts.get("realtime").and_then(|v| v.as_bool());
                inv.emit_realtime_event(
                    &col,
                    "update",
                    serde_json::to_value(&updated).unwrap_or_default(),
                    rt_override,
                );

                if !is_raw_mode(&opts) {
                    let client_fields = parse_fields_list(&opts);
                    let mut fields_vec = resolve_resource_fields(
                        col.effective_resource_fields(Some("view")),
                        client_fields.as_deref(),
                    );
                    if client_fields.is_none() {
                        if let Some(ref mut fv) = fields_vec {
                            inv.handle.block_on(crate::api::records::append_active_relation_names(
                                &inv.pool,
                                &col,
                                None,
                                fv,
                            ));
                        }
                    }
                    if let Some(ref fv) = fields_vec {
                        let f_refs: Vec<&str> = fv.iter().map(String::as_str).collect();
                        project_record_fields(&mut updated, Some(&f_refs));
                    }
                }

                serde_json::to_string(&updated)
                    .map_err(|e| throw_js(&ctx, format!("Serialization error: {}", e)))
            })
            .map_err(|e| anyhow!("Failed to create __padi_ar_update: {}", e))?;
            globals
                .set("__padi_ar_update", f)
                .map_err(|e| anyhow!("Failed to register __padi_ar_update: {}", e))?;
        }

        // __padi_ar_delete(collection, id, optsJson)
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, col_name: String, id: String, opts_str: String| -> rquickjs::Result<String> {
                let opts_val: Value = if opts_str.is_empty() {
                    json!({})
                } else {
                    serde_json::from_str(&opts_str)
                        .map_err(|e| throw_js(&ctx, format!("Invalid delete options JSON: {}", e)))?
                };
                let opts = opts_val.as_object().cloned().unwrap_or_default();
                let rt_override = opts.get("realtime").and_then(|v| v.as_bool());

                let mut borrow = st.borrow_mut();
                let inv = borrow
                    .as_mut()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                let p = &inv.pool;
                let h = &inv.handle;
                let col = resolve_collection_sync(h, p, &col_name).map_err(|m| throw_js(&ctx, m))?;
                let deleted = h
                    .block_on(async {
                        if let Some(ref mut tx) = inv.tx {
                            delete_record_tx(tx, p, &col, &id).await
                        } else {
                            delete_record(p, &col, &id).await
                        }
                    })
                    .map_err(|e| throw_js(&ctx, format!("Active Record delete error: {}", e)))?;

                if deleted {
                    inv.emit_realtime_event(&col, "delete", json!({ "id": id }), rt_override);
                }

                Ok(json!({ "deleted": deleted, "id": id }).to_string())
            })
            .map_err(|e| anyhow!("Failed to create __padi_ar_delete: {}", e))?;
            globals
                .set("__padi_ar_delete", f)
                .map_err(|e| anyhow!("Failed to register __padi_ar_delete: {}", e))?;
        }

        // __padi_ar_count(collection, filterStr)
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, col_name: String, filter_str: String| -> rquickjs::Result<String> {
                let filter_opt = {
                    let t = filter_str.trim();
                    if t.is_empty() { None } else { Some(t) }
                };

                let borrow = st.borrow();
                let inv = borrow
                    .as_ref()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                let col = resolve_collection_sync(&inv.handle, &inv.pool, &col_name)
                    .map_err(|m| throw_js(&ctx, m))?;
                let total = inv
                    .handle
                    .block_on(count_records(&inv.pool, &col, filter_opt))
                    .map_err(|e| throw_js(&ctx, format!("Active Record count error: {}", e)))?;

                Ok(total.to_string())
            })
            .map_err(|e| anyhow!("Failed to create __padi_ar_count: {}", e))?;
            globals
                .set("__padi_ar_count", f)
                .map_err(|e| anyhow!("Failed to register __padi_ar_count: {}", e))?;
        }

        // __padi_http(method, url, optsJson)
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, method_str: String, raw_url: String, opts_str: String| -> rquickjs::Result<String> {
                let method_upper = method_str.to_uppercase();
                let opts: Value = if opts_str.is_empty() {
                    json!({})
                } else {
                    serde_json::from_str(&opts_str).unwrap_or_else(|_| json!({}))
                };

                let is_internal_call = raw_url.starts_with('/');
                let final_url = if raw_url.starts_with('/') {
                    let host = Env::get_or("APP_HOST", "127.0.0.1");
                    let port = Env::get_or("APP_PORT", "8085");
                    format!("http://{}:{}{}", host, port, raw_url)
                } else {
                    raw_url
                };

                if !is_internal_call {
                    if let Err(msg) = crate::core::net_guard::validate_outbound_url(&final_url) {
                        return Err(throw_js(&ctx, msg));
                    }
                }

                let method = match method_upper.as_str() {
                    "POST" => reqwest::Method::POST,
                    "PUT" => reqwest::Method::PUT,
                    "PATCH" => reqwest::Method::PATCH,
                    "DELETE" => reqwest::Method::DELETE,
                    "HEAD" => reqwest::Method::HEAD,
                    _ => reqwest::Method::GET,
                };

                let borrow = st.borrow();
                let inv = borrow
                    .as_ref()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;

                let resp_val = inv
                    .handle
                    .block_on(async {
                        let mut rb = FUNCTION_HTTP_CLIENT
                            .request(method, &final_url)
                            .header("User-Agent", "PadiBase-Functions/1.0");

                        let mut has_ct = false;
                        if let Some(hdrs) = opts.get("headers").and_then(|v| v.as_object()) {
                            for (k, v) in hdrs {
                                if k.eq_ignore_ascii_case("content-type") {
                                    has_ct = true;
                                }
                                if let Some(vs) = v.as_str() {
                                    rb = rb.header(k, vs);
                                }
                            }
                        }

                        if let Some(body) = opts.get("body") {
                            if !body.is_null() {
                                if let Some(s) = body.as_str() {
                                    rb = rb.body(s.to_string());
                                } else {
                                    if !has_ct {
                                        rb = rb.header("Content-Type", "application/json");
                                    }
                                    rb = rb.body(body.to_string());
                                }
                            }
                        }

                        let resp = rb.send().await?;
                        let status = resp.status().as_u16();
                        let ok = resp.status().is_success();
                        let mut resp_headers = Map::new();
                        for (k, v) in resp.headers() {
                            if let Ok(s) = v.to_str() {
                                resp_headers.insert(k.as_str().to_string(), Value::String(s.to_string()));
                            }
                        }
                        // Cap the response body so a huge download cannot exhaust host RAM.
                        const MAX_HTTP_BODY: usize = 5 * 1024 * 1024;
                        if resp.content_length().map(|l| l as usize > MAX_HTTP_BODY).unwrap_or(false) {
                            return Err(anyhow!("Response body too large (max {} bytes).", MAX_HTTP_BODY));
                        }
                        let mut resp = resp;
                        let mut buf: Vec<u8> = Vec::new();
                        while let Some(chunk) = resp.chunk().await? {
                            if buf.len() + chunk.len() > MAX_HTTP_BODY {
                                return Err(anyhow!("Response body too large (max {} bytes).", MAX_HTTP_BODY));
                            }
                            buf.extend_from_slice(&chunk);
                        }
                        let text = String::from_utf8_lossy(&buf).into_owned();
                        let parsed_body = serde_json::from_str::<Value>(&text)
                            .unwrap_or_else(|_| Value::String(text.clone()));

                        Ok::<Value, anyhow::Error>(json!({
                            "status": status,
                            "ok": ok,
                            "headers": resp_headers,
                            "body": parsed_body,
                            "text": text,
                        }))
                    })
                    .map_err(|e| throw_js(&ctx, format!("HTTP request failed: {}", e)))?;

                Ok(resp_val.to_string())
            })
            .map_err(|e| anyhow!("Failed to create __padi_http: {}", e))?;
            globals
                .set("__padi_http", f)
                .map_err(|e| anyhow!("Failed to register __padi_http: {}", e))?;
        }

        // __padi_cache_get(key) -> string ("" on miss)
        {
            let sc = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, key: String| -> rquickjs::Result<String> {
                let borrow = sc.borrow();
                let inv = borrow
                    .as_ref()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                let val = inv.handle.block_on(crate::core::cache::Cache::get(&key));
                Ok(val.unwrap_or_default())
            })
            .map_err(|e| anyhow!("Failed to create __padi_cache_get: {}", e))?;
            globals
                .set("__padi_cache_get", f)
                .map_err(|e| anyhow!("Failed to register __padi_cache_get: {}", e))?;
        }

        // __padi_cache_set(key, val_json, ttl_secs)
        {
            let sc = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, key: String, val_json: String, ttl_secs: i64| -> rquickjs::Result<()> {
                let borrow = sc.borrow();
                let inv = borrow
                    .as_ref()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                let ttl = ttl_secs.max(0) as u64;
                inv.handle
                    .block_on(crate::core::cache::Cache::set(&key, &val_json, ttl))
                    .map_err(|e| throw_js(&ctx, format!("Cache set error: {}", e)))?;
                Ok(())
            })
            .map_err(|e| anyhow!("Failed to create __padi_cache_set: {}", e))?;
            globals
                .set("__padi_cache_set", f)
                .map_err(|e| anyhow!("Failed to register __padi_cache_set: {}", e))?;
        }

        // __padi_cache_del(key)
        {
            let sc = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, key: String| -> rquickjs::Result<()> {
                let borrow = sc.borrow();
                let inv = borrow
                    .as_ref()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                inv.handle
                    .block_on(crate::core::cache::Cache::del(&key))
                    .map_err(|e| throw_js(&ctx, format!("Cache del error: {}", e)))?;
                Ok(())
            })
            .map_err(|e| anyhow!("Failed to create __padi_cache_del: {}", e))?;
            globals
                .set("__padi_cache_del", f)
                .map_err(|e| anyhow!("Failed to register __padi_cache_del: {}", e))?;
        }

        // __padi_cache_del_prefix(prefix) -> i64
        {
            let sc = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, prefix: String| -> rquickjs::Result<i64> {
                let borrow = sc.borrow();
                let inv = borrow
                    .as_ref()
                    .ok_or_else(|| throw_js(&ctx, "Missing invocation state"))?;
                let removed = inv
                    .handle
                    .block_on(crate::core::cache::Cache::del_prefix(&prefix))
                    .map_err(|e| throw_js(&ctx, format!("Cache delPrefix error: {}", e)))?;
                Ok(removed as i64)
            })
            .map_err(|e| anyhow!("Failed to create __padi_cache_del_prefix: {}", e))?;
            globals
                .set("__padi_cache_del_prefix", f)
                .map_err(|e| anyhow!("Failed to register __padi_cache_del_prefix: {}", e))?;
        }

        // __padi_cache_is_redis() -> bool
        {
            let f = Function::new(ctx.clone(), || -> rquickjs::Result<bool> {
                Ok(crate::core::cache::Cache::is_redis_enabled())
            })
            .map_err(|e| anyhow!("Failed to create __padi_cache_is_redis: {}", e))?;
            globals
                .set("__padi_cache_is_redis", f)
                .map_err(|e| anyhow!("Failed to register __padi_cache_is_redis: {}", e))?;
        }

        // __padi_hmac_sha256(secret, data)
        {
            let f = Function::new(ctx.clone(), |ctx: Ctx<'_>, secret: String, data: String| -> rquickjs::Result<String> {
                let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
                    .map_err(|e| throw_js(&ctx, format!("HMAC init error: {}", e)))?;
                mac.update(data.as_bytes());
                let digest = mac.finalize().into_bytes();
                Ok(hex::encode(digest))
            })
            .map_err(|e| anyhow!("Failed to create __padi_hmac_sha256: {}", e))?;
            globals
                .set("__padi_hmac_sha256", f)
                .map_err(|e| anyhow!("Failed to register __padi_hmac_sha256: {}", e))?;
        }

        // __padi_sha256(data)
        {
            let f = Function::new(ctx.clone(), |data: String| -> rquickjs::Result<String> {
                let mut hasher = Sha256::new();
                hasher.update(data.as_bytes());
                Ok(hex::encode(hasher.finalize()))
            })
            .map_err(|e| anyhow!("Failed to create __padi_sha256: {}", e))?;
            globals
                .set("__padi_sha256", f)
                .map_err(|e| anyhow!("Failed to register __padi_sha256: {}", e))?;
        }

        // __padi_uuid()
        {
            let f = Function::new(ctx.clone(), || -> rquickjs::Result<String> {
                Ok(Uuid::new_v4().to_string())
            })
            .map_err(|e| anyhow!("Failed to create __padi_uuid: {}", e))?;
            globals
                .set("__padi_uuid", f)
                .map_err(|e| anyhow!("Failed to register __padi_uuid: {}", e))?;
        }

        // __padi_env(key, fallback)
        {
            const SENSITIVE_ENV_KEYS: &[&str] = &[
                "JWT_SECRET",
                "DATABASE_URL",
                "DB_PASSWORD",
                "REDIS_URL",
                "SMTP_PASSWORD",
                "S3_SECRET_KEY",
                "S3_ACCESS_KEY",
                "ADMIN_PASSWORD",
            ];
            let f = Function::new(ctx.clone(), |key: String, fallback: String| -> rquickjs::Result<String> {
                let allow_sensitive = Env::get("FUNCTIONS_ALLOW_SENSITIVE_ENV")
                    .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "true" | "1" | "yes" | "on"))
                    .unwrap_or(false);
                if !allow_sensitive
                    && SENSITIVE_ENV_KEYS.iter().any(|s| key.trim().eq_ignore_ascii_case(s))
                {
                    return Ok(fallback);
                }
                Ok(Env::get(&key).unwrap_or(fallback))
            })
            .map_err(|e| anyhow!("Failed to create __padi_env: {}", e))?;
            globals
                .set("__padi_env", f)
                .map_err(|e| anyhow!("Failed to register __padi_env: {}", e))?;
        }

        // __padi_set_response(status, headersJson, bodyJson)
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |ctx: Ctx<'_>, status: i32, headers_json: String, body_json: String| -> rquickjs::Result<()> {
                if body_json.len() > MAX_FUNCTION_RESPONSE_BYTES {
                    return Err(throw_js(
                        &ctx,
                        "Function response exceeds maximum size limit (10 MiB)",
                    ));
                }
                let status_u16 = u16::try_from(status).unwrap_or(200);
                if let Some(inv) = st.borrow_mut().as_mut() {
                    inv.resp_status = status_u16;
                    inv.resp_headers_json = headers_json;
                    inv.resp_body_json = if body_json.is_empty() {
                        "null".to_string()
                    } else {
                        body_json
                    };
                }
                Ok(())
            })
            .map_err(|e| anyhow!("Failed to create __padi_set_response: {}", e))?;
            globals
                .set("__padi_set_response", f)
                .map_err(|e| anyhow!("Failed to register __padi_set_response: {}", e))?;
        }

        // __padi_log(msg)
        {
            let st = state_cell.clone();
            let f = Function::new(ctx.clone(), move |msg: String| -> rquickjs::Result<()> {
                if let Some(inv) = st.borrow_mut().as_mut() {
                    if inv.logs.len() >= MAX_FUNCTION_LOGS || inv.logs_bytes >= MAX_FUNCTION_LOG_BYTES {
                        return Ok(());
                    }
                    let remaining = MAX_FUNCTION_LOG_BYTES - inv.logs_bytes;
                    let limit = remaining.min(4096);
                    let entry = if msg.len() > limit {
                        let mut end = limit;
                        while end > 0 && !msg.is_char_boundary(end) {
                            end -= 1;
                        }
                        format!("{}...(truncated)", &msg[..end])
                    } else {
                        msg
                    };
                    inv.logs_bytes += entry.len();
                    inv.logs.push(entry);
                }
                Ok(())
            })
            .map_err(|e| anyhow!("Failed to create __padi_log: {}", e))?;
            globals
                .set("__padi_log", f)
                .map_err(|e| anyhow!("Failed to register __padi_log: {}", e))?;
        }

        let bootstrap = r#"
globalThis.__padi_handlers = Object.create(null);

globalThis.__padi_make_collection = function(name, baseOpts) {
  const colName = String(name || "");
  const defaults = baseOpts || {};
  function makeQuery(state) {
    const st = { ...defaults, ...state };
    return {
      where(filter) {
        const f = String(filter || "").trim();
        if (!f) return makeQuery(st);
        const combined = st.filter ? `(${st.filter}) && (${f})` : f;
        return makeQuery({ ...st, filter: combined });
      },
      sort(expr) { return makeQuery({ ...st, sort: String(expr || "") }); },
      orderBy(expr) { return makeQuery({ ...st, sort: String(expr || "") }); },
      expand(rel) { return makeQuery({ ...st, expand: rel }); },
      with(rel) { return makeQuery({ ...st, expand: rel }); },
      fields(cols) { return makeQuery({ ...st, fields: cols }); },
      select(cols) { return makeQuery({ ...st, fields: cols }); },
      raw(flag = true) { return makeQuery({ ...st, raw: Boolean(flag) }); },
      page(n) { return makeQuery({ ...st, page: Number(n) || 1 }); },
      perPage(n) { return makeQuery({ ...st, perPage: Number(n) || 30 }); },
      limit(n) { return makeQuery({ ...st, perPage: Number(n) || 30 }); },
      skipTotal(flag = true) { return makeQuery({ ...st, skipTotal: Boolean(flag) }); },
      list(overrideOpts) {
        const merged = { ...st, ...(overrideOpts || {}) };
        return JSON.parse(__padi_ar_list(colName, JSON.stringify(merged)));
      },
      get(overrideOpts) {
        return this.list(overrideOpts);
      },
      first(overrideOpts) {
        const res = this.list({ ...(overrideOpts || {}), page: 1, perPage: 1 });
        return Array.isArray(res.items) && res.items.length > 0 ? res.items[0] : null;
      },
      count() {
        return Number(__padi_ar_count(colName, st.filter || ""));
      },
    };
  }

  return {
    list(opts) { return makeQuery({}).list(opts); },
    getOne(id, opts) { return JSON.parse(__padi_ar_get_one(colName, String(id), JSON.stringify({ ...defaults, ...(opts || {}) }))); },
    findById(id, opts) { return this.getOne(id, opts); },
    first(filterOrOpts, opts) {
      const base = typeof filterOrOpts === "string"
        ? { filter: filterOrOpts }
        : (filterOrOpts || {});
      return makeQuery(base).first(opts);
    },
    create(data, opts) { return JSON.parse(__padi_ar_create(colName, JSON.stringify(data || {}), JSON.stringify({ ...defaults, ...(opts || {}) }))); },
    update(id, data, opts) { return JSON.parse(__padi_ar_update(colName, String(id), JSON.stringify(data || {}), JSON.stringify({ ...defaults, ...(opts || {}) }))); },
    save(data, opts) {
      const d = data || {};
      if (d.id !== undefined && d.id !== null && String(d.id).trim() !== "") {
        return this.update(d.id, d, opts);
      }
      return this.create(d, opts);
    },
    delete(id, opts) { return JSON.parse(__padi_ar_delete(colName, String(id), JSON.stringify({ ...defaults, ...(opts || {}) }))); },
    remove(id, opts) { return this.delete(id, opts); },
    count(filter) { return Number(__padi_ar_count(colName, filter ? String(filter) : "")); },
    where(filter) { return makeQuery({}).where(filter); },
    sort(expr) { return makeQuery({}).sort(expr); },
    orderBy(expr) { return makeQuery({}).orderBy(expr); },
    expand(rel) { return makeQuery({}).expand(rel); },
    with(rel) { return makeQuery({}).with(rel); },
    fields(cols) { return makeQuery({}).fields(cols); },
    select(cols) { return makeQuery({}).select(cols); },
    raw(flag = true) { return globalThis.__padi_make_collection(colName, { ...defaults, raw: Boolean(flag) }); },
    realtime(flag = true) { return globalThis.__padi_make_collection(colName, { ...defaults, realtime: Boolean(flag) }); },
    page(n) { return makeQuery({}).page(n); },
    perPage(n) { return makeQuery({}).perPage(n); },
    limit(n) { return makeQuery({}).limit(n); },
  };
};

globalThis.__padi_db_reader = {
  query(sql, params) {
    return JSON.parse(__padi_db_query(String(sql), JSON.stringify(params || [])));
  },
  queryOne(sql, params) {
    return JSON.parse(__padi_db_query_one(String(sql), JSON.stringify(params || [])));
  },
  paginate(sql, params, opts) {
    return JSON.parse(__padi_db_paginate(String(sql), JSON.stringify(params || []), JSON.stringify(opts || {})));
  },
  execute(sql, params) {
    return JSON.parse(__padi_db_execute(String(sql), JSON.stringify(params || [])));
  },
  table: globalThis.__padi_make_collection,
};

globalThis.__padi_db = {
  query: globalThis.__padi_db_reader.query,
  queryOne: globalThis.__padi_db_reader.queryOne,
  paginate: globalThis.__padi_db_reader.paginate,
  execute: globalThis.__padi_db_reader.execute,
  table: globalThis.__padi_make_collection,
  transaction(fn) {
    __padi_db_tx_begin();
    try {
      const res = fn(globalThis.__padi_db_reader);
      __padi_db_tx_commit();
      return res;
    } catch (err) {
      __padi_db_tx_rollback();
      throw err;
    }
  },
};

globalThis.__padi_http_api = {
  request(method, url, options) {
    return JSON.parse(__padi_http(String(method || "GET"), String(url || ""), JSON.stringify(options || {})));
  },
  get(url, options) { return this.request("GET", url, options); },
  post(url, options) { return this.request("POST", url, options); },
  put(url, options) { return this.request("PUT", url, options); },
  patch(url, options) { return this.request("PATCH", url, options); },
  delete(url, options) { return this.request("DELETE", url, options); },
};

globalThis.__padi_crypto_api = {
  hmacSha256(secret, data) { return __padi_hmac_sha256(String(secret), String(data)); },
  sha256(data) { return __padi_sha256(String(data)); },
  uuid() { return __padi_uuid(); },
};

globalThis.__padi_cache_api = {
  get(key) {
    const raw = __padi_cache_get(String(key));
    return raw === "" ? null : JSON.parse(raw);
  },
  set(key, value, ttlSeconds = 60) {
    __padi_cache_set(String(key), JSON.stringify(value === undefined ? null : value), Number(ttlSeconds) || 0);
  },
  del(key) {
    __padi_cache_del(String(key));
  },
  delPrefix(prefix) {
    return Number(__padi_cache_del_prefix(String(prefix)));
  },
  remember(key, ttlSeconds, fn) {
    const cached = this.get(key);
    if (cached !== null && cached !== undefined) {
      return cached;
    }
    const fresh = fn();
    if (fresh !== undefined) {
      this.set(key, fresh, ttlSeconds);
    }
    return fresh;
  },
  isRedis() {
    return Boolean(__padi_cache_is_redis());
  },
};

function __padi_log_impl(...args) {
  const formatted = args.map((a) => (typeof a === "object" && a !== null ? JSON.stringify(a) : String(a))).join(" ");
  __padi_log(formatted);
}

globalThis.console = {
  log: (...args) => __padi_log_impl(...args),
  warn: (...args) => __padi_log_impl("[WARN]", ...args),
  error: (...args) => __padi_log_impl("[ERROR]", ...args),
};

globalThis.__padi_make_ctx = function(authObj) {
  return {
    auth: authObj,
    db: globalThis.__padi_db,
    http: globalThis.__padi_http_api,
    crypto: globalThis.__padi_crypto_api,
    cache: globalThis.__padi_cache_api,
    table: globalThis.__padi_make_collection,
    env(key, fallback) {
      return __padi_env(String(key), fallback === undefined ? "" : String(fallback));
    },
    log: __padi_log_impl,
    json(data, status = 200, headers = {}) {
      return { __padi_response: true, status: Number(status) || 200, headers: headers || {}, body: data };
    },
    error(message, status = 400) {
      return { __padi_response: true, status: Number(status) || 400, headers: {}, body: { code: Number(status) || 400, message: String(message) } };
    },
  };
};

globalThis.__padi_invoke = function(cacheKey, reqJson, authJson) {
  const fn = globalThis.__padi_handlers[cacheKey];
  if (typeof fn !== "function") {
    throw new Error("Function handler not compiled for key: " + cacheKey);
  }
  const req = JSON.parse(reqJson);
  const auth = JSON.parse(authJson);
  const ctx = globalThis.__padi_make_ctx(auth);
  const res = fn(req, ctx);
  if (res && typeof res === "object" && res.__padi_response === true) {
    const hdrs = res.headers && Object.keys(res.headers).length > 0 ? JSON.stringify(res.headers) : "";
    const bodyStr = res.body === undefined ? "null" : JSON.stringify(res.body);
    __padi_set_response(Number(res.status) || 200, hdrs, bodyStr);
    return;
  }
  const bodyStr = res === undefined ? "null" : JSON.stringify(res);
  __padi_set_response(200, "", bodyStr);
};
"#;

        ctx.eval::<(), _>(bootstrap)
            .catch(&ctx)
            .map_err(format_caught)?;
        Ok(())
    })?;

    Ok((rt, context, deadline_ms))
}

fn run_js_worker_loop(queue: Arc<SharedJobQueue>) {
    let state_cell: Rc<RefCell<Option<InvocationState>>> = Rc::new(RefCell::new(None));
    let (rt, context, deadline_ms) = match init_worker_context(state_cell.clone()) {
        Ok(triple) => triple,
        Err(e) => {
            tracing::error!("JS worker initialization failed: {}", e);
            return;
        }
    };
    let mut compiled_versions: HashMap<String, (u128, u64)> = HashMap::new();
    let mut local_gen: u64 = HANDLER_GENERATION.load(Ordering::Relaxed);

    loop {
        let job = queue.pop();
        if job.reply.is_closed() {
            continue;
        }
        let current_gen = HANDLER_GENERATION.load(Ordering::Relaxed);
        if current_gen != local_gen {
            compiled_versions.clear();
            let _ = context.with(|ctx| {
                ctx.eval::<(), _>("globalThis.__padi_handlers = Object.create(null);")
            });
            rt.run_gc();
            local_gen = current_gen;
        }
        let start = Instant::now();
        let version = (job.mtime_nanos, job.size_bytes);
        let timeout_ms = job.timeout_ms.clamp(100, 60_000);

        let cache_key = job.cache_key;
        let preprocessed_code = job.preprocessed_code;
        let req = job.req;
        let auth = job.auth;
        let pool = job.pool;
        let handle = job.handle;
        let realtime = job.realtime;
        let query_log = job.query_log;
        let reply = job.reply;

        let needs_compile = compiled_versions.get(&cache_key) != Some(&version);
        let compile_script = if needs_compile {
            let key_json =
                serde_json::to_string(&cache_key).unwrap_or_else(|_| "\"\"".to_string());
            Some(format!(
                r#"
globalThis.__padi_handlers[{key_json}] = (() => {{
{user_code}
  const fn = typeof __padi_handler === "function"
    ? __padi_handler
    : (typeof handler === "function" ? handler : null);
  if (!fn) {{
    throw new Error("Function must export a default handler: export default function handler(req, ctx) {{ ... }}");
  }}
  return fn;
}})();
"#,
                key_json = key_json,
                user_code = preprocessed_code
            ))
        } else {
            None
        };

        let req_json = match serde_json::to_string(&req) {
            Ok(s) => s,
            Err(e) => {
                let _ = reply.send(Err(anyhow!("Request serialization error: {}", e)));
                continue;
            }
        };
        let auth_json = match auth {
            None => "null".to_string(),
            Some(a) => match serde_json::to_string(&json!({
                "id": a.id,
                "email": a.email,
                "role": a.role,
                "isAdmin": a.is_admin,
            })) {
                Ok(s) => s,
                Err(e) => {
                    let _ = reply.send(Err(anyhow!("Auth serialization error: {}", e)));
                    continue;
                }
            },
        };

        let handle_for_cleanup = handle.clone();
        *state_cell.borrow_mut() = Some(InvocationState {
            pool,
            handle,
            realtime,
            pending_realtime_events: Vec::new(),
            tx: None,
            logs: Vec::new(),
            logs_bytes: 0,
            deadline: start + Duration::from_millis(timeout_ms),
            resp_status: 200,
            resp_headers_json: String::new(),
            resp_body_json: "null".to_string(),
        });

        deadline_ms.store(now_ms().saturating_add(timeout_ms), Ordering::Relaxed);
        let run_exec = || -> Result<()> {
            context.with(|ctx| {
                if let Some(ref script) = compile_script {
                    ctx.eval::<(), _>(script.as_str())
                        .catch(&ctx)
                        .map_err(|e| anyhow!("JS compile error: {}", format_caught(e)))?;
                }
                let invoke_fn: Function = ctx
                    .globals()
                    .get("__padi_invoke")
                    .map_err(|e| anyhow!("Missing __padi_invoke: {}", e))?;
                invoke_fn
                    .call::<_, ()>((cache_key.as_str(), req_json.as_str(), auth_json.as_str()))
                    .catch(&ctx)
                    .map_err(|e| anyhow!("JS execution error: {}", format_caught(e)))?;
                Ok(())
            })
        };
        let exec_res: Result<()> = if let Some(qlog) = query_log {
            crate::core::db::REQUEST_QUERIES.sync_scope(qlog, run_exec)
        } else {
            run_exec()
        };
        deadline_ms.store(u64::MAX, Ordering::Relaxed);

        if compile_script.is_some() && exec_res.is_ok() {
            compiled_versions.insert(cache_key, version);
        }

        let inv_after = state_cell.borrow_mut().take();
        let (logs, resp_status, resp_headers_json, resp_body_json) = if let Some(mut inv) = inv_after {
            if let Some(tx) = inv.tx.take() {
                let _ = handle_for_cleanup.block_on(tx.rollback());
            }
            inv.pending_realtime_events.clear();
            (inv.logs, inv.resp_status, inv.resp_headers_json, inv.resp_body_json)
        } else {
            (Vec::new(), 200, String::new(), "null".to_string())
        };

        let final_res = match exec_res {
            Err(e) => Err(e),
            Ok(()) => {
                let headers: HashMap<String, String> = if resp_headers_json.is_empty() {
                    HashMap::new()
                } else {
                    serde_json::from_str(&resp_headers_json).unwrap_or_default()
                };
                Ok(FunctionRawResult {
                    status: resp_status,
                    headers,
                    body_json: resp_body_json,
                    logs,
                    duration_ms: start.elapsed().as_millis() as u64,
                })
            }
        };

        let _ = reply.send(final_res);
    }
}

pub async fn execute_function_cached_raw(
    pool: &DbPool,
    clean: &str,
    file_path: &Path,
    cached: Arc<CachedSource>,
    req: FunctionRequest,
    auth: Option<FunctionAuth>,
) -> Result<FunctionRawResult> {
    execute_function_cached_raw_with_realtime(pool, None, clean, file_path, cached, req, auth).await
}

pub async fn execute_function_cached_raw_with_realtime(
    pool: &DbPool,
    realtime: Option<RealtimeHub>,
    clean: &str,
    file_path: &Path,
    cached: Arc<CachedSource>,
    req: FunctionRequest,
    auth: Option<FunctionAuth>,
) -> Result<FunctionRawResult> {
    let timeout_ms = cached.config.timeout_ms.clamp(100, 60_000);
    let (reply_tx, reply_rx) = tokio::sync::oneshot::channel();

    let job = WorkerJob {
        cache_key: file_path.to_string_lossy().into_owned(),
        mtime_nanos: cached.mtime_nanos,
        size_bytes: cached.size_bytes,
        preprocessed_code: cached.preprocessed_code.clone(),
        timeout_ms,
        pool: pool.clone(),
        handle: Handle::current(),
        realtime,
        query_log: crate::core::db::REQUEST_QUERIES.try_with(|c| c.clone()).ok(),
        req,
        auth,
        reply: reply_tx,
    };

    JS_WORKER_POOL.dispatch(job)?;

    match tokio::time::timeout(Duration::from_millis(timeout_ms), reply_rx).await {
        Ok(Ok(res)) => res,
        Ok(Err(_)) => Err(anyhow!("JS worker dropped response for '{}'", clean)),
        Err(_) => Err(anyhow!("Function '{}' timed out after {}ms", clean, timeout_ms)),
    }
}

pub async fn execute_function_cached(
    pool: &DbPool,
    clean: &str,
    file_path: &Path,
    cached: Arc<CachedSource>,
    req: FunctionRequest,
    auth: Option<FunctionAuth>,
) -> Result<FunctionExecResult> {
    execute_function_cached_with_realtime(pool, None, clean, file_path, cached, req, auth).await
}

pub async fn execute_function_cached_with_realtime(
    pool: &DbPool,
    realtime: Option<RealtimeHub>,
    clean: &str,
    file_path: &Path,
    cached: Arc<CachedSource>,
    req: FunctionRequest,
    auth: Option<FunctionAuth>,
) -> Result<FunctionExecResult> {
    let raw = execute_function_cached_raw_with_realtime(
        pool, realtime, clean, file_path, cached, req, auth,
    )
    .await?;
    let body: Value = serde_json::from_str(&raw.body_json)
        .map_err(|e| anyhow!("Invalid JSON returned by function: {}", e))?;
    Ok(FunctionExecResult {
        status: raw.status,
        headers: raw.headers,
        body,
        logs: raw.logs,
        duration_ms: raw.duration_ms,
    })
}

pub async fn execute_function(
    pool: &DbPool,
    functions_dir: &Path,
    name: &str,
    req: FunctionRequest,
    auth: Option<FunctionAuth>,
) -> Result<FunctionExecResult> {
    execute_function_with_realtime(pool, None, functions_dir, name, req, auth).await
}

pub async fn execute_function_with_realtime(
    pool: &DbPool,
    realtime: Option<RealtimeHub>,
    functions_dir: &Path,
    name: &str,
    req: FunctionRequest,
    auth: Option<FunctionAuth>,
) -> Result<FunctionExecResult> {
    let (clean, file_path, cached) = get_cached_function(functions_dir, name)?;
    execute_function_cached_with_realtime(pool, realtime, &clean, &file_path, cached, req, auth)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::init_db_with_url;

    #[tokio::test]
    async fn test_js_function_json_log_crypto_and_transaction() {
        let base_dir = std::env::temp_dir().join(format!("padi_fn_test_{}", Uuid::new_v4()));
        let data_dir = base_dir.join("data");
        std::fs::create_dir_all(&data_dir).unwrap();
        let fn_dir = base_dir.join("padi_functions");
        std::fs::create_dir_all(&fn_dir).unwrap();

        let pool = init_db_with_url(&data_dir, None).await.unwrap();
        pool.execute(
            "CREATE TABLE orders (id INTEGER PRIMARY KEY AUTOINCREMENT, total INTEGER)",
            &[],
        )
        .await
        .unwrap();
        pool.execute(
            "CREATE TABLE order_items (id INTEGER PRIMARY KEY AUTOINCREMENT, order_id INTEGER, qty INTEGER)",
            &[],
        )
        .await
        .unwrap();

        // 1. Test JSON + log + crypto + committed transaction
        let code = r#"
export const config = { methods: ["POST"], rule: "public" };
export default function handler(req, ctx) {
  ctx.log("processing", req.body.qty);
  const sig = ctx.crypto.hmacSha256("secret", "hello");
  const out = ctx.db.transaction((tx) => {
    const o = tx.execute("INSERT INTO orders (total) VALUES (?)", [req.body.qty * 100]);
    tx.execute("INSERT INTO order_items (order_id, qty) VALUES (?, ?)", [o.lastInsertId, req.body.qty]);
    return { orderId: o.lastInsertId };
  });
  return ctx.json({ orderId: out.orderId, sig }, 201);
}
"#;
        save_function_source(&fn_dir, "checkout", code).unwrap();

        let res = execute_function(
            &pool,
            &fn_dir,
            "checkout",
            FunctionRequest {
                method: "POST".to_string(),
                path: "/api/fn/checkout".to_string(),
                params: Map::new(),
                query: Map::new(),
                headers: Map::new(),
                body: json!({ "qty": 3 }),
            },
            None,
        )
        .await
        .unwrap();

        assert_eq!(res.status, 201);
        assert_eq!(res.logs, vec!["processing 3".to_string()]);
        assert_eq!(
            res.body.get("sig").and_then(|v| v.as_str()),
            Some("88aab3ede8d3adf94d26ab90d3bafd4a2083070c3bcce9c014ee04a443847c0b")
        );

        let orders = pool.fetch_all("SELECT * FROM orders", &[]).await.unwrap();
        assert_eq!(orders.len(), 1);
        let items = pool.fetch_all("SELECT * FROM order_items", &[]).await.unwrap();
        assert_eq!(items.len(), 1);

        // 2. Test transaction rollback on error
        let fail_code = r#"
export default function handler(req, ctx) {
  ctx.db.transaction((tx) => {
    tx.execute("INSERT INTO orders (total) VALUES (999)", []);
    throw new Error("force rollback");
  });
}
"#;
        save_function_source(&fn_dir, "fail_tx", fail_code).unwrap();
        let err = execute_function(
            &pool,
            &fn_dir,
            "fail_tx",
            FunctionRequest {
                method: "GET".to_string(),
                path: "/api/fn/fail_tx".to_string(),
                params: Map::new(),
                query: Map::new(),
                headers: Map::new(),
                body: Value::Null,
            },
            None,
        )
        .await;
        assert!(err.is_err());
        let orders_after = pool.fetch_all("SELECT * FROM orders", &[]).await.unwrap();
        assert_eq!(orders_after.len(), 1);

        let _ = std::fs::remove_dir_all(&base_dir);
    }

    #[tokio::test]
    async fn test_js_function_in_memory_cache_and_hot_reload() {
        let base_dir = std::env::temp_dir().join(format!("padi_fn_hot_{}", Uuid::new_v4()));
        let data_dir = base_dir.join("data");
        std::fs::create_dir_all(&data_dir).unwrap();
        let fn_dir = base_dir.join("padi_functions");
        std::fs::create_dir_all(&fn_dir).unwrap();

        let pool = init_db_with_url(&data_dir, None).await.unwrap();

        save_function_source(
            &fn_dir,
            "ver",
            r#"export default function handler(req, ctx) { return ctx.json({ version: 1 }); }"#,
        )
        .unwrap();

        let make_req = || FunctionRequest {
            method: "GET".to_string(),
            path: "/api/fn/ver".to_string(),
            params: Map::new(),
            query: Map::new(),
            headers: Map::new(),
            body: Value::Null,
        };

        let r1 = execute_function(&pool, &fn_dir, "ver", make_req(), None).await.unwrap();
        assert_eq!(r1.body.get("version").and_then(|v| v.as_i64()), Some(1));

        // Second call hits in-memory source & compiled handler cache
        let r2 = execute_function(&pool, &fn_dir, "ver", make_req(), None).await.unwrap();
        assert_eq!(r2.body.get("version").and_then(|v| v.as_i64()), Some(1));

        // Overwrite with v2 (different size & mtime) -> must hot-reload automatically
        save_function_source(
            &fn_dir,
            "ver",
            r#"export default function handler(req, ctx) { return ctx.json({ version: 2, reloaded: true }); }"#,
        )
        .unwrap();

        let r3 = execute_function(&pool, &fn_dir, "ver", make_req(), None).await.unwrap();
        assert_eq!(r3.body.get("version").and_then(|v| v.as_i64()), Some(2));
        assert_eq!(r3.body.get("reloaded").and_then(|v| v.as_bool()), Some(true));

        let _ = std::fs::remove_dir_all(&base_dir);
    }

    #[tokio::test]
    async fn test_js_function_active_record_crud_and_tx() {
        use crate::core::db::{create_or_update_collection_table, save_collection_metadata};
        use crate::core::schema::{CollectionType, SchemaField};

        let base_dir = std::env::temp_dir().join(format!("padi_fn_ar_{}", Uuid::new_v4()));
        let data_dir = base_dir.join("data");
        std::fs::create_dir_all(&data_dir).unwrap();
        let fn_dir = base_dir.join("padi_functions");
        std::fs::create_dir_all(&fn_dir).unwrap();

        let pool = init_db_with_url(&data_dir, None).await.unwrap();

        let mut col = Collection::new("customers".to_string(), CollectionType::Base);
        col.blameable = false;
        col.schema = vec![
            SchemaField {
                name: "name".to_string(),
                field_type: FieldType::Text,
                required: true,
                unique: false,
                options: Value::Null,
            },
            SchemaField {
                name: "phone".to_string(),
                field_type: FieldType::Text,
                required: false,
                unique: false,
                options: Value::Null,
            },
            SchemaField {
                name: "status".to_string(),
                field_type: FieldType::Text,
                required: false,
                unique: false,
                options: json!({ "default": "active" }),
            },
        ];
        create_or_update_collection_table(&pool, &col).await.unwrap();
        save_collection_metadata(&pool, &col).await.unwrap();

        let ar_code = r#"
export const config = { methods: ["POST"], rule: "public" };
export default function handler(req, ctx) {
  const customers = ctx.table("customers");
  const c1 = customers.create({ name: "Budi", phone: "08123" });
  const c2 = customers.save({ name: "Sari", phone: "08999", status: "vip" });
  const list = customers.where("status = 'vip'").sort("-id").page(1).perPage(10).list();
  const one = customers.getOne(c1.id);
  const updated = customers.update(c1.id, { phone: "08111" });
  const firstActive = customers.where("status = 'active'").first();
  const total = customers.count();
  const del = customers.delete(c2.id);
  const totalAfter = customers.count();
  return { c1, c2, list, one, updated, firstActive, total, del, totalAfter };
}
"#;
        save_function_source(&fn_dir, "ar_crud", ar_code).unwrap();

        let res = execute_function(
            &pool,
            &fn_dir,
            "ar_crud",
            FunctionRequest {
                method: "POST".to_string(),
                path: "/api/fn/ar_crud".to_string(),
                params: Map::new(),
                query: Map::new(),
                headers: Map::new(),
                body: Value::Null,
            },
            None,
        )
        .await
        .unwrap();

        assert_eq!(res.status, 200);
        assert_eq!(res.body["c1"]["name"], "Budi");
        assert_eq!(res.body["c1"]["status"], "active");
        assert_eq!(res.body["list"]["page"], 1);
        assert_eq!(res.body["list"]["perPage"], 10);
        assert_eq!(res.body["list"]["totalItems"], 1);
        assert_eq!(res.body["list"]["items"][0]["name"], "Sari");
        assert_eq!(res.body["one"]["name"], "Budi");
        assert_eq!(res.body["updated"]["phone"], "08111");
        assert_eq!(res.body["firstActive"]["name"], "Budi");
        assert_eq!(res.body["total"], 2);
        assert_eq!(res.body["del"]["deleted"], true);
        assert_eq!(res.body["totalAfter"], 1);

        // Rolled-back transaction with tx.table(...)
        let tx_fail_code = r#"
export default function handler(req, ctx) {
  ctx.db.transaction((tx) => {
    tx.table("customers").create({ name: "RollbackMe" });
    throw new Error("abort tx");
  });
}
"#;
        save_function_source(&fn_dir, "ar_tx_fail", tx_fail_code).unwrap();
        let tx_err = execute_function(
            &pool,
            &fn_dir,
            "ar_tx_fail",
            FunctionRequest {
                method: "GET".to_string(),
                path: "/api/fn/ar_tx_fail".to_string(),
                params: Map::new(),
                query: Map::new(),
                headers: Map::new(),
                body: Value::Null,
            },
            None,
        )
        .await;
        assert!(tx_err.is_err());

        let count_after_tx = count_records(&pool, &col, None).await.unwrap();
        assert_eq!(count_after_tx, 1);

        // Verify Resource field projection (list/view/create/update) + .raw() override
        let mut proj_col = Collection::new("items_proj".to_string(), CollectionType::Base);
        proj_col.blameable = false;
        proj_col.resource_fields = Some(vec!["id".to_string(), "name".to_string()]);
        proj_col.schema = vec![
            SchemaField {
                name: "name".to_string(),
                field_type: FieldType::Text,
                required: true,
                unique: false,
                options: Value::Null,
            },
            SchemaField {
                name: "buy_price".to_string(),
                field_type: FieldType::Number,
                required: false,
                unique: false,
                options: Value::Null,
            },
        ];
        create_or_update_collection_table(&pool, &proj_col).await.unwrap();
        save_collection_metadata(&pool, &proj_col).await.unwrap();

        let proj_code = r#"
export default function handler(req, ctx) {
  const items = ctx.table("items_proj");
  const created = items.create({ name: "Kopi", buy_price: 5000 });
  const listed = items.list();
  const one = items.getOne(created.id);
  const updated = items.update(created.id, { name: "Kopi Susu", buy_price: 7000 });
  const rawOne = items.raw().getOne(created.id);
  return { created, listed, one, updated, rawOne };
}
"#;
        save_function_source(&fn_dir, "ar_proj", proj_code).unwrap();
        let proj_res = execute_function(
            &pool,
            &fn_dir,
            "ar_proj",
            FunctionRequest {
                method: "GET".to_string(),
                path: "/api/fn/ar_proj".to_string(),
                params: Map::new(),
                query: Map::new(),
                headers: Map::new(),
                body: Value::Null,
            },
            None,
        )
        .await
        .unwrap();

        assert_eq!(proj_res.body["created"]["name"], "Kopi");
        assert!(proj_res.body["created"].get("buy_price").is_none());
        assert!(proj_res.body["listed"]["items"][0].get("buy_price").is_none());
        assert!(proj_res.body["one"].get("buy_price").is_none());
        assert_eq!(proj_res.body["updated"]["name"], "Kopi Susu");
        assert!(proj_res.body["updated"].get("buy_price").is_none());
        assert_eq!(proj_res.body["rawOne"]["buy_price"], 7000);

        let _ = std::fs::remove_dir_all(&base_dir);
    }

    #[test]
    fn test_rename_function() {
        let fn_dir = std::env::temp_dir().join(format!("padibase_fn_rename_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&fn_dir).unwrap();

        let code = "export default function handler(req, ctx) { return ctx.json({ ok: true }); }\n";
        save_function_source(&fn_dir, "alpha", code).unwrap();
        save_function_source(&fn_dir, "existing", code).unwrap();

        // Simple rename
        let meta = rename_function(&fn_dir, "alpha", "beta").unwrap();
        assert_eq!(meta.name, "beta");
        assert_eq!(meta.endpoint, "/api/fn/beta");
        assert!(!fn_dir.join("alpha.js").exists());
        assert!(fn_dir.join("beta.js").exists());

        // Rename into nested folder
        let meta_nested = rename_function(&fn_dir, "beta", "reports/daily").unwrap();
        assert_eq!(meta_nested.name, "reports/daily");
        assert!(!fn_dir.join("beta.js").exists());
        assert!(fn_dir.join("reports").join("daily.js").exists());

        // Rename out of nested folder and verify empty dir cleanup
        let meta_flat = rename_function(&fn_dir, "reports/daily", "summary").unwrap();
        assert_eq!(meta_flat.name, "summary");
        assert!(fn_dir.join("summary.js").exists());
        assert!(!fn_dir.join("reports").exists());

        // Conflict with existing function
        let conflict = rename_function(&fn_dir, "summary", "existing");
        assert!(conflict.is_err());

        // Missing source function
        let missing = rename_function(&fn_dir, "does_not_exist", "other");
        assert!(missing.is_err());

        let _ = std::fs::remove_dir_all(&fn_dir);
    }

    #[tokio::test]
    async fn test_js_function_active_record_realtime_and_tx() {
        use crate::core::db::{create_or_update_collection_table, save_collection_metadata};
        use crate::core::schema::{CollectionType, SchemaField};

        let base_dir = std::env::temp_dir().join(format!("padi_fn_rt_{}", Uuid::new_v4()));
        let data_dir = base_dir.join("data");
        std::fs::create_dir_all(&data_dir).unwrap();
        let fn_dir = base_dir.join("padi_functions");
        std::fs::create_dir_all(&fn_dir).unwrap();

        let pool = init_db_with_url(&data_dir, None).await.unwrap();
        let hub = RealtimeHub::new();
        let mut rx = hub.subscribe();

        let mut col_rt = Collection::new("orders".to_string(), CollectionType::Base);
        col_rt.blameable = false;
        col_rt.realtime = true;
        col_rt.schema = vec![SchemaField {
            name: "title".to_string(),
            field_type: FieldType::Text,
            required: true,
            unique: false,
            options: Value::Null,
        }];
        create_or_update_collection_table(&pool, &col_rt).await.unwrap();
        save_collection_metadata(&pool, &col_rt).await.unwrap();

        let mut col_off = Collection::new("audit_logs".to_string(), CollectionType::Base);
        col_off.blameable = false;
        col_off.realtime = false;
        col_off.schema = vec![SchemaField {
            name: "msg".to_string(),
            field_type: FieldType::Text,
            required: true,
            unique: false,
            options: Value::Null,
        }];
        create_or_update_collection_table(&pool, &col_off).await.unwrap();
        save_collection_metadata(&pool, &col_off).await.unwrap();

        let crud_code = r#"
export const config = { methods: ["POST"], rule: "public" };
export default function handler(req, ctx) {
  const orders = ctx.table("orders");
  const audit = ctx.table("audit_logs");
  audit.create({ msg: "silent" });
  const c = orders.create({ title: "Order 1" });
  const u = orders.update(c.id, { title: "Order 1 Updated" });
  const d = orders.delete(c.id);
  return { c, u, d };
}
"#;
        save_function_source(&fn_dir, "rt_crud", crud_code).unwrap();

        let res = execute_function_with_realtime(
            &pool,
            Some(hub.clone()),
            &fn_dir,
            "rt_crud",
            FunctionRequest {
                method: "POST".to_string(),
                path: "/api/fn/rt_crud".to_string(),
                params: Map::new(),
                query: Map::new(),
                headers: Map::new(),
                body: Value::Null,
            },
            None,
        )
        .await
        .unwrap();
        assert_eq!(res.status, 200);

        let ev1 = rx.try_recv().unwrap();
        assert_eq!(ev1.action, "create");
        assert_eq!(ev1.table, "orders");
        assert_eq!(ev1.record["title"], "Order 1");

        let ev2 = rx.try_recv().unwrap();
        assert_eq!(ev2.action, "update");
        assert_eq!(ev2.table, "orders");
        assert_eq!(ev2.record["title"], "Order 1 Updated");

        let ev3 = rx.try_recv().unwrap();
        assert_eq!(ev3.action, "delete");
        assert_eq!(ev3.table, "orders");
        assert_eq!(ev3.record["id"], res.body["c"]["id"]);

        assert!(rx.try_recv().is_err(), "audit_logs (realtime=false) should not broadcast");

        let tx_fail_code = r#"
export const config = { methods: ["POST"], rule: "public" };
export default function handler(req, ctx) {
  ctx.db.transaction(() => {
    ctx.table("orders").create({ title: "Rolled Back" });
    throw new Error("abort tx");
  });
}
"#;
        save_function_source(&fn_dir, "rt_tx_fail", tx_fail_code).unwrap();
        let err = execute_function_with_realtime(
            &pool,
            Some(hub.clone()),
            &fn_dir,
            "rt_tx_fail",
            FunctionRequest {
                method: "POST".to_string(),
                path: "/api/fn/rt_tx_fail".to_string(),
                params: Map::new(),
                query: Map::new(),
                headers: Map::new(),
                body: Value::Null,
            },
            None,
        )
        .await;
        assert!(err.is_err());
        assert!(rx.try_recv().is_err(), "rolled-back tx must not broadcast");

        let tx_ok_code = r#"
export const config = { methods: ["POST"], rule: "public" };
export default function handler(req, ctx) {
  return ctx.db.transaction(() => {
    const o = ctx.table("orders").create({ title: "Committed" });
    return o;
  });
}
"#;
        save_function_source(&fn_dir, "rt_tx_ok", tx_ok_code).unwrap();
        let ok = execute_function_with_realtime(
            &pool,
            Some(hub.clone()),
            &fn_dir,
            "rt_tx_ok",
            FunctionRequest {
                method: "POST".to_string(),
                path: "/api/fn/rt_tx_ok".to_string(),
                params: Map::new(),
                query: Map::new(),
                headers: Map::new(),
                body: Value::Null,
            },
            None,
        )
        .await
        .unwrap();
        assert_eq!(ok.body["title"], "Committed");

        let ev_tx = rx.try_recv().unwrap();
        assert_eq!(ev_tx.action, "create");
        assert_eq!(ev_tx.table, "orders");
        assert_eq!(ev_tx.record["title"], "Committed");
        assert!(rx.try_recv().is_err());

        let _ = std::fs::remove_dir_all(&base_dir);
    }

    #[test]
    fn test_parse_function_config_single_line_and_route() {
        let single_line = r#"export const config = { methods: ["GET", "POST"], rule: '@request.auth.id != ""', route: "/api/orders/:id", description: "Get or update order" };
export default function handler(req, ctx) { return ctx.json({ ok: true }); }"#;
        let cfg = parse_function_config(single_line);
        assert_eq!(cfg.methods, vec!["GET".to_string(), "POST".to_string()]);
        assert_eq!(cfg.rule, "@request.auth.id != \"\"");
        assert_eq!(cfg.route.as_deref(), Some("/api/orders/:id"));
        assert_eq!(cfg.description, "Get or update order");

        let directive_code = r#"// @methods PATCH
// @route /api/collections/orders/records
// @description Override orders list
export default function handler(req, ctx) { return {}; }"#;
        let cfg2 = parse_function_config(directive_code);
        assert_eq!(cfg2.methods, vec!["PATCH".to_string()]);
        assert_eq!(cfg2.route.as_deref(), Some("/api/collections/orders/records"));
        assert_eq!(cfg2.description, "Override orders list");
    }

    #[test]
    fn test_collection_route_aliases() {
        let aliases = collection_route_aliases("api/bank");
        assert!(aliases.contains(&"api/bank".to_string()));
        assert!(aliases.contains(&"bank".to_string()));
        assert!(aliases.contains(&"api/collections/bank/records".to_string()));
        assert!(aliases.contains(&"collections/bank/records".to_string()));
        assert!(aliases.contains(&"api/bank/records".to_string()));
    }

    #[test]
    fn test_match_override_function() {
        let fn_dir = std::env::temp_dir().join(format!("padi_fn_override_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&fn_dir).unwrap();

        save_function_source(
            &fn_dir,
            "orders_list",
            r#"export const config = { methods: ["GET"], rule: "public", route: "/api/collections/orders/records" };
export default function handler(req, ctx) { return []; }"#,
        )
        .unwrap();

        save_function_source(
            &fn_dir,
            "order_detail",
            r#"export const config = { methods: ["GET", "PATCH"], rule: "public", route: "/api/orders/:id" };
export default function handler(req, ctx) { return { id: req.params.id }; }"#,
        )
        .unwrap();

        refresh_override_routes(&fn_dir);

        // Exact & alias match
        let m1 = match_override_function("GET", "/api/collections/orders/records");
        assert!(m1.is_some());
        assert_eq!(m1.unwrap().0, "orders_list");

        let m1_alias = match_override_function("GET", "/api/orders");
        assert!(m1_alias.is_some());
        assert_eq!(m1_alias.unwrap().0, "orders_list");

        // Wrong HTTP method
        assert!(match_override_function("DELETE", "/api/orders/123").is_none());

        // Path parameter extraction
        let m2 = match_override_function("PATCH", "/api/orders/42").unwrap();
        assert_eq!(m2.0, "order_detail");
        assert_eq!(m2.2.get("id").map(String::as_str), Some("42"));

        // Core admin routes cannot be overridden
        assert!(match_override_function("GET", "/api/functions").is_none());
        assert!(match_override_function("GET", "/api/admins").is_none());

        let _ = std::fs::remove_dir_all(&fn_dir);
    }

    #[tokio::test]
    async fn test_js_function_db_paginate() {
        use crate::core::db::{create_or_update_collection_table, save_collection_metadata};
        use crate::core::schema::{CollectionType, SchemaField};

        let base_dir = std::env::temp_dir().join(format!("padi_fn_pag_{}", Uuid::new_v4()));
        let data_dir = base_dir.join("data");
        std::fs::create_dir_all(&data_dir).unwrap();
        let fn_dir = base_dir.join("padi_functions");
        std::fs::create_dir_all(&fn_dir).unwrap();

        let pool = init_db_with_url(&data_dir, None).await.unwrap();

        let mut col = Collection::new("items".to_string(), CollectionType::Base);
        col.blameable = false;
        col.schema = vec![SchemaField {
            name: "title".to_string(),
            field_type: FieldType::Text,
            required: true,
            unique: false,
            options: Value::Null,
        }];
        create_or_update_collection_table(&pool, &col).await.unwrap();
        save_collection_metadata(&pool, &col).await.unwrap();

        for idx in 1..=5 {
            pool.execute(
                "INSERT INTO items (id, title) VALUES (?, ?)",
                &[Val::from(format!("id_{}", idx)), Val::from(format!("Item {}", idx))],
            )
            .await
            .unwrap();
        }

        save_function_source(
            &fn_dir,
            "paginated_items",
            r#"
export const config = { methods: ["GET"], rule: "public" };
export default function handler(req, ctx) {
  return ctx.db.paginate(
    "SELECT id, title FROM items ORDER BY id ASC LIMIT 999",
    [],
    { page: Number(req.query.page || 2), perPage: Number(req.query.perPage || 2) }
  );
}
"#,
        )
        .unwrap();

        let mut q = Map::new();
        q.insert("page".to_string(), json!("2"));
        q.insert("perPage".to_string(), json!("2"));

        let res = execute_function(
            &pool,
            &fn_dir,
            "paginated_items",
            FunctionRequest {
                method: "GET".to_string(),
                path: "/api/fn/paginated_items".to_string(),
                params: Map::new(),
                query: q,
                headers: Map::new(),
                body: Value::Null,
            },
            None,
        )
        .await
        .unwrap();

        assert_eq!(res.status, 200);
        assert_eq!(res.body["page"], 2);
        assert_eq!(res.body["perPage"], 2);
        assert_eq!(res.body["totalItems"], 5);
        assert_eq!(res.body["totalPages"], 3);
        assert_eq!(res.body["items"].as_array().map(|a| a.len()), Some(2));
        assert_eq!(res.body["items"][0]["id"], "id_3");
        assert_eq!(res.body["items"][1]["id"], "id_4");

        let _ = std::fs::remove_dir_all(&base_dir);
    }
}
