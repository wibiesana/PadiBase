//! Multi-Database Engine for PadiBase (SQLite, MySQL, MariaDB, PostgreSQL)
//! Inspired by and compatible with Padi Rust Api Framework (`padi_core::database`).

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use sqlx::{
    mysql::MySqlPoolOptions,
    postgres::PgPoolOptions,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
    Column, Row, TypeInfo, ValueRef,
};
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::Path;
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, RwLock};
use std::time::Instant;
use tracing::info;

use super::env::Env;
use super::schema::{generate_id, Collection, CollectionType, FieldType, SchemaField};

static PROCESS_START: LazyLock<Instant> = LazyLock::new(Instant::now);

#[inline]
fn monotonic_ms() -> u64 {
    PROCESS_START.elapsed().as_millis() as u64
}

/// Tenant/Database Schema Cache - populated once at startup, served entirely from RAM.
#[derive(Default, Debug)]
pub struct SchemaCache {
    pub table_metadata: RwLock<HashMap<String, TableMetadata>>,
    pub relations: RwLock<HashMap<String, Vec<DetectedRelation>>>,
    pub tables: RwLock<HashMap<String, Collection>>,
    pub tables_list: RwLock<Option<Vec<Collection>>>,
    pub missing_tables: RwLock<std::collections::HashSet<String>>,
    pub last_health_ok_ms: AtomicU64,
    pub last_cleared_ms: AtomicU64,
    pub settings: RwLock<Option<serde_json::Value>>,
    pub cron_jobs: RwLock<Option<Vec<crate::core::cron::CronJob>>>,
}

/// Validate that a SQL identifier (table or column name) only contains safe alphanumeric/underscore characters.
#[inline]
pub fn is_safe_identifier(name: &str) -> bool {
    let trimmed = name.trim();
    !trimmed.is_empty()
        && trimmed.len() <= 128
        && trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Standalone fallback invalidation helpers (no-op as cache is tenant/pool isolated).
pub fn invalidate_schema_cache(_table_or_col_name: &str) {}
pub fn clear_all_schema_cache() {}

/// Supported database drivers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DbDriver {
    Sqlite,
    MySql,
    MariaDb,
    Postgres,
}

impl DbDriver {
    pub fn as_str(&self) -> &'static str {
        match self {
            DbDriver::Sqlite => "sqlite",
            DbDriver::MySql => "mysql",
            DbDriver::MariaDb => "mariadb",
            DbDriver::Postgres => "postgres",
        }
    }
}

/// Physical driver connection pool enum.
#[derive(Clone, Debug)]
pub enum DbDriverPool {
    Sqlite(sqlx::SqlitePool),
    MySql(sqlx::MySqlPool, DbDriver),
    Postgres(sqlx::PgPool),
}

/// Unified multi-database connection pool with isolated in-memory tenant schema cache.
#[derive(Clone, Debug)]
pub struct DbPool {
    pub driver_pool: DbDriverPool,
    pub cache: Arc<SchemaCache>,
}

/// A bindable SQL parameter value (compatible with `padi_core::database::Val`).
#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
}

impl From<&str> for Val {
    fn from(v: &str) -> Self {
        Val::Str(v.into())
    }
}
impl From<String> for Val {
    fn from(v: String) -> Self {
        Val::Str(v)
    }
}
impl From<&String> for Val {
    fn from(v: &String) -> Self {
        Val::Str(v.clone())
    }
}
impl From<i64> for Val {
    fn from(v: i64) -> Self {
        Val::Int(v)
    }
}
impl From<i32> for Val {
    fn from(v: i32) -> Self {
        Val::Int(v as i64)
    }
}
impl From<usize> for Val {
    fn from(v: usize) -> Self {
        Val::Int(v as i64)
    }
}
impl From<f64> for Val {
    fn from(v: f64) -> Self {
        Val::Float(v)
    }
}
impl From<bool> for Val {
    fn from(v: bool) -> Self {
        Val::Bool(v)
    }
}
impl<T: Into<Val>> From<Option<T>> for Val {
    fn from(v: Option<T>) -> Self {
        v.map(Into::into).unwrap_or(Val::Null)
    }
}
impl From<&Value> for Val {
    fn from(v: &Value) -> Self {
        match v {
            Value::Null => Val::Null,
            Value::Bool(b) => Val::Bool(*b),
            Value::Number(n) => n
                .as_i64()
                .map(Val::Int)
                .unwrap_or_else(|| Val::Float(n.as_f64().unwrap_or(0.0))),
            Value::String(s) => Val::Str(s.clone()),
            other => Val::Str(other.to_string()),
        }
    }
}
impl From<Value> for Val {
    fn from(v: Value) -> Self {
        (&v).into()
    }
}

impl From<&Val> for Value {
    fn from(v: &Val) -> Self {
        match v {
            Val::Null => Value::Null,
            Val::Bool(b) => Value::Bool(*b),
            Val::Int(i) => json!(i),
            Val::Float(f) => json!(f),
            Val::Str(s) => Value::String(s.clone()),
        }
    }
}

/// A recorded SQL query profile entry (matching `padi_core::database::QueryLog`).
#[derive(Debug, Clone, serde::Serialize)]
pub struct QueryLog {
    pub sql: String,
    pub bindings: Vec<Value>,
    pub duration: String,
}

tokio::task_local! {
    pub static REQUEST_QUERIES: std::sync::Arc<std::sync::Mutex<Vec<QueryLog>>>;
}

/// Max profiled queries kept per request (bounds memory for large batch/transaction calls).
const MAX_PROFILED_QUERIES: usize = 200;
/// Max characters of a single binding kept in the profiler output.
const MAX_PROFILED_BINDING_CHARS: usize = 200;

/// Mask secrets (password hashes, JWTs) and truncate huge values before they enter the
/// debug profiler, which is serialized into API responses.
fn redact_binding(v: Value) -> Value {
    match v {
        Value::String(s) => {
            if s.starts_with("$argon2") || s.starts_with("$2") || s.starts_with("eyJ") {
                Value::String("[redacted]".to_string())
            } else if s.chars().count() > MAX_PROFILED_BINDING_CHARS {
                let cut: String = s.chars().take(MAX_PROFILED_BINDING_CHARS).collect();
                Value::String(format!("{}â€¦ (truncated)", cut))
            } else {
                Value::String(s)
            }
        }
        other => other,
    }
}

fn clean_sql_for_log(sql: &str) -> String {
    let trimmed = sql.trim();
    if !trimmed.contains('\n')
        && !trimmed.contains('\r')
        && !trimmed.contains("--")
        && !trimmed.contains("/*")
        && !trimmed.contains("  ")
    {
        return trimmed.to_string();
    }

    let mut result = String::with_capacity(trimmed.len());
    let mut chars = trimmed.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '-' && chars.peek() == Some(&'-') {
            chars.next();
            while let Some(&nc) = chars.peek() {
                chars.next();
                if nc == '\n' {
                    result.push(' ');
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
    let collapsed = result.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        trimmed.split_whitespace().collect::<Vec<_>>().join(" ")
    } else {
        collapsed
    }
}

#[inline]
pub fn record_query(sql: &str, params: &[Val], start: std::time::Instant) {
    if !Env::is_debug() {
        return;
    }
    // Profiling is only active inside a request scope with debug enabled; skip all work otherwise.
    let _ = REQUEST_QUERIES.try_with(|cell| {
        let duration = start.elapsed();
        let ms = (duration.as_secs_f64() * 1000.0 * 100.0).round() / 100.0;
        if let Ok(mut logs) = cell.lock() {
            if logs.len() >= MAX_PROFILED_QUERIES {
                return;
            }
            logs.push(QueryLog {
                sql: clean_sql_for_log(sql),
                bindings: params
                    .iter()
                    .map(|p| redact_binding(Value::from(p)))
                    .collect(),
                duration: format!("{:.2}ms", ms),
            });
        }
    });
}

pub fn current_queries() -> Vec<QueryLog> {
    REQUEST_QUERIES
        .try_with(|cell| cell.lock().map(|logs| logs.clone()).unwrap_or_default())
        .unwrap_or_default()
}

pub fn current_query_count() -> u64 {
    REQUEST_QUERIES
        .try_with(|cell| cell.lock().map(|logs| logs.len() as u64).unwrap_or(0))
        .unwrap_or(0)
}

/// Case-insensitive JSON object property lookup (handles Postgres lowercase column folding & MySQL uppercase).
pub fn json_get<'a>(row: &'a Value, key: &str) -> Option<&'a Value> {
    if let Some(v) = row.get(key) {
        return Some(v);
    }
    if let Some(obj) = row.as_object() {
        for (k, v) in obj {
            if k.eq_ignore_ascii_case(key) {
                return Some(v);
            }
        }
    }
    None
}

pub fn json_get_str(row: &Value, key: &str) -> String {
    json_get(row, key)
        .and_then(|v| match v {
            Value::String(s) => Some(s.clone()),
            Value::Null => None,
            other => Some(other.to_string()),
        })
        .unwrap_or_default()
}

pub fn json_get_opt_str(row: &Value, key: &str) -> Option<String> {
    json_get(row, key).and_then(|v| match v {
        Value::String(s) => Some(s.clone()),
        Value::Null => None,
        other => Some(other.to_string()),
    })
}

pub fn json_get_i64(row: &Value, key: &str) -> i64 {
    json_get(row, key)
        .and_then(|v| {
            v.as_i64()
                .or_else(|| v.as_u64().map(|u| u as i64))
                .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
        })
        .unwrap_or(0)
}

impl DbPool {
    pub fn new_sqlite(p: sqlx::SqlitePool) -> Self {
        Self {
            driver_pool: DbDriverPool::Sqlite(p),
            cache: Arc::new(SchemaCache::default()),
        }
    }

    pub fn new_mysql(p: sqlx::MySqlPool, driver: DbDriver) -> Self {
        Self {
            driver_pool: DbDriverPool::MySql(p, driver),
            cache: Arc::new(SchemaCache::default()),
        }
    }

    pub fn new_postgres(p: sqlx::PgPool) -> Self {
        Self {
            driver_pool: DbDriverPool::Postgres(p),
            cache: Arc::new(SchemaCache::default()),
        }
    }

    #[inline]
    pub fn invalidate_schema_cache(&self, table_or_col_name: &str) {
        if let Ok(mut cache) = self.cache.table_metadata.write() {
            cache.remove(table_or_col_name);
        }
        if let Ok(mut cache) = self.cache.relations.write() {
            cache.remove(table_or_col_name);
        }
        if let Ok(mut cache) = self.cache.tables.write() {
            cache.remove(table_or_col_name);
        }
        if let Ok(mut list_cache) = self.cache.tables_list.write() {
            *list_cache = None;
        }
        if let Ok(mut missing) = self.cache.missing_tables.write() {
            missing.remove(table_or_col_name);
        }
    }

    #[inline]
    pub fn maybe_expire_cache(&self) {
        let ttl_ms = Env::schema_cache_ttl_ms();
        if ttl_ms == 0 {
            return;
        }
        let now = monotonic_ms();
        let last = self.cache.last_cleared_ms.load(Ordering::Relaxed);
        if last == 0 {
            let _ = self.cache.last_cleared_ms.compare_exchange(0, now, Ordering::AcqRel, Ordering::Relaxed);
            return;
        }
        if now.saturating_sub(last) >= ttl_ms
            && self
                .cache
                .last_cleared_ms
                .compare_exchange(last, now, Ordering::AcqRel, Ordering::Relaxed)
                .is_ok()
        {
            self.clear_all_schema_cache();
        }
    }

    #[inline]
    pub fn clear_all_schema_cache(&self) {
        if let Ok(mut cache) = self.cache.table_metadata.write() {
            cache.clear();
        }
        if let Ok(mut cache) = self.cache.relations.write() {
            cache.clear();
        }
        if let Ok(mut cache) = self.cache.tables.write() {
            cache.clear();
        }
        if let Ok(mut list_cache) = self.cache.tables_list.write() {
            *list_cache = None;
        }
        if let Ok(mut missing) = self.cache.missing_tables.write() {
            missing.clear();
        }
        self.cache.last_health_ok_ms.store(0, Ordering::Release);
        self.cache.last_cleared_ms.store(monotonic_ms(), Ordering::Release);
        if let Ok(mut cache) = self.cache.settings.write() {
            *cache = None;
        }
        if let Ok(mut cache) = self.cache.cron_jobs.write() {
            *cache = None;
        }
    }

    #[inline]
    pub fn get_cached_table(&self, name_or_id: &str) -> Option<Collection> {
        self.maybe_expire_cache();
        let cache = self.cache.tables.read().ok()?;
        cache.get(name_or_id).cloned()
    }

    #[inline]
    pub fn set_cached_table(&self, col: &Collection) {
        if let Ok(mut cache) = self.cache.tables.write() {
            cache.insert(col.id.clone(), col.clone());
            cache.insert(col.name.clone(), col.clone());
        }
        if let Ok(mut list_cache) = self.cache.tables_list.write() {
            *list_cache = None;
        }
        if let Ok(mut missing) = self.cache.missing_tables.write() {
            missing.remove(&col.id);
            missing.remove(&col.name);
        }
    }

    #[inline]
    pub fn get_cached_metadata(&self, table_name: &str) -> Option<TableMetadata> {
        self.maybe_expire_cache();
        let cache = self.cache.table_metadata.read().ok()?;
        cache.get(table_name).cloned()
    }

    #[inline]
    pub fn set_cached_metadata(&self, table_name: &str, meta: TableMetadata) {
        if let Ok(mut cache) = self.cache.table_metadata.write() {
            cache.insert(table_name.to_string(), meta);
        }
    }

    #[inline]
    pub fn get_cached_relations(&self, table_name: &str) -> Option<Vec<DetectedRelation>> {
        self.maybe_expire_cache();
        let cache = self.cache.relations.read().ok()?;
        cache.get(table_name).cloned()
    }

    #[inline]
    pub fn set_cached_relations(&self, table_name: &str, rels: Vec<DetectedRelation>) {
        if let Ok(mut cache) = self.cache.relations.write() {
            cache.insert(table_name.to_string(), rels);
        }
    }

    #[inline]
    pub fn get_cached_settings(&self) -> Option<serde_json::Value> {
        self.maybe_expire_cache();
        let cache = self.cache.settings.read().ok()?;
        cache.clone()
    }

    #[inline]
    pub fn set_cached_settings(&self, settings: serde_json::Value) {
        if let Ok(mut cache) = self.cache.settings.write() {
            *cache = Some(settings);
        }
    }

    #[inline]
    pub fn get_cached_cron_jobs(&self) -> Option<Vec<crate::core::cron::CronJob>> {
        self.maybe_expire_cache();
        let cache = self.cache.cron_jobs.read().ok()?;
        cache.clone()
    }

    #[inline]
    pub fn set_cached_cron_jobs(&self, jobs: Vec<crate::core::cron::CronJob>) {
        if let Ok(mut cache) = self.cache.cron_jobs.write() {
            *cache = Some(jobs);
        }
    }

    pub fn driver(&self) -> DbDriver {
        match &self.driver_pool {
            DbDriverPool::Sqlite(_) => DbDriver::Sqlite,
            DbDriverPool::MySql(_, d) => *d,
            DbDriverPool::Postgres(_) => DbDriver::Postgres,
        }
    }

    pub fn driver_name(&self) -> &'static str {
        self.driver().as_str()
    }

    pub fn is_sqlite(&self) -> bool {
        matches!(&self.driver_pool, DbDriverPool::Sqlite(_))
    }

    pub fn is_mysql(&self) -> bool {
        matches!(&self.driver_pool, DbDriverPool::MySql(_, _))
    }

    pub fn is_postgres(&self) -> bool {
        matches!(&self.driver_pool, DbDriverPool::Postgres(_))
    }

    /// Translate SQL dialect details:
    /// - For PostgreSQL: converts backtick identifiers `` `col` `` to `"col"` and `?` placeholders to `$1, $2, ...`.
    /// - For SQLite and MySQL/MariaDB: preserves `` `col` `` and `?` with zero allocation (`Cow::Borrowed`).
    #[inline]
    pub fn prepare_sql<'a>(&self, sql: &'a str) -> Cow<'a, str> {
        if !self.is_postgres() {
            return Cow::Borrowed(sql);
        }

        let mut out = String::with_capacity(sql.len() + 16);
        let mut param_idx = 0usize;
        let mut in_single_quote = false;
        let mut in_backtick = false;

        let mut chars = sql.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\'' && !in_backtick {
                out.push(c);
                if in_single_quote {
                    if chars.peek() == Some(&'\'') {
                        if let Some(escaped) = chars.next() {
                            out.push(escaped);
                        }
                    } else {
                        in_single_quote = false;
                    }
                } else {
                    in_single_quote = true;
                }
            } else if c == '`' && !in_single_quote {
                in_backtick = !in_backtick;
                out.push('"');
            } else if c == '?' && !in_single_quote && !in_backtick {
                param_idx += 1;
                out.push('$');
                out.push_str(&param_idx.to_string());
            } else {
                out.push(c);
            }
        }

        Cow::Owned(out)
    }

    /// Fast cached health check (2-second TTL) so high-concurrency health probes do not saturate the DB pool.
    pub async fn check_health_cached(&self) -> bool {
        let now = monotonic_ms();
        let last = self.cache.last_health_ok_ms.load(Ordering::Relaxed);
        if last > 0 && now.saturating_sub(last) < 2_000 && !Env::is_debug() {
            return true;
        }
        let ok = self.fetch_optional("SELECT 1", &[]).await.is_ok();
        if ok {
            self.cache.last_health_ok_ms.store(monotonic_ms().max(1), Ordering::Relaxed);
        } else {
            self.cache.last_health_ok_ms.store(0, Ordering::Relaxed);
        }
        ok
    }

    /// Execute a query and return all matching rows as JSON objects.
    pub async fn fetch_all(&self, sql: &str, params: &[Val]) -> Result<Vec<Value>> {
        let prepared = self.prepare_sql(sql);
        let start = std::time::Instant::now();
        let res = match &self.driver_pool {
            DbDriverPool::Sqlite(p) => {
                let rows = bind_sqlite(&prepared, params).fetch_all(p).await?;
                rows.iter().map(sqlite_row_to_json).collect()
            }
            DbDriverPool::MySql(p, _) => {
                let rows = bind_mysql(&prepared, params).fetch_all(p).await?;
                rows.iter().map(mysql_row_to_json).collect()
            }
            DbDriverPool::Postgres(p) => {
                let rows = bind_postgres(&prepared, params).fetch_all(p).await?;
                rows.iter().map(pg_row_to_json).collect()
            }
        };
        record_query(&prepared, params, start);
        Ok(res)
    }

    /// Execute a query and return the first matching row if any.
    pub async fn fetch_optional(&self, sql: &str, params: &[Val]) -> Result<Option<Value>> {
        let prepared = self.prepare_sql(sql);
        let start = std::time::Instant::now();
        let res = match &self.driver_pool {
            DbDriverPool::Sqlite(p) => {
                let row_opt = bind_sqlite(&prepared, params).fetch_optional(p).await?;
                row_opt.as_ref().map(sqlite_row_to_json)
            }
            DbDriverPool::MySql(p, _) => {
                let row_opt = bind_mysql(&prepared, params).fetch_optional(p).await?;
                row_opt.as_ref().map(mysql_row_to_json)
            }
            DbDriverPool::Postgres(p) => {
                let row_opt = bind_postgres(&prepared, params).fetch_optional(p).await?;
                row_opt.as_ref().map(pg_row_to_json)
            }
        };
        record_query(&prepared, params, start);
        Ok(res)
    }

    /// Execute a query and return the first matching row, or error if none.
    pub async fn fetch_one(&self, sql: &str, params: &[Val]) -> Result<Value> {
        self.fetch_optional(sql, params)
            .await?
            .ok_or_else(|| anyhow!("Expected at least one row from query"))
    }

    /// Execute a statement and return `(rows_affected, last_insert_id)`.
    pub async fn execute(&self, sql: &str, params: &[Val]) -> Result<(u64, Option<i64>)> {
        let prepared = self.prepare_sql(sql);
        let start = std::time::Instant::now();
        let res = match &self.driver_pool {
            DbDriverPool::Sqlite(p) => {
                let r = bind_sqlite(&prepared, params).execute(p).await?;
                (r.rows_affected(), Some(r.last_insert_rowid()))
            }
            DbDriverPool::MySql(p, _) => {
                let r = bind_mysql(&prepared, params).execute(p).await?;
                (r.rows_affected(), Some(r.last_insert_id() as i64))
            }
            DbDriverPool::Postgres(p) => {
                let r = bind_postgres(&prepared, params).execute(p).await?;
                (r.rows_affected(), None)
            }
        };
        record_query(&prepared, params, start);
        Ok(res)
    }

    /// Start a new database transaction (`BEGIN`).
    /// If the returned `DbTx` is dropped without calling `.commit().await`, it automatically rolls back.
    pub async fn begin(&self) -> Result<DbTx<'static>> {
        let start = std::time::Instant::now();
        let tx = match &self.driver_pool {
            DbDriverPool::Sqlite(p) => DbTx::Sqlite(p.begin_with("BEGIN IMMEDIATE").await?),
            DbDriverPool::MySql(p, d) => DbTx::MySql(p.begin().await?, *d),
            DbDriverPool::Postgres(p) => DbTx::Postgres(p.begin().await?),
        };
        record_query("BEGIN", &[], start);
        Ok(tx)
    }
}

/// Unified multi-database transaction handle supporting SQLite, MySQL/MariaDB, and PostgreSQL.
pub enum DbTx<'a> {
    Sqlite(sqlx::Transaction<'a, sqlx::Sqlite>),
    MySql(sqlx::Transaction<'a, sqlx::MySql>, DbDriver),
    Postgres(sqlx::Transaction<'a, sqlx::Postgres>),
}

impl<'a> DbTx<'a> {
    pub fn is_postgres(&self) -> bool {
        matches!(self, DbTx::Postgres(_))
    }

    pub fn is_mysql(&self) -> bool {
        matches!(self, DbTx::MySql(_, _))
    }

    pub fn is_sqlite(&self) -> bool {
        matches!(self, DbTx::Sqlite(_))
    }

    /// Execute a query inside the transaction and return all matching rows as JSON objects.
    pub async fn fetch_all(&mut self, pool: &DbPool, sql: &str, params: &[Val]) -> Result<Vec<Value>> {
        let prepared = pool.prepare_sql(sql);
        let start = std::time::Instant::now();
        let res = match self {
            DbTx::Sqlite(tx) => {
                let rows = bind_sqlite(&prepared, params).fetch_all(&mut **tx).await?;
                rows.iter().map(sqlite_row_to_json).collect()
            }
            DbTx::MySql(tx, _) => {
                let rows = bind_mysql(&prepared, params).fetch_all(&mut **tx).await?;
                rows.iter().map(mysql_row_to_json).collect()
            }
            DbTx::Postgres(tx) => {
                let rows = bind_postgres(&prepared, params).fetch_all(&mut **tx).await?;
                rows.iter().map(pg_row_to_json).collect()
            }
        };
        record_query(&prepared, params, start);
        Ok(res)
    }

    /// Execute a query inside the transaction and return the first matching row if any.
    pub async fn fetch_optional(&mut self, pool: &DbPool, sql: &str, params: &[Val]) -> Result<Option<Value>> {
        let prepared = pool.prepare_sql(sql);
        let start = std::time::Instant::now();
        let res = match self {
            DbTx::Sqlite(tx) => {
                let row_opt = bind_sqlite(&prepared, params).fetch_optional(&mut **tx).await?;
                row_opt.as_ref().map(sqlite_row_to_json)
            }
            DbTx::MySql(tx, _) => {
                let row_opt = bind_mysql(&prepared, params).fetch_optional(&mut **tx).await?;
                row_opt.as_ref().map(mysql_row_to_json)
            }
            DbTx::Postgres(tx) => {
                let row_opt = bind_postgres(&prepared, params).fetch_optional(&mut **tx).await?;
                row_opt.as_ref().map(pg_row_to_json)
            }
        };
        record_query(&prepared, params, start);
        Ok(res)
    }

    /// Execute a query inside the transaction and return the first matching row, or error if none.
    pub async fn fetch_one(&mut self, pool: &DbPool, sql: &str, params: &[Val]) -> Result<Value> {
        self.fetch_optional(pool, sql, params)
            .await?
            .ok_or_else(|| anyhow!("Expected at least one row from transaction query"))
    }

    /// Execute a statement inside the transaction and return `(rows_affected, last_insert_id)`.
    pub async fn execute(&mut self, pool: &DbPool, sql: &str, params: &[Val]) -> Result<(u64, Option<i64>)> {
        let prepared = pool.prepare_sql(sql);
        let start = std::time::Instant::now();
        let res = match self {
            DbTx::Sqlite(tx) => {
                let r = bind_sqlite(&prepared, params).execute(&mut **tx).await?;
                (r.rows_affected(), Some(r.last_insert_rowid()))
            }
            DbTx::MySql(tx, _) => {
                let r = bind_mysql(&prepared, params).execute(&mut **tx).await?;
                (r.rows_affected(), Some(r.last_insert_id() as i64))
            }
            DbTx::Postgres(tx) => {
                let r = bind_postgres(&prepared, params).execute(&mut **tx).await?;
                (r.rows_affected(), None)
            }
        };
        record_query(&prepared, params, start);
        Ok(res)
    }

    /// Commit the transaction (`COMMIT`).
    pub async fn commit(self) -> Result<()> {
        let start = std::time::Instant::now();
        match self {
            DbTx::Sqlite(tx) => tx.commit().await?,
            DbTx::MySql(tx, _) => tx.commit().await?,
            DbTx::Postgres(tx) => tx.commit().await?,
        }
        record_query("COMMIT", &[], start);
        Ok(())
    }

    /// Rollback the transaction (`ROLLBACK`).
    pub async fn rollback(self) -> Result<()> {
        let start = std::time::Instant::now();
        match self {
            DbTx::Sqlite(tx) => tx.rollback().await?,
            DbTx::MySql(tx, _) => tx.rollback().await?,
            DbTx::Postgres(tx) => tx.rollback().await?,
        }
        record_query("ROLLBACK", &[], start);
        Ok(())
    }
}

fn bind_sqlite<'q>(
    sql: &'q str,
    params: &'q [Val],
) -> sqlx::query::Query<'q, sqlx::Sqlite, sqlx::sqlite::SqliteArguments<'q>> {
    let mut q = sqlx::query(sql);
    for p in params {
        q = match p {
            Val::Null => q.bind(Option::<String>::None),
            Val::Bool(b) => q.bind(*b),
            Val::Int(i) => q.bind(*i),
            Val::Float(f) => q.bind(*f),
            Val::Str(s) => q.bind(s.as_str()),
        };
    }
    q
}

fn bind_mysql<'q>(
    sql: &'q str,
    params: &'q [Val],
) -> sqlx::query::Query<'q, sqlx::MySql, sqlx::mysql::MySqlArguments> {
    let mut q = sqlx::query(sql);
    for p in params {
        q = match p {
            Val::Null => q.bind(Option::<String>::None),
            Val::Bool(b) => q.bind(*b),
            Val::Int(i) => q.bind(*i),
            Val::Float(f) => q.bind(*f),
            Val::Str(s) => q.bind(s.as_str()),
        };
    }
    q
}

fn bind_postgres<'q>(
    sql: &'q str,
    params: &'q [Val],
) -> sqlx::query::Query<'q, sqlx::Postgres, sqlx::postgres::PgArguments> {
    let mut q = sqlx::query(sql);
    for p in params {
        q = match p {
            Val::Null => q.bind(Option::<String>::None),
            Val::Bool(b) => q.bind(*b),
            Val::Int(i) => q.bind(*i),
            Val::Float(f) => q.bind(*f),
            Val::Str(s) => q.bind(s.as_str()),
        };
    }
    q
}

fn parse_json_str_or_val(s: String) -> Value {
    let trimmed = s.trim();
    if (trimmed.starts_with('{') && trimmed.ends_with('}'))
        || (trimmed.starts_with('[') && trimmed.ends_with(']'))
    {
        if let Ok(parsed) = serde_json::from_str::<Value>(trimmed) {
            return parsed;
        }
    }
    Value::String(s)
}

fn sqlite_row_to_json(row: &sqlx::sqlite::SqliteRow) -> Value {
    let cols = row.columns();
    let mut map = Map::with_capacity(cols.len());
    for (i, col) in cols.iter().enumerate() {
        let v = match row.try_get_raw(i) {
            Ok(raw) => {
                if raw.is_null() {
                    Value::Null
                } else {
                    match raw.type_info().name() {
                        "INTEGER" => row.try_get::<i64, _>(i).map(Value::from).unwrap_or(Value::Null),
                        "REAL" => row.try_get::<f64, _>(i).map(|x| json!(x)).unwrap_or(Value::Null),
                        "BOOLEAN" => row.try_get::<bool, _>(i).map(Value::Bool).unwrap_or(Value::Null),
                        "TEXT" | "DATE" | "TIME" | "DATETIME" => row
                            .try_get::<String, _>(i)
                            .map(parse_json_str_or_val)
                            .unwrap_or(Value::Null),
                        "BLOB" => row
                            .try_get::<Vec<u8>, _>(i)
                            .map(|x| String::from_utf8(x).map(parse_json_str_or_val).unwrap_or(Value::Null))
                            .unwrap_or(Value::Null),
                        _ => {
                            if let Ok(v) = row.try_get::<i64, _>(i) {
                                Value::from(v)
                            } else if let Ok(v) = row.try_get::<f64, _>(i) {
                                json!(v)
                            } else if let Ok(v) = row.try_get::<String, _>(i) {
                                parse_json_str_or_val(v)
                            } else {
                                Value::Null
                            }
                        }
                    }
                }
            }
            Err(_) => Value::Null,
        };
        map.insert(col.name().to_string(), v);
    }
    Value::Object(map)
}

fn mysql_row_to_json(row: &sqlx::mysql::MySqlRow) -> Value {
    let cols = row.columns();
    let mut map = Map::with_capacity(cols.len());
    for (i, col) in cols.iter().enumerate() {
        let type_name = col.type_info().name();
        let v = match type_name {
            "TINYINT" | "SMALLINT" | "MEDIUMINT" | "INT" | "BIGINT" => {
                row.try_get::<Option<i64>, _>(i)
                    .ok()
                    .and_then(|o| o.map(|x| json!(x)))
            }
            "TINYINT UNSIGNED" | "SMALLINT UNSIGNED" | "MEDIUMINT UNSIGNED" | "INT UNSIGNED"
            | "BIGINT UNSIGNED" => row
                .try_get::<Option<u64>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x))),
            "FLOAT" | "DOUBLE" => row
                .try_get::<Option<f64>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x))),
            "BOOLEAN" | "BOOL" => row
                .try_get::<Option<bool>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x))),
            "DECIMAL" | "NUMERIC" => row
                .try_get::<Option<rust_decimal::Decimal>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x.to_string()))),
            "VARCHAR" | "CHAR" | "TEXT" | "TINYTEXT" | "MEDIUMTEXT" | "LONGTEXT" | "ENUM"
            | "SET" => row
                .try_get::<Option<String>, _>(i)
                .ok()
                .and_then(|o| o.map(parse_json_str_or_val)),
            "DATETIME" | "TIMESTAMP" => row
                .try_get::<Option<chrono::NaiveDateTime>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x.format("%Y-%m-%d %H:%M:%S").to_string()))),
            "DATE" => row
                .try_get::<Option<chrono::NaiveDate>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x.to_string()))),
            "TIME" => row
                .try_get::<Option<chrono::NaiveTime>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x.to_string()))),
            _ => {
                if let Ok(v) = row.try_get::<Option<i64>, _>(i) {
                    v.map(|x| json!(x))
                } else if let Ok(v) = row.try_get::<Option<u64>, _>(i) {
                    v.map(|x| json!(x))
                } else if let Ok(v) = row.try_get::<Option<f64>, _>(i) {
                    v.map(|x| json!(x))
                } else if let Ok(v) = row.try_get::<Option<bool>, _>(i) {
                    v.map(|x| json!(x))
                } else if let Ok(v) = row.try_get::<Option<rust_decimal::Decimal>, _>(i) {
                    v.map(|x| json!(x.to_string()))
                } else if let Ok(v) = row.try_get::<Option<chrono::NaiveDateTime>, _>(i) {
                    v.map(|x| json!(x.format("%Y-%m-%d %H:%M:%S").to_string()))
                } else if let Ok(v) = row.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>(i) {
                    v.map(|x| json!(x.to_rfc3339()))
                } else if let Ok(v) = row.try_get::<Option<chrono::NaiveDate>, _>(i) {
                    v.map(|x| json!(x.to_string()))
                } else if let Ok(v) = row.try_get::<Option<chrono::NaiveTime>, _>(i) {
                    v.map(|x| json!(x.to_string()))
                } else if let Ok(v) = row.try_get::<Option<String>, _>(i) {
                    v.map(parse_json_str_or_val)
                } else if let Ok(v) = row.try_get::<Option<Vec<u8>>, _>(i) {
                    v.map(|x| String::from_utf8(x).map(parse_json_str_or_val).unwrap_or(Value::Null))
                } else {
                    None
                }
            }
        };
        map.insert(col.name().to_string(), v.unwrap_or(Value::Null));
    }
    Value::Object(map)
}

fn pg_row_to_json(row: &sqlx::postgres::PgRow) -> Value {
    let cols = row.columns();
    let mut map = Map::with_capacity(cols.len());
    for (i, col) in cols.iter().enumerate() {
        let type_name = col.type_info().name();
        let v = match type_name {
            "INT8" | "BIGINT" => row
                .try_get::<Option<i64>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x))),
            "INT4" | "INT" | "INTEGER" => row
                .try_get::<Option<i32>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x as i64))),
            "INT2" | "SMALLINT" => row
                .try_get::<Option<i16>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x as i64))),
            "FLOAT8" | "DOUBLE PRECISION" => row
                .try_get::<Option<f64>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x))),
            "FLOAT4" | "REAL" => row
                .try_get::<Option<f32>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x as f64))),
            "BOOL" | "BOOLEAN" => row
                .try_get::<Option<bool>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x))),
            "NUMERIC" | "DECIMAL" => row
                .try_get::<Option<rust_decimal::Decimal>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x.to_string()))),
            "UUID" => row
                .try_get::<Option<uuid::Uuid>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x.to_string()))),
            "JSON" | "JSONB" => row
                .try_get::<Option<serde_json::Value>, _>(i)
                .ok()
                .flatten(),
            "VARCHAR" | "TEXT" | "CHAR" | "BPCHAR" | "NAME" => row
                .try_get::<Option<String>, _>(i)
                .ok()
                .and_then(|o| o.map(parse_json_str_or_val)),
            "TIMESTAMPTZ" => row
                .try_get::<Option<chrono::DateTime<chrono::Utc>>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x.to_rfc3339()))),
            "TIMESTAMP" => row
                .try_get::<Option<chrono::NaiveDateTime>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x.format("%Y-%m-%d %H:%M:%S").to_string()))),
            "DATE" => row
                .try_get::<Option<chrono::NaiveDate>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x.to_string()))),
            "TIME" => row
                .try_get::<Option<chrono::NaiveTime>, _>(i)
                .ok()
                .and_then(|o| o.map(|x| json!(x.to_string()))),
            _ => {
                if let Ok(v) = row.try_get::<Option<i64>, _>(i) {
                    v.map(|x| json!(x))
                } else if let Ok(v) = row.try_get::<Option<i32>, _>(i) {
                    v.map(|x| json!(x as i64))
                } else if let Ok(v) = row.try_get::<Option<i16>, _>(i) {
                    v.map(|x| json!(x as i64))
                } else if let Ok(v) = row.try_get::<Option<f64>, _>(i) {
                    v.map(|x| json!(x))
                } else if let Ok(v) = row.try_get::<Option<f32>, _>(i) {
                    v.map(|x| json!(x as f64))
                } else if let Ok(v) = row.try_get::<Option<bool>, _>(i) {
                    v.map(|x| json!(x))
                } else if let Ok(v) = row.try_get::<Option<rust_decimal::Decimal>, _>(i) {
                    v.map(|x| json!(x.to_string()))
                } else if let Ok(v) = row.try_get::<Option<uuid::Uuid>, _>(i) {
                    v.map(|x| json!(x.to_string()))
                } else if let Ok(v) = row.try_get::<Option<serde_json::Value>, _>(i) {
                    v
                } else if let Ok(v) = row.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>(i) {
                    v.map(|x| json!(x.to_rfc3339()))
                } else if let Ok(v) = row.try_get::<Option<chrono::NaiveDateTime>, _>(i) {
                    v.map(|x| json!(x.format("%Y-%m-%d %H:%M:%S").to_string()))
                } else if let Ok(v) = row.try_get::<Option<chrono::NaiveDate>, _>(i) {
                    v.map(|x| json!(x.to_string()))
                } else if let Ok(v) = row.try_get::<Option<chrono::NaiveTime>, _>(i) {
                    v.map(|x| json!(x.to_string()))
                } else if let Ok(v) = row.try_get::<Option<String>, _>(i) {
                    v.map(parse_json_str_or_val)
                } else if let Ok(v) = row.try_get::<Option<Vec<u8>>, _>(i) {
                    v.map(|x| String::from_utf8(x).map(parse_json_str_or_val).unwrap_or(Value::Null))
                } else {
                    None
                }
            }
        };
        map.insert(col.name().to_string(), v.unwrap_or(Value::Null));
    }
    Value::Object(map)
}

/// Resolve database URL and driver from explicit override, `.env` / environment variables, or fallback to `<data_dir>/data.db`.
pub fn resolve_db_config(data_dir: &Path, db_url_override: Option<&str>) -> (String, DbDriver) {
    Env::load(".env");

    let raw_url = if let Some(u) = db_url_override.filter(|s| !s.trim().is_empty()) {
        u.trim().to_string()
    } else if let Some(u) = Env::get("DATABASE_URL") {
        u
    } else {
        let driver_env = Env::get("DB_DRIVER")
            .or_else(|| Env::get("DB_CONNECTION"))
            .unwrap_or_else(|| {
                // Auto-infer if DB_DRIVER was omitted but network DB host/port is provided
                if let Some(port) = Env::get("DB_PORT") {
                    if port == "3306" {
                        return "mysql".to_string();
                    } else if port == "5432" {
                        return "postgres".to_string();
                    }
                }
                if Env::get("DB_HOST").is_some() && Env::get("DB_DATABASE").is_some() {
                    return "mysql".to_string();
                }
                "sqlite".to_string()
            })
            .to_lowercase();

        if driver_env == "sqlite" {
            let db_path = if data_dir == Path::new("./padi_data") {
                Env::get("DB_DATABASE")
                    .map(std::path::PathBuf::from)
                    .unwrap_or_else(|| data_dir.join("data.db"))
            } else {
                data_dir.join("data.db")
            };
            format!("sqlite://{}", db_path.to_string_lossy())
        } else {
            let is_pg = driver_env == "pgsql" || driver_env == "postgres" || driver_env == "postgresql";
            let is_mariadb = driver_env == "mariadb";
            let scheme = if is_pg {
                "postgres"
            } else if is_mariadb {
                "mariadb"
            } else {
                "mysql"
            };
            let user = Env::get_or("DB_USERNAME", if is_pg { "postgres" } else { "root" });
            let pass = Env::get_or("DB_PASSWORD", "");
            let host = Env::get_or("DB_HOST", "127.0.0.1");
            let port = Env::get_or("DB_PORT", if is_pg { "5432" } else { "3306" });
            let db_name = Env::get_or("DB_DATABASE", "db_padi");

            if pass.is_empty() {
                format!("{}://{}@{}:{}/{}", scheme, user, host, port, db_name)
            } else {
                format!("{}://{}:{}@{}:{}/{}", scheme, user, pass, host, port, db_name)
            }
        }
    };

    if raw_url.starts_with("postgres://") || raw_url.starts_with("postgresql://") {
        (raw_url, DbDriver::Postgres)
    } else if let Some(rest) = raw_url.strip_prefix("mariadb://") {
        (format!("mysql://{}", rest), DbDriver::MariaDb)
    } else if raw_url.starts_with("mysql://") {
        let has_explicit_override = db_url_override.is_some_and(|s| !s.trim().is_empty());
        let drv = if !has_explicit_override
            && Env::get("DB_DRIVER")
                .or_else(|| Env::get("DB_CONNECTION"))
                .map(|d| d.eq_ignore_ascii_case("mariadb"))
                .unwrap_or(false)
        {
            DbDriver::MariaDb
        } else {
            DbDriver::MySql
        };
        (raw_url, drv)
    } else if raw_url.starts_with("sqlite:") {
        (raw_url, DbDriver::Sqlite)
    } else {
        (format!("sqlite://{}", raw_url), DbDriver::Sqlite)
    }
}

pub async fn init_db<P: AsRef<Path>>(data_dir: P) -> Result<DbPool> {
    init_db_with_url(data_dir, None).await
}

pub async fn init_db_with_url<P: AsRef<Path>>(
    data_dir: P,
    db_url_override: Option<&str>,
) -> Result<DbPool> {
    clear_all_schema_cache();
    let dir = data_dir.as_ref();
    if !dir.exists() {
        std::fs::create_dir_all(dir)?;
    }

    let (db_url, driver) = resolve_db_config(dir, db_url_override);
    let default_max_conn = if driver == DbDriver::Sqlite { 16 } else { 20 };
    let max_conn = Env::get_int("DB_MAX_CONNECTIONS", default_max_conn).max(1) as u32;

    let pool = match driver {
        DbDriver::Sqlite => {
            if let Some(path_part) = db_url.strip_prefix("sqlite://") {
                let clean_path = path_part.split('?').next().unwrap_or(path_part);
                if clean_path != ":memory:" {
                    if let Some(parent) = Path::new(clean_path).parent() {
                        if !parent.as_os_str().is_empty() && !parent.exists() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                    }
                }
            }
            let sqlite_cache_kb = Env::get_int("SQLITE_CACHE_SIZE_KB", 8_000).clamp(4_000, 1_048_576);
            #[allow(unused_mut)]
            let mut options = SqliteConnectOptions::from_str(&db_url)?
                .create_if_missing(true)
                .foreign_keys(true)
                .journal_mode(SqliteJournalMode::Wal)
                .synchronous(SqliteSynchronous::Normal)
                .statement_cache_capacity(512)
                .pragma("temp_store", "MEMORY")
                .pragma("cache_size", format!("-{}", sqlite_cache_kb))
                .busy_timeout(std::time::Duration::from_secs(15));
            #[cfg(not(target_os = "windows"))]
            {
                options = options.pragma("mmap_size", "268435456");
            }

            let p = SqlitePoolOptions::new()
                .max_connections(max_conn)
                .acquire_timeout(std::time::Duration::from_secs(10))
                .idle_timeout(std::time::Duration::from_secs(120))
                .test_before_acquire(false)
                .connect_with(options)
                .await?;
            info!("Connected to SQLite database ({})", db_url);
            DbPool::new_sqlite(p)
        }
        DbDriver::MySql | DbDriver::MariaDb => {
            let p = MySqlPoolOptions::new()
                .max_connections(max_conn)
                .acquire_timeout(std::time::Duration::from_secs(10))
                .test_before_acquire(false)
                .idle_timeout(std::time::Duration::from_secs(120))
                .max_lifetime(Some(std::time::Duration::from_secs(1800)))
                .connect(&db_url)
                .await?;
            let detected_driver = match sqlx::query_scalar::<_, String>("SELECT VERSION()").fetch_one(&p).await {
                Ok(v) if v.to_lowercase().contains("mariadb") => DbDriver::MariaDb,
                Ok(_) if driver == DbDriver::MariaDb => DbDriver::MariaDb,
                _ => driver,
            };
            info!("Connected to {} database", detected_driver.as_str().to_uppercase());
            DbPool::new_mysql(p, detected_driver)
        }
        DbDriver::Postgres => {
            let p = PgPoolOptions::new()
                .max_connections(max_conn)
                .acquire_timeout(std::time::Duration::from_secs(10))
                .test_before_acquire(false)
                .idle_timeout(std::time::Duration::from_secs(120))
                .max_lifetime(Some(std::time::Duration::from_secs(1800)))
                .connect(&db_url)
                .await?;
            info!("Connected to PostgreSQL database");
            DbPool::new_postgres(p)
        }
    };

    bootstrap_system_tables(&pool).await?;

    Ok(pool)
}

async fn bootstrap_system_tables(pool: &DbPool) -> Result<()> {
    // 1. _tables metadata table (VARCHAR(255) for PK/UNIQUE compatibility across MySQL/MariaDB, Postgres, SQLite)
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS `_tables` (
            `id` VARCHAR(255) PRIMARY KEY,
            `name` VARCHAR(255) UNIQUE NOT NULL,
            `type` VARCHAR(64) NOT NULL,
            `schema` TEXT NOT NULL,
            `realtime` INTEGER DEFAULT 1,
            `autoLoadRelations` INTEGER DEFAULT 0,
            `blameable` INTEGER DEFAULT 1,
            `listRule` TEXT,
            `allRule` TEXT,
            `viewRule` TEXT,
            `createRule` TEXT,
            `updateRule` TEXT,
            `deleteRule` TEXT,
            `options` TEXT,
            `created` VARCHAR(64) NOT NULL,
            `updated` VARCHAR(64) NOT NULL
        );
        "#,
        &[],
    )
    .await?;

    // Ensure `realtime`, `autoLoadRelations`, and `blameable` columns exist on existing `_tables` tables
    if let Ok(cols) = get_existing_table_columns(pool, "_tables").await {
        if !cols.iter().any(|c| c.eq_ignore_ascii_case("realtime")) {
            let _ = pool
                .execute(
                    "ALTER TABLE `_tables` ADD COLUMN `realtime` INTEGER DEFAULT 1;",
                    &[],
                )
                .await;
        }
        if !cols.iter().any(|c| c.eq_ignore_ascii_case("autoLoadRelations") || c.eq_ignore_ascii_case("auto_load_relations")) {
            let _ = pool
                .execute(
                    "ALTER TABLE `_tables` ADD COLUMN `autoLoadRelations` INTEGER DEFAULT 0;",
                    &[],
                )
                .await;
        }
        if !cols.iter().any(|c| c.eq_ignore_ascii_case("blameable")) {
            let _ = pool
                .execute(
                    "ALTER TABLE `_tables` ADD COLUMN `blameable` INTEGER DEFAULT 1;",
                    &[],
                )
                .await;
        }
        if !cols.iter().any(|c| c.eq_ignore_ascii_case("allRule") || c.eq_ignore_ascii_case("all_rule")) {
            let _ = pool
                .execute(
                    "ALTER TABLE `_tables` ADD COLUMN `allRule` TEXT;",
                    &[],
                )
                .await;
        }
        if !cols.iter().any(|c| c.eq_ignore_ascii_case("options")) {
            let _ = pool
                .execute(
                    "ALTER TABLE `_tables` ADD COLUMN `options` TEXT;",
                    &[],
                )
                .await;
        }
    }

    // 2. _admins table
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS `_admins` (
            `id` VARCHAR(255) PRIMARY KEY,
            `email` VARCHAR(255) UNIQUE NOT NULL,
            `passwordHash` TEXT NOT NULL,
            `tokenKey` VARCHAR(255) NOT NULL,
            `created` VARCHAR(64) NOT NULL,
            `updated` VARCHAR(64) NOT NULL
        );
        "#,
        &[],
    )
    .await?;

    // 3. _params table (key-value settings; `key` quoted for MySQL/MariaDB compatibility)
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS `_params` (
            `key` VARCHAR(255) PRIMARY KEY,
            `value` TEXT NOT NULL
        );
        "#,
        &[],
    )
    .await?;

    // 3b. _otps table (short-lived single-use OTP codes for email OTP login)
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS `_otps` (
            `id` VARCHAR(255) PRIMARY KEY,
            `collection_id` VARCHAR(255) NOT NULL,
            `record_id` VARCHAR(255) NOT NULL,
            `code_hash` VARCHAR(255) NOT NULL,
            `attempts` INTEGER DEFAULT 0,
            `expires_at` BIGINT NOT NULL,
            `created` VARCHAR(64) NOT NULL
        );
        "#,
        &[],
    )
    .await?;

    // 3c. _external_auths table (links OAuth2 provider accounts to auth table records)
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS `_external_auths` (
            `id` VARCHAR(255) PRIMARY KEY,
            `collection_id` VARCHAR(255) NOT NULL,
            `record_id` VARCHAR(255) NOT NULL,
            `provider` VARCHAR(100) NOT NULL,
            `provider_id` VARCHAR(255) NOT NULL,
            `created` VARCHAR(64) NOT NULL,
            `updated` VARCHAR(64) NOT NULL
        );
        "#,
        &[],
    )
    .await?;

    // 3d. _mfas table (short-lived single-use MFA sessions between factor 1 and factor 2)
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS `_mfas` (
            `id` VARCHAR(255) PRIMARY KEY,
            `collection_id` VARCHAR(255) NOT NULL,
            `record_id` VARCHAR(255) NOT NULL,
            `method` VARCHAR(64) NOT NULL,
            `expires_at` BIGINT NOT NULL,
            `created` VARCHAR(64) NOT NULL
        );
        "#,
        &[],
    )
    .await?;

    // 3e. _totp_secrets table (per-user Google Authenticator / TOTP secrets)
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS `_totp_secrets` (
            `id` VARCHAR(255) PRIMARY KEY,
            `collection_id` VARCHAR(255) NOT NULL,
            `record_id` VARCHAR(255) NOT NULL,
            `secret` VARCHAR(255) NOT NULL,
            `verified` INTEGER DEFAULT 0,
            `last_used_step` BIGINT DEFAULT 0,
            `created` VARCHAR(64) NOT NULL,
            `updated` VARCHAR(64) NOT NULL
        );
        "#,
        &[],
    )
    .await?;

    // 3f. _auth_sessions table (per-device/channel session keys for `single_per_device` session mode)
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS `_auth_sessions` (
            `collection_id` VARCHAR(255) NOT NULL,
            `record_id` VARCHAR(255) NOT NULL,
            `channel` VARCHAR(64) NOT NULL,
            `token_key` VARCHAR(255) NOT NULL,
            `updated_at` VARCHAR(64) NOT NULL,
            PRIMARY KEY (`collection_id`, `record_id`, `channel`)
        );
        "#,
        &[],
    )
    .await?;

    // Preload system settings into RAM cache once at startup
    let _ = get_system_settings(pool).await;

    // 4. Default 'users' table if not exists
    let existing_users = pool
        .fetch_optional(
            "SELECT `id` FROM `_tables` WHERE `name` = ?",
            &[Val::from("users")],
        )
        .await?;

    if existing_users.is_none() {
        let default_users_collection = Collection {
            id: "system_users".to_string(),
            name: "users".to_string(),
            collection_type: CollectionType::Auth,
            schema: vec![
                super::schema::SchemaField {
                    name: "name".to_string(),
                    field_type: FieldType::Text,
                    required: false,
                    unique: false,
                    options: serde_json::json!({}),
                },
                super::schema::SchemaField {
                    name: "role".to_string(),
                    field_type: FieldType::Text,
                    required: false,
                    unique: false,
                    options: serde_json::json!({ "default": "user" }),
                },
                super::schema::SchemaField {
                    name: "status".to_string(),
                    field_type: FieldType::Text,
                    required: false,
                    unique: false,
                    options: serde_json::json!({ "default": "active" }),
                },
                super::schema::SchemaField {
                    name: "email_verified_at".to_string(),
                    field_type: FieldType::Number,
                    required: false,
                    unique: false,
                    options: serde_json::json!({}),
                },
                super::schema::SchemaField {
                    name: "remember_token".to_string(),
                    field_type: FieldType::Text,
                    required: false,
                    unique: false,
                    options: serde_json::json!({}),
                },
                super::schema::SchemaField {
                    name: "last_login_at".to_string(),
                    field_type: FieldType::Text,
                    required: false,
                    unique: false,
                    options: serde_json::json!({}),
                },
                super::schema::SchemaField {
                    name: "avatar".to_string(),
                    field_type: FieldType::Text,
                    required: false,
                    unique: false,
                    options: serde_json::json!({}),
                },
            ],
            realtime: true,
            auto_load_relations: false,
            blameable: true,
            list_rule: Some("".to_string()),
            all_rule: Some("".to_string()),
            view_rule: Some("".to_string()),
            create_rule: Some("".to_string()),
            update_rule: Some("id = @request.auth.id".to_string()),
            delete_rule: Some("id = @request.auth.id".to_string()),
            resource_fields: None,
            resource_relations: None,
            resource_relation_fields: None,
            hide_foreign_keys: false,
            list_fields: None,
            all_fields: None,
            view_fields: None,
            list_relations: None,
            all_relations: None,
            view_relations: None,
            auth_options: None,
            created: chrono::Utc::now().to_rfc3339(),
            updated: chrono::Utc::now().to_rfc3339(),
        };

        create_or_update_collection_table(pool, &default_users_collection).await?;
        save_collection_metadata(pool, &default_users_collection).await?;
    } else {
        // Ensure existing users collection is marked as Auth type
        let _ = pool
            .execute(
                "UPDATE `_tables` SET `type` = 'auth' WHERE `name` = 'users' AND `type` != 'auth';",
                &[],
            )
            .await;
    }

    // 5. Introspect and sync existing physical database tables into _tables
    if let Ok(synced) = sync_existing_tables(pool).await {
        if !synced.is_empty() {
            info!(
                "Auto-synced {} existing physical database table(s) into collections: {:?}",
                synced.len(),
                synced
            );
        }
    }

    Ok(())
}

pub fn default_system_settings() -> Value {
    json!({
        "meta": {
            "appName": Env::get_or("APP_NAME", "PadiBase Studio"),
            "appUrl": format!("http://{}:{}", Env::get_or("APP_HOST", "127.0.0.1"), Env::get_or("APP_PORT", "8085")),
            "hideControls": false
        },
        "roles": [
            "admin",
            "user"
        ]
    })
}

/// Retrieve the list of active user roles configured in system settings.
pub async fn get_available_roles(pool: &DbPool) -> Vec<String> {
    if let Ok(settings) = get_system_settings(pool).await {
        if let Some(roles_val) = settings.get("roles").and_then(|v| v.as_array()) {
            let roles: Vec<String> = roles_val
                .iter()
                .filter_map(|r| r.as_str().map(|s| s.trim().to_lowercase()))
                .filter(|s| !s.is_empty())
                .collect();
            if !roles.is_empty() {
                return roles;
            }
        }
    }
    vec![
        "admin".to_string(),
        "user".to_string(),
    ]
}

/// Get system settings from in-memory tenant cache, falling back to database once.
pub async fn get_system_settings(pool: &DbPool) -> Result<Value> {
    if let Some(cached) = pool.get_cached_settings() {
        return Ok(cached);
    }
    let row = pool
        .fetch_optional(
            "SELECT `value` FROM `_params` WHERE `key` = 'settings'",
            &[],
        )
        .await?;

    let mut val = if let Some(r) = row {
        let val_str = json_get_str(&r, "value");
        serde_json::from_str::<Value>(&val_str).unwrap_or_else(|_| default_system_settings())
    } else {
        default_system_settings()
    };
    if let Some(obj) = val.as_object_mut() {
        obj.remove("smtp");
    }

    pool.set_cached_settings(val.clone());
    Ok(val)
}

/// Save system settings into database and IMMEDIATELY reload into in-memory cache.
pub async fn save_system_settings(pool: &DbPool, new_settings: Value) -> Result<Value> {
    let mut current = get_system_settings(pool).await.unwrap_or_else(|_| default_system_settings());
    if let (Some(curr_obj), Some(new_obj)) = (current.as_object_mut(), new_settings.as_object()) {
        for (k, v) in new_obj {
            if k == "meta" || k == "smtp" {
                if let (Some(curr_sub), Some(new_sub)) = (curr_obj.get_mut(k).and_then(|m| m.as_object_mut()), v.as_object()) {
                    for (sk, sv) in new_sub {
                        if sk == "events" {
                            if let (Some(curr_events), Some(new_events)) = (curr_sub.get_mut("events").and_then(|e| e.as_object_mut()), sv.as_object()) {
                                for (ek, ev) in new_events {
                                    curr_events.insert(ek.clone(), ev.clone());
                                }
                            } else {
                                curr_sub.insert(sk.clone(), sv.clone());
                            }
                        } else if sk == "templates" {
                            if let (Some(curr_tmpls), Some(new_tmpls)) = (curr_sub.get_mut("templates").and_then(|t| t.as_object_mut()), sv.as_object()) {
                                for (tk, tv) in new_tmpls {
                                    curr_tmpls.insert(tk.clone(), tv.clone());
                                }
                            } else {
                                curr_sub.insert(sk.clone(), sv.clone());
                            }
                        } else {
                            curr_sub.insert(sk.clone(), sv.clone());
                        }
                    }
                } else {
                    curr_obj.insert(k.clone(), v.clone());
                }
            } else {
                curr_obj.insert(k.clone(), v.clone());
            }
        }
    } else {
        current = new_settings;
    }

    let val_str = serde_json::to_string(&current).unwrap_or_else(|_| "{}".to_string());
    let sql = if pool.is_mysql() {
        "INSERT INTO `_params` (`key`, `value`) VALUES ('settings', ?) ON DUPLICATE KEY UPDATE `value` = VALUES(`value`)"
    } else {
        "INSERT INTO `_params` (`key`, `value`) VALUES ('settings', ?) ON CONFLICT(`key`) DO UPDATE SET `value` = excluded.`value`"
    };

    pool.execute(sql, &[Val::from(&val_str)]).await?;

    // Reload into memory cache immediately
    pool.set_cached_settings(current.clone());

    // Sync runtime APP_NAME if provided in settings
    if let Some(app_name) = current.get("meta").and_then(|m| m.get("appName")).and_then(|n| n.as_str()) {
        if !app_name.trim().is_empty() {
            Env::set("APP_NAME", app_name);
        }
    }

    Ok(current)
}

pub async fn save_collection_metadata(pool: &DbPool, col: &Collection) -> Result<()> {
    let schema_json = serde_json::to_string(&col.schema)?;
    let col_type = match col.collection_type {
        CollectionType::Base => "base",
        CollectionType::Auth => "auth",
        CollectionType::View => "view",
    };
    let realtime_int = if col.realtime { 1i64 } else { 0i64 };
    let auto_load_int = if col.auto_load_relations { 1i64 } else { 0i64 };
    let blameable_int = if col.blameable { 1i64 } else { 0i64 };

    let options_json = serde_json::json!({
        "resourceFields": col.resource_fields,
        "resourceRelations": col.resource_relations,
        "resourceRelationFields": col.resource_relation_fields,
        "hideForeignKeys": col.hide_foreign_keys,
        "listFields": col.list_fields,
        "allFields": col.all_fields,
        "viewFields": col.view_fields,
        "listRelations": col.list_relations,
        "allRelations": col.all_relations,
        "viewRelations": col.view_relations,
        "authOptions": col.auth_options,
    }).to_string();

    let sql = if pool.is_mysql() {
        r#"
        INSERT INTO `_tables` (`id`, `name`, `type`, `schema`, `realtime`, `autoLoadRelations`, `blameable`, `listRule`, `allRule`, `viewRule`, `createRule`, `updateRule`, `deleteRule`, `options`, `created`, `updated`)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        ON DUPLICATE KEY UPDATE
            `name` = VALUES(`name`),
            `type` = VALUES(`type`),
            `schema` = VALUES(`schema`),
            `realtime` = VALUES(`realtime`),
            `autoLoadRelations` = VALUES(`autoLoadRelations`),
            `blameable` = VALUES(`blameable`),
            `listRule` = VALUES(`listRule`),
            `allRule` = VALUES(`allRule`),
            `viewRule` = VALUES(`viewRule`),
            `createRule` = VALUES(`createRule`),
            `updateRule` = VALUES(`updateRule`),
            `deleteRule` = VALUES(`deleteRule`),
            `options` = VALUES(`options`),
            `updated` = VALUES(`updated`)
        "#
    } else {
        r#"
        INSERT INTO `_tables` (`id`, `name`, `type`, `schema`, `realtime`, `autoLoadRelations`, `blameable`, `listRule`, `allRule`, `viewRule`, `createRule`, `updateRule`, `deleteRule`, `options`, `created`, `updated`)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        ON CONFLICT(`id`) DO UPDATE SET
            `name` = excluded.`name`,
            `type` = excluded.`type`,
            `schema` = excluded.`schema`,
            `realtime` = excluded.`realtime`,
            `autoLoadRelations` = excluded.`autoLoadRelations`,
            `blameable` = excluded.`blameable`,
            `listRule` = excluded.`listRule`,
            `allRule` = excluded.`allRule`,
            `viewRule` = excluded.`viewRule`,
            `createRule` = excluded.`createRule`,
            `updateRule` = excluded.`updateRule`,
            `deleteRule` = excluded.`deleteRule`,
            `options` = excluded.`options`,
            `updated` = excluded.`updated`
        "#
    };

    pool.execute(
        sql,
        &[
            Val::from(&col.id),
            Val::from(&col.name),
            Val::from(col_type),
            Val::from(schema_json),
            Val::Int(realtime_int),
            Val::Int(auto_load_int),
            Val::Int(blameable_int),
            Val::from(col.list_rule.clone()),
            Val::from(col.all_rule.clone()),
            Val::from(col.view_rule.clone()),
            Val::from(col.create_rule.clone()),
            Val::from(col.update_rule.clone()),
            Val::from(col.delete_rule.clone()),
            Val::from(options_json),
            Val::from(&col.created),
            Val::from(&col.updated),
        ],
    )
    .await?;

    // Invalidate and update tenant in-memory cache
    pool.invalidate_schema_cache(&col.name);
    pool.invalidate_schema_cache(&col.id);
    pool.set_cached_table(col);

    // Immediately pre-warm introspected table metadata & relations into RAM
    let _ = get_table_metadata(pool, &col.name).await;
    let _ = get_table_relations(pool, &col.name).await;

    Ok(())
}

fn value_to_collection(r: &Value) -> Collection {
    let name = json_get_str(r, "name");
    let type_str = json_get_str(r, "type");
    let collection_type = match type_str.to_lowercase().as_str() {
        "auth" => CollectionType::Auth,
        "view" => CollectionType::View,
        _ => {
            if name.eq_ignore_ascii_case("users") {
                CollectionType::Auth
            } else {
                CollectionType::Base
            }
        }
    };

    let schema_raw = json_get_str(r, "schema");
    let schema = serde_json::from_str(&schema_raw).unwrap_or_default();

    let realtime = match json_get(r, "realtime") {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_i64().unwrap_or(1) != 0,
        Some(Value::String(s)) => s != "0" && !s.eq_ignore_ascii_case("false"),
        _ => true,
    };

    let auto_load_relations = match json_get(r, "autoLoadRelations").or_else(|| json_get(r, "auto_load_relations")) {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0) != 0,
        Some(Value::String(s)) => s == "1" || s.eq_ignore_ascii_case("true"),
        _ => false,
    };

    let blameable = match json_get(r, "blameable") {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0) != 0,
        Some(Value::String(s)) => s == "1" || s.eq_ignore_ascii_case("true"),
        _ => false,
    };

    let (resource_fields, resource_relations, resource_relation_fields, hide_foreign_keys, list_fields, all_fields, view_fields, list_relations, all_relations, view_relations, auth_options) = {
        let opts_val = json_get(r, "options").and_then(|v| {
            if let Value::String(s) = v {
                serde_json::from_str::<Value>(s).ok()
            } else if v.is_object() {
                Some(v.clone())
            } else {
                None
            }
        });

        let extract_vec = |key: &str| -> Option<Vec<String>> {
            if let Some(ref opts) = opts_val {
                if let Some(arr) = opts.get(key).and_then(|v| v.as_array()) {
                    return Some(arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect());
                }
            }
            if let Some(arr) = json_get(r, key).and_then(|v| v.as_array()) {
                return Some(arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect());
            }
            None
        };

        let extract_map = |key: &str| -> Option<std::collections::HashMap<String, Vec<String>>> {
            let parse_obj = |obj: &serde_json::Map<String, serde_json::Value>| -> Option<std::collections::HashMap<String, Vec<String>>> {
                let mut map = std::collections::HashMap::new();
                for (k, v) in obj {
                    if let Some(arr) = v.as_array() {
                        let fields: Vec<String> = arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect();
                        if !fields.is_empty() {
                            map.insert(k.clone(), fields);
                        }
                    }
                }
                if !map.is_empty() { Some(map) } else { None }
            };

            if let Some(ref opts) = opts_val {
                if let Some(obj) = opts.get(key).and_then(|v| v.as_object()) {
                    if let Some(m) = parse_obj(obj) {
                        return Some(m);
                    }
                }
            }
            if let Some(obj) = json_get(r, key).and_then(|v| v.as_object()) {
                if let Some(m) = parse_obj(obj) {
                    return Some(m);
                }
            }
            None
        };

        let auth_options: Option<crate::core::schema::AuthOptions> = opts_val
            .as_ref()
            .and_then(|opts| opts.get("authOptions").or_else(|| opts.get("auth_options")))
            .and_then(|v| {
                if v.is_null() {
                    None
                } else {
                    serde_json::from_value(v.clone()).ok()
                }
            });

        let hide_foreign_keys = opts_val
            .as_ref()
            .and_then(|opts| opts.get("hideForeignKeys").or_else(|| opts.get("hide_foreign_keys")))
            .map(|v| match v {
                Value::Bool(b) => *b,
                Value::Number(n) => n.as_i64().unwrap_or(0) != 0,
                Value::String(s) => s == "1" || s.eq_ignore_ascii_case("true"),
                _ => false,
            })
            .unwrap_or(false);

        (
            extract_vec("resourceFields").or_else(|| extract_vec("resource_fields")),
            extract_vec("resourceRelations").or_else(|| extract_vec("resource_relations")),
            extract_map("resourceRelationFields").or_else(|| extract_map("resource_relation_fields")),
            hide_foreign_keys,
            extract_vec("listFields"),
            extract_vec("allFields"),
            extract_vec("viewFields"),
            extract_vec("listRelations"),
            extract_vec("allRelations"),
            extract_vec("viewRelations"),
            auth_options,
        )
    };

    Collection {
        id: json_get_str(r, "id"),
        name: json_get_str(r, "name"),
        collection_type,
        schema,
        realtime,
        auto_load_relations,
        blameable,
        list_rule: json_get_opt_str(r, "listRule"),
        all_rule: json_get_opt_str(r, "allRule"),
        view_rule: json_get_opt_str(r, "viewRule"),
        create_rule: json_get_opt_str(r, "createRule"),
        update_rule: json_get_opt_str(r, "updateRule"),
        delete_rule: json_get_opt_str(r, "deleteRule"),
        resource_fields,
        resource_relations,
        resource_relation_fields,
        hide_foreign_keys,
        list_fields,
        all_fields,
        view_fields,
        list_relations,
        all_relations,
        view_relations,
        auth_options,
        created: json_get_str(r, "created"),
        updated: json_get_str(r, "updated"),
    }
}

pub async fn get_collection_by_name_or_id(
    pool: &DbPool,
    name_or_id: &str,
) -> Result<Option<Collection>> {
    // Fast path: Check tenant in-memory cache first (positive then negative)
    if let Some(col) = pool.get_cached_table(name_or_id) {
        return Ok(Some(col));
    }
    if let Ok(missing) = pool.cache.missing_tables.read() {
        if missing.contains(name_or_id) {
            return Ok(None);
        }
    }

    let row = pool
        .fetch_optional(
            r#"
            SELECT `id`, `name`, `type`, `schema`, `realtime`, `autoLoadRelations`, `blameable`, `listRule`, `allRule`, `viewRule`, `createRule`, `updateRule`, `deleteRule`, `options`, `created`, `updated`
            FROM `_tables`
            WHERE `id` = ? OR `name` = ?
            "#,
            &[Val::from(name_or_id), Val::from(name_or_id)],
        )
        .await?;

    let col_opt = row.as_ref().map(value_to_collection);
    if let Some(ref col) = col_opt {
        pool.set_cached_table(col);
    } else if let Ok(mut missing) = pool.cache.missing_tables.write() {
        missing.insert(name_or_id.to_string());
    }

    Ok(col_opt)
}

/// Pre-warm table metadata & relation caches into RAM in the background at server startup
/// so the first user requests do not pay `information_schema` cold-start queries.
pub async fn prewarm_schema_cache(pool: &DbPool) {
    if let Ok(cols) = list_collections(pool).await {
        let count = cols.len();
        for c in &cols {
            let _ = get_table_metadata(pool, &c.name).await;
            let _ = get_table_relations(pool, &c.name).await;
        }
        tracing::info!("Schema cache prewarmed ({} tables)", count);
    }
}

pub async fn list_collections(pool: &DbPool) -> Result<Vec<Collection>> {
    pool.maybe_expire_cache();
    if let Ok(list_guard) = pool.cache.tables_list.read() {
        if let Some(ref cached_list) = *list_guard {
            return Ok(cached_list.clone());
        }
    }

    let rows = pool
        .fetch_all(
            r#"
            SELECT `id`, `name`, `type`, `schema`, `realtime`, `autoLoadRelations`, `blameable`, `listRule`, `allRule`, `viewRule`, `createRule`, `updateRule`, `deleteRule`, `options`, `created`, `updated`
            FROM `_tables`
            ORDER BY `name` ASC
            "#,
            &[],
        )
        .await?;

    let mut list: Vec<Collection> = rows.iter().map(value_to_collection).collect();
    list.sort_by(|a, b| {
        if a.name == "users" {
            std::cmp::Ordering::Less
        } else if b.name == "users" {
            std::cmp::Ordering::Greater
        } else if a.collection_type == crate::core::schema::CollectionType::Auth
            && b.collection_type != crate::core::schema::CollectionType::Auth
        {
            std::cmp::Ordering::Less
        } else if a.collection_type != crate::core::schema::CollectionType::Auth
            && b.collection_type == crate::core::schema::CollectionType::Auth
        {
            std::cmp::Ordering::Greater
        } else {
            a.name.cmp(&b.name)
        }
    });
    // Cache all collections in tenant memory
    if let Ok(mut cache) = pool.cache.tables.write() {
        for col in &list {
            cache.insert(col.id.clone(), col.clone());
            cache.insert(col.name.clone(), col.clone());
        }
    }
    if let Ok(mut list_guard) = pool.cache.tables_list.write() {
        *list_guard = Some(list.clone());
    }
    Ok(list)
}

pub async fn delete_collection(pool: &DbPool, name_or_id: &str) -> Result<bool> {
    let col = match get_collection_by_name_or_id(pool, name_or_id).await? {
        Some(c) => c,
        None => return Ok(false),
    };
    if !crate::core::schema::is_safe_identifier(&col.name) {
        anyhow::bail!("Unsafe collection table name");
    }

    pool.invalidate_schema_cache(&col.name);
    pool.invalidate_schema_cache(&col.id);

    let sql = format!("DROP TABLE IF EXISTS `{}`;", col.name);
    pool.execute(&sql, &[]).await?;

    pool.execute(
        "DELETE FROM `_tables` WHERE `id` = ?",
        &[Val::from(&col.id)],
    )
    .await?;

    Ok(true)
}

/// Rename a collection's physical table and metadata. Relation fields in other
/// collections that point to the old name (`options.targetTable`) are re-pointed.
/// `new_name` must already be validated by the caller.
pub async fn rename_collection(pool: &DbPool, name_or_id: &str, new_name: &str) -> Result<Collection> {
    if !crate::core::schema::is_safe_identifier(new_name) {
        anyhow::bail!("Unsafe target collection name");
    }
    let mut col = get_collection_by_name_or_id(pool, name_or_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Collection not found"))?;
    if !crate::core::schema::is_safe_identifier(&col.name) {
        anyhow::bail!("Unsafe source collection name");
    }
    let old_name = col.name.clone();
    if old_name == new_name {
        return Ok(col);
    }

    let sql = format!("ALTER TABLE `{}` RENAME TO `{}`;", old_name, new_name);
    pool.execute(&sql, &[]).await?;

    col.name = new_name.to_string();
    col.updated = chrono::Utc::now().to_rfc3339();
    save_collection_metadata(pool, &col).await?;

    // Re-point relation fields in other collections.
    pool.clear_all_schema_cache();
    for mut other in list_collections(pool).await? {
        if other.id == col.id {
            continue;
        }
        let mut changed = false;
        for f in other.schema.iter_mut() {
            if let Some(obj) = f.options.as_object_mut() {
                if obj.get("targetTable").and_then(|v| v.as_str()) == Some(old_name.as_str()) {
                    obj.insert("targetTable".into(), serde_json::Value::String(new_name.to_string()));
                    changed = true;
                }
            }
        }
        if changed {
            save_collection_metadata(pool, &other).await?;
        }
    }

    pool.clear_all_schema_cache();
    Ok(col)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntrospectedColumn {
    pub name: String,
    pub data_type: String,
    pub column_type: String,
    pub is_nullable: bool,
    pub is_unique: bool,
    pub is_pk: bool,
    pub is_auto_increment: bool,
    pub default_value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableMetadata {
    pub table_name: String,
    pub pk_column: String,
    pub pk_is_int: bool,
    pub pk_is_auto_increment: bool,
    pub has_created: bool,
    pub has_updated: bool,
    pub has_created_at: bool,
    pub has_updated_at: bool,
    pub has_created_by: bool,
    pub has_updated_by: bool,
    pub has_collection_id: bool,
    pub has_collection_name: bool,
    pub columns: Vec<IntrospectedColumn>,
}

impl TableMetadata {
    pub fn from_columns(table_name: &str, cols: Vec<IntrospectedColumn>) -> Self {
        let mut pk_col = None;
        let mut pk_is_int = false;
        let mut pk_is_auto_inc = false;

        for c in &cols {
            if c.is_pk {
                pk_col = Some(c.name.clone());
                let t = c.data_type.to_lowercase();
                let ct = c.column_type.to_lowercase();
                pk_is_int = t.contains("int") || ct.contains("int") || t.contains("serial");
                pk_is_auto_inc = c.is_auto_increment;
                break;
            }
        }

        // Fallback jika tidak ada deklarasi explicit PK
        if pk_col.is_none() {
            if let Some(c) = cols.iter().find(|c| c.name.eq_ignore_ascii_case("id")) {
                pk_col = Some(c.name.clone());
                let t = c.data_type.to_lowercase();
                let ct = c.column_type.to_lowercase();
                pk_is_int = t.contains("int") || ct.contains("int") || t.contains("serial");
                pk_is_auto_inc = c.is_auto_increment;
            } else if let Some(first) = cols.first() {
                pk_col = Some(first.name.clone());
                let t = first.data_type.to_lowercase();
                let ct = first.column_type.to_lowercase();
                pk_is_int = t.contains("int") || ct.contains("int") || t.contains("serial");
                pk_is_auto_inc = first.is_auto_increment;
            }
        }

        let pk_column = pk_col.unwrap_or_else(|| "id".to_string());
        let has_col = |name: &str| cols.iter().any(|c| c.name.eq_ignore_ascii_case(name));

        Self {
            table_name: table_name.to_string(),
            pk_column,
            pk_is_int,
            pk_is_auto_increment: pk_is_auto_inc,
            has_created: has_col("created"),
            has_updated: has_col("updated"),
            has_created_at: has_col("created_at"),
            has_updated_at: has_col("updated_at"),
            has_created_by: has_col("created_by") || has_col("createdBy"),
            has_updated_by: has_col("updated_by") || has_col("updatedBy"),
            has_collection_id: has_col("collectionId") || has_col("collection_id"),
            has_collection_name: has_col("collectionName") || has_col("collection_name"),
            columns: cols,
        }
    }

    pub fn has_column(&self, name: &str) -> bool {
        self.columns.iter().any(|c| c.name.eq_ignore_ascii_case(name))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedRelation {
    pub column: String,          // e.g. "siswa_id"
    pub relation_name: String,   // e.g. "siswa"
    pub target_table: String,    // e.g. "siswa" or "siswas"
    pub target_pk: String,       // e.g. "id"
    pub display_col: String,     // e.g. "nama" or "name"
}

/// Pick appropriate display column for a table (e.g. nama, name, title, username) matching Padi Rust
pub fn pick_display_column(target_tbl: &str, target_cols: &[String]) -> String {
    let is_user_table = target_tbl == "users" || target_tbl.ends_with("_users");
    if is_user_table && target_cols.iter().any(|c| c.eq_ignore_ascii_case("username")) {
        return "username".to_string();
    }

    let candidates = [
        "name",
        "nama",
        "pen_name",
        "username",
        "title",
        "judul",
        "display_name",
        "full_name",
        "first_name",
        "nickname",
        "label",
        "caption",
        "content",
        "body",
        "message",
        "code",
        "slug",
        "email",
        "description",
    ];
    for cand in candidates {
        if let Some(col) = target_cols.iter().find(|c| c.eq_ignore_ascii_case(cand)) {
            return col.clone();
        }
    }

    if let Some(col) = target_cols.iter().find(|c| {
        let l = c.to_ascii_lowercase();
        (l.ends_with("_name") || l.ends_with("_title") || l.ends_with("_label"))
            && !l.contains("file") && !l.contains("image") && !l.contains("icon")
    }) {
        return col.clone();
    }

    if let Some(col) = target_cols.iter().find(|c| !c.eq_ignore_ascii_case("id") && !c.ends_with("_id")) {
        return col.clone();
    }

    "id".to_string()
}

/// Detect foreign key relations across SQLite, PostgreSQL, and MySQL/MariaDB with convention fallbacks.
pub async fn get_table_relations(pool: &DbPool, table_name: &str) -> Result<Vec<DetectedRelation>> {
    if !crate::core::schema::is_safe_identifier(table_name) {
        return Ok(Vec::new());
    }
    // Fast path: Check tenant in-memory relations cache first
    if let Some(rels) = pool.get_cached_relations(table_name) {
        return Ok(rels);
    }

    let mut relations = Vec::new();
    let mut handled_cols = std::collections::HashSet::new();

    // 1. Check physical database foreign keys
    let fk_rows = if pool.is_sqlite() {
        let sql = format!("PRAGMA foreign_key_list(`{}`);", table_name);
        pool.fetch_all(&sql, &[]).await.unwrap_or_default()
    } else if pool.is_postgres() {
        let sql = r#"
            SELECT kcu.column_name AS "from", ccu.table_name AS "table", ccu.column_name AS "to"
            FROM information_schema.table_constraints AS tc
            JOIN information_schema.key_column_usage AS kcu 
              ON tc.constraint_name = kcu.constraint_name AND tc.table_schema = kcu.table_schema
            JOIN information_schema.constraint_column_usage AS ccu 
              ON ccu.constraint_name = tc.constraint_name AND ccu.table_schema = tc.table_schema
            WHERE tc.constraint_type = 'FOREIGN KEY' AND tc.table_name = ?
        "#;
        pool.fetch_all(sql, &[Val::from(table_name)]).await.unwrap_or_default()
    } else {
        // MySQL / MariaDB
        let sql = r#"
            SELECT COLUMN_NAME AS `from`, REFERENCED_TABLE_NAME AS `table`, REFERENCED_COLUMN_NAME AS `to`
            FROM INFORMATION_SCHEMA.KEY_COLUMN_USAGE
            WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? AND REFERENCED_TABLE_NAME IS NOT NULL
        "#;
        pool.fetch_all(sql, &[Val::from(table_name)]).await.unwrap_or_default()
    };

    for r in fk_rows {
        let from_col = json_get_str(&r, "from");
        let from_col = if from_col.is_empty() { json_get_str(&r, "FROM") } else { from_col };
        let target_tbl = json_get_str(&r, "table");
        let target_tbl = if target_tbl.is_empty() { json_get_str(&r, "TABLE") } else { target_tbl };
        let to_col = json_get_str(&r, "to");
        let to_col = if to_col.is_empty() { json_get_str(&r, "TO") } else { to_col };
        let to_col = if to_col.is_empty() { "id".to_string() } else { to_col };

        if !from_col.is_empty() && !target_tbl.is_empty() {
            let rel_name = if let Some(stripped) = from_col.strip_suffix("_id") {
                stripped.to_string()
            } else if let Some(stripped) = from_col.strip_suffix("Id") {
                stripped.to_string()
            } else if from_col == "id" {
                target_tbl.clone()
            } else {
                from_col.clone()
            };

            let target_cols: Vec<String> = get_table_metadata(pool, &target_tbl)
                .await
                .map(|m| m.columns.into_iter().map(|c| c.name).collect())
                .unwrap_or_default();
            let display_col = pick_display_column(&target_tbl, &target_cols);

            relations.push(DetectedRelation {
                column: from_col.clone(),
                relation_name: rel_name,
                target_table: target_tbl,
                target_pk: to_col,
                display_col,
            });
            handled_cols.insert(from_col);
        }
    }

    // 2. Check explicit schema relation definitions from collection schema metadata
    if let Ok(Some(col_def)) = get_collection_by_name_or_id(pool, table_name).await {
        for field in &col_def.schema {
            if (field.field_type == FieldType::Relation || field.options.get("targetTable").is_some())
                && !handled_cols.contains(&field.name)
            {
                let opt_target = field
                    .options
                    .get("targetTable")
                    .or_else(|| field.options.get("collectionId"))
                    .and_then(|v| v.as_str());

                if let Some(target_tbl) = opt_target {
                    if !target_tbl.is_empty() {
                        let target_pk = field
                            .options
                            .get("targetField")
                            .and_then(|v| v.as_str())
                            .unwrap_or("id")
                            .to_string();

                        let rel_name = if let Some(stripped) = field.name.strip_suffix("_id") {
                            stripped.to_string()
                        } else if let Some(stripped) = field.name.strip_suffix("Id") {
                            stripped.to_string()
                        } else {
                            field.name.clone()
                        };

                        let target_cols: Vec<String> = get_table_metadata(pool, target_tbl)
                            .await
                            .map(|m| m.columns.into_iter().map(|c| c.name).collect())
                            .unwrap_or_default();
                        let display_col = pick_display_column(target_tbl, &target_cols);

                        relations.push(DetectedRelation {
                            column: field.name.clone(),
                            relation_name: rel_name,
                            target_table: target_tbl.to_string(),
                            target_pk,
                            display_col,
                        });
                        handled_cols.insert(field.name.clone());
                    }
                }
            }
        }
    }

    // 3. Convention Fallback (e.g. siswa_id -> siswa / siswas)
    let current_cols: Vec<String> = get_table_metadata(pool, table_name)
        .await
        .map(|m| m.columns.into_iter().map(|c| c.name).collect())
        .unwrap_or_default();

    let unhandled_candidates: Vec<(String, String)> = current_cols
        .into_iter()
        .filter(|col| !handled_cols.contains(col))
        .filter_map(|col| {
            let cand_name = if let Some(stripped) = col.strip_suffix("_id") {
                Some(stripped)
            } else if let Some(stripped) = col.strip_suffix("Id") {
                Some(stripped)
            } else {
                None
            };
            cand_name.map(|b| (col.clone(), b.to_string()))
        })
        .collect();

    if !unhandled_candidates.is_empty() {
        let all_tables = list_physical_tables(pool).await.unwrap_or_default();

        for (col, base_name) in unhandled_candidates {
            let matched_tbl = all_tables.iter().find(|t| {
                t.eq_ignore_ascii_case(&base_name)
                    || t.eq_ignore_ascii_case(&format!("{}s", base_name))
                    || t.eq_ignore_ascii_case(&format!("{}es", base_name))
            });

            if let Some(target_tbl) = matched_tbl {
                let target_meta = get_table_metadata(pool, target_tbl).await.ok();
                let target_cols: Vec<String> = target_meta
                    .as_ref()
                    .map(|m| m.columns.iter().map(|c| c.name.clone()).collect())
                    .unwrap_or_default();
                let target_pk = target_meta.map(|m| m.pk_column).unwrap_or_else(|| "id".to_string());
                let display_col = pick_display_column(target_tbl, &target_cols);

                relations.push(DetectedRelation {
                    column: col.clone(),
                    relation_name: base_name,
                    target_table: target_tbl.clone(),
                    target_pk,
                    display_col,
                });
                handled_cols.insert(col);
            }
        }
    }

    pool.set_cached_relations(table_name, relations.clone());
    Ok(relations)
}

/// Get complete table metadata (all fields + primary key information) for any supported database engine.
pub async fn get_table_metadata(pool: &DbPool, table_name: &str) -> Result<TableMetadata> {
    // Fast path: Check tenant in-memory metadata cache first
    if let Some(meta) = pool.get_cached_metadata(table_name) {
        return Ok(meta);
    }

    let cols = introspect_table_columns(pool, table_name).await?;
    let meta = TableMetadata::from_columns(table_name, cols);
    pool.set_cached_metadata(table_name, meta.clone());
    Ok(meta)
}

/// List all physical tables in the current database, excluding internal tables starting with `_`.
pub async fn list_physical_tables(pool: &DbPool) -> Result<Vec<String>> {
    let sql = if pool.is_sqlite() {
        "SELECT name FROM sqlite_master WHERE type IN ('table', 'view') AND name NOT LIKE 'sqlite_%' ORDER BY name ASC;"
    } else if pool.is_postgres() {
        "SELECT table_name FROM information_schema.tables WHERE table_schema = 'public' AND table_type IN ('BASE TABLE', 'VIEW') ORDER BY table_name ASC;"
    } else {
        // MySQL / MariaDB
        "SELECT table_name FROM information_schema.tables WHERE table_schema = DATABASE() AND table_type IN ('BASE TABLE', 'VIEW') ORDER BY table_name ASC;"
    };

    let rows = pool.fetch_all(sql, &[]).await?;
    let mut tables = Vec::new();
    for row in rows {
        let name = json_get_str(&row, "name");
        let name = if name.is_empty() {
            json_get_str(&row, "table_name")
        } else {
            name
        };
        let name = if name.is_empty() {
            json_get_str(&row, "TABLE_NAME")
        } else {
            name
        };
        if !name.is_empty() && !name.starts_with('_') {
            tables.push(name);
        }
    }
    Ok(tables)
}

/// Introspect detailed column info for a table across SQLite, PostgreSQL, and MySQL/MariaDB.
pub async fn introspect_table_columns(pool: &DbPool, table_name: &str) -> Result<Vec<IntrospectedColumn>> {
    if !crate::core::schema::is_safe_identifier(table_name) {
        anyhow::bail!("Unsafe table identifier");
    }
    let mut columns = Vec::new();

    if pool.is_sqlite() {
        let pragma_sql = format!("PRAGMA table_info(`{}`);", table_name);
        let rows = pool.fetch_all(&pragma_sql, &[]).await?;
        for r in rows {
            let name = json_get_str(&r, "name");
            if name.is_empty() {
                continue;
            }
            let data_type = json_get_str(&r, "type").to_lowercase();
            let notnull = json_get_i64(&r, "notnull") == 1;
            let pk = json_get_i64(&r, "pk") > 0;
            let is_auto_inc = pk && (data_type.contains("int"));
            let dflt = json_get_opt_str(&r, "dflt_value");
            columns.push(IntrospectedColumn {
                name,
                data_type: data_type.clone(),
                column_type: data_type,
                is_nullable: !notnull,
                is_unique: false,
                is_pk: pk,
                is_auto_increment: is_auto_inc,
                default_value: dflt,
            });
        }
    } else if pool.is_postgres() {
        let rows = pool
            .fetch_all(
                r#"
                SELECT 
                    c.column_name, 
                    c.data_type, 
                    c.udt_name, 
                    c.character_maximum_length,
                    c.is_nullable, 
                    c.column_default,
                    CASE WHEN tc.constraint_type = 'PRIMARY KEY' THEN 1 ELSE 0 END AS is_pk,
                    CASE 
                        WHEN c.column_default LIKE 'nextval(%' 
                             OR c.data_type IN ('smallserial', 'serial', 'bigserial') 
                             OR c.is_identity = 'YES' THEN 1 
                        ELSE 0 
                    END AS is_auto_inc
                FROM information_schema.columns c
                LEFT JOIN information_schema.key_column_usage kcu
                    ON c.table_schema = kcu.table_schema
                    AND c.table_name = kcu.table_name
                    AND c.column_name = kcu.column_name
                LEFT JOIN information_schema.table_constraints tc
                    ON kcu.table_schema = tc.table_schema
                    AND kcu.table_name = tc.table_name
                    AND kcu.constraint_name = tc.constraint_name
                    AND tc.constraint_type = 'PRIMARY KEY'
                WHERE c.table_schema = 'public' AND c.table_name = ?
                ORDER BY c.ordinal_position ASC
                "#,
                &[Val::from(table_name)],
            )
            .await?;
        for r in rows {
            let name = json_get_str(&r, "column_name");
            if name.is_empty() {
                continue;
            }
            let data_type = json_get_str(&r, "data_type").to_lowercase();
            let raw_udt = json_get_str(&r, "udt_name").to_lowercase();
            let char_max_len = json_get_i64(&r, "character_maximum_length");
            let col_type = if char_max_len > 0 && (raw_udt == "varchar" || raw_udt == "bpchar") {
                let base = if raw_udt == "bpchar" { "char" } else { "varchar" };
                format!("{}({})", base, char_max_len)
            } else {
                raw_udt
            };
            let is_nullable = json_get_str(&r, "is_nullable").eq_ignore_ascii_case("YES");
            let dflt = json_get_opt_str(&r, "column_default");
            let is_pk = json_get_i64(&r, "is_pk") > 0;
            let is_auto_inc = json_get_i64(&r, "is_auto_inc") > 0;

            columns.push(IntrospectedColumn {
                name,
                data_type,
                column_type: col_type,
                is_nullable,
                is_unique: false,
                is_pk,
                is_auto_increment: is_auto_inc,
                default_value: dflt,
            });
        }
    } else {
        // MySQL / MariaDB
        let rows = pool
            .fetch_all(
                r#"
                SELECT COLUMN_NAME, DATA_TYPE, COLUMN_TYPE, IS_NULLABLE, COLUMN_KEY, EXTRA, COLUMN_DEFAULT
                FROM information_schema.columns
                WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ?
                ORDER BY ORDINAL_POSITION ASC
                "#,
                &[Val::from(table_name)],
            )
            .await?;
        for r in rows {
            let name = json_get_str(&r, "COLUMN_NAME");
            let name = if name.is_empty() {
                json_get_str(&r, "column_name")
            } else {
                name
            };
            if name.is_empty() {
                continue;
            }
            let data_type = json_get_str(&r, "DATA_TYPE").to_lowercase();
            let data_type = if data_type.is_empty() {
                json_get_str(&r, "data_type").to_lowercase()
            } else {
                data_type
            };
            let col_type = json_get_str(&r, "COLUMN_TYPE").to_lowercase();
            let col_type = if col_type.is_empty() {
                json_get_str(&r, "column_type").to_lowercase()
            } else {
                col_type
            };
            let is_nullable_str = json_get_str(&r, "IS_NULLABLE");
            let is_nullable_str = if is_nullable_str.is_empty() {
                json_get_str(&r, "is_nullable")
            } else {
                is_nullable_str
            };
            let col_key = json_get_str(&r, "COLUMN_KEY");
            let col_key = if col_key.is_empty() {
                json_get_str(&r, "column_key")
            } else {
                col_key
            };
            let extra = json_get_str(&r, "EXTRA").to_lowercase();
            let extra = if extra.is_empty() {
                json_get_str(&r, "extra").to_lowercase()
            } else {
                extra
            };
            let dflt = json_get_opt_str(&r, "COLUMN_DEFAULT");
            let dflt = if dflt.is_none() {
                json_get_opt_str(&r, "column_default")
            } else {
                dflt
            };

            let is_nullable = is_nullable_str.eq_ignore_ascii_case("YES");
            let is_unique = col_key.eq_ignore_ascii_case("UNI");
            let is_pk = col_key.eq_ignore_ascii_case("PRI");
            let is_auto_inc = extra.contains("auto_increment");

            columns.push(IntrospectedColumn {
                name,
                data_type,
                column_type: col_type,
                is_nullable,
                is_unique,
                is_pk,
                is_auto_increment: is_auto_inc,
                default_value: dflt,
            });
        }
    }
    Ok(columns)
}

/// Introspect existing column names for a table across SQLite, PostgreSQL, and MySQL/MariaDB.
pub async fn get_existing_table_columns(pool: &DbPool, table_name: &str) -> Result<Vec<String>> {
    let cols = introspect_table_columns(pool, table_name).await?;
    Ok(cols.into_iter().map(|c| c.name).collect())
}

fn extract_sql_type_options(col: &IntrospectedColumn) -> (Option<String>, Option<u64>) {
    let raw = if !col.column_type.trim().is_empty() {
        col.column_type.trim()
    } else {
        col.data_type.trim()
    };
    if raw.is_empty() {
        return (None, None);
    }
    let upper = raw.to_ascii_uppercase();
    // Parse N from VARCHAR(N), CHAR(N), or CHARACTER VARYING(N)
    let length = if upper.starts_with("VARCHAR(")
        || upper.starts_with("CHAR(")
        || upper.starts_with("CHARACTER VARYING(")
    {
        upper
            .split_once('(')
            .and_then(|(_, rest)| rest.split(')').next())
            .and_then(|num| num.trim().parse::<u64>().ok())
    } else {
        None
    };
    (Some(upper), length)
}

pub fn map_column_to_schema_field(col: &IntrospectedColumn) -> SchemaField {
    let type_lower = col.data_type.to_lowercase();
    let col_type_lower = col.column_type.to_lowercase();
    let name_lower = col.name.to_lowercase();

    let field_type = if col_type_lower.contains("tinyint(1)")
        || type_lower == "bool"
        || type_lower == "boolean"
        || name_lower == "verified"
        || name_lower == "emailvisibility"
        || name_lower == "email_visibility"
        || name_lower.starts_with("is_")
        || name_lower.starts_with("has_")
    {
        FieldType::Bool
    } else if type_lower.contains("int")
        || type_lower.contains("float")
        || type_lower.contains("double")
        || type_lower.contains("decimal")
        || type_lower.contains("numeric")
        || type_lower.contains("real")
    {
        FieldType::Number
    } else if type_lower.contains("json") {
        FieldType::Json
    } else if type_lower.contains("date") || type_lower.contains("time") || type_lower.contains("year") {
        FieldType::Date
    } else if name_lower.contains("email") {
        FieldType::Email
    } else if name_lower.contains("url") || name_lower.contains("website") {
        FieldType::Url
    } else {
        FieldType::Text
    };

    let required = !col.is_nullable && col.default_value.is_none() && !col.is_pk;
    let mut opts = serde_json::Map::new();
    let (sql_type_opt, length_opt) = extract_sql_type_options(col);
    if let Some(st) = sql_type_opt {
        opts.insert("sqlType".to_string(), serde_json::Value::String(st));
    }
    if let Some(len) = length_opt {
        opts.insert("length".to_string(), serde_json::json!(len));
    }

    SchemaField {
        name: col.name.clone(),
        field_type,
        required,
        unique: col.is_unique,
        options: serde_json::Value::Object(opts),
    }
}

/// Returns `true` if `name` is a built-in system/audit column managed automatically by PadiBase.
pub fn is_system_schema_field(name: &str) -> bool {
    matches!(
        name.trim().to_ascii_lowercase().as_str(),
        "id" | "created" | "updated" | "created_at" | "updated_at" | "created_by" | "updated_by"
    )
}

/// Automatically inspect physical tables in the database and synchronize them into `_collections`.
/// Fetch physical database foreign keys only (no convention fallback) for schema sync.
async fn introspect_physical_foreign_keys(
    pool: &DbPool,
    table_name: &str,
) -> Vec<(String, String, String)> {
    let fk_rows = if pool.is_sqlite() {
        let sql = format!("PRAGMA foreign_key_list(`{}`);", table_name);
        pool.fetch_all(&sql, &[]).await.unwrap_or_default()
    } else if pool.is_postgres() {
        let sql = r#"
            SELECT kcu.column_name AS "from", ccu.table_name AS "table", ccu.column_name AS "to"
            FROM information_schema.table_constraints AS tc
            JOIN information_schema.key_column_usage AS kcu
              ON tc.constraint_name = kcu.constraint_name AND tc.table_schema = kcu.table_schema
            JOIN information_schema.constraint_column_usage AS ccu
              ON ccu.constraint_name = tc.constraint_name AND ccu.table_schema = tc.table_schema
            WHERE tc.constraint_type = 'FOREIGN KEY' AND tc.table_name = ?
        "#;
        pool.fetch_all(sql, &[Val::from(table_name)]).await.unwrap_or_default()
    } else {
        // MySQL / MariaDB
        let sql = r#"
            SELECT COLUMN_NAME AS `from`, REFERENCED_TABLE_NAME AS `table`, REFERENCED_COLUMN_NAME AS `to`
            FROM INFORMATION_SCHEMA.KEY_COLUMN_USAGE
            WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? AND REFERENCED_TABLE_NAME IS NOT NULL
        "#;
        pool.fetch_all(sql, &[Val::from(table_name)]).await.unwrap_or_default()
    };

    let mut result = Vec::new();
    for r in fk_rows {
        let from_col = json_get_str(&r, "from");
        let from_col = if from_col.is_empty() { json_get_str(&r, "FROM") } else { from_col };
        let target_tbl = json_get_str(&r, "table");
        let target_tbl = if target_tbl.is_empty() { json_get_str(&r, "TABLE") } else { target_tbl };
        let to_col = json_get_str(&r, "to");
        let to_col = if to_col.is_empty() { json_get_str(&r, "TO") } else { to_col };
        let to_col = if to_col.is_empty() { "id".to_string() } else { to_col };
        if !from_col.is_empty() && !target_tbl.is_empty() {
            result.push((from_col, target_tbl, to_col));
        }
    }
    result
}

fn apply_fk_to_schema_field(field: &mut SchemaField, target_table: &str, target_field: &str) -> bool {
    let mut changed = false;
    if field.field_type != FieldType::Relation {
        field.field_type = FieldType::Relation;
        changed = true;
    }
    if !field.options.is_object() {
        field.options = serde_json::json!({});
    }
    if let Some(obj) = field.options.as_object_mut() {
        let existing_target = obj
            .get("targetTable")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if existing_target.is_empty() || !existing_target.eq_ignore_ascii_case(target_table) {
            obj.insert("targetTable".into(), serde_json::Value::String(target_table.to_string()));
            changed = true;
        }
        let existing_pk = obj
            .get("targetField")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if existing_pk.is_empty() || !existing_pk.eq_ignore_ascii_case(target_field) {
            obj.insert("targetField".into(), serde_json::Value::String(target_field.to_string()));
            changed = true;
        }
        if obj.get("sqlType").and_then(|v| v.as_str()) != Some("FOREIGN KEY") {
            obj.insert("sqlType".into(), serde_json::Value::String("FOREIGN KEY".to_string()));
            changed = true;
        }
    }
    changed
}

pub async fn sync_existing_tables(pool: &DbPool) -> Result<Vec<String>> {
    let tables = list_physical_tables(pool).await?;
    let mut synced_tables = Vec::new();
    let now = chrono::Utc::now().to_rfc3339();

    for table_name in &tables {
        let cols = introspect_table_columns(pool, table_name).await?;
        if cols.is_empty() {
            continue;
        }
        let physical_fks = introspect_physical_foreign_keys(pool, table_name).await;

        // Check if collection already exists in _collections
        if let Ok(Some(mut existing_col)) = get_collection_by_name_or_id(pool, table_name).await {
            let mut schema_updated = false;
            let before_len = existing_col.schema.len();
            existing_col.schema.retain(|f| !is_system_schema_field(&f.name));
            if existing_col.schema.len() != before_len {
                schema_updated = true;
            }
            let mut has_email = false;
            let mut has_password = false;
            for col_info in &cols {
                let col_name_lower = col_info.name.to_lowercase();
                if col_name_lower == "email" {
                    has_email = true;
                }
                if col_name_lower.contains("password") {
                    has_password = true;
                }
                if is_system_schema_field(&col_info.name) {
                    continue;
                }
                if let Some(existing_field) = existing_col
                    .schema
                    .iter_mut()
                    .find(|f| f.name.eq_ignore_ascii_case(&col_info.name))
                {
                    if existing_field.field_type != FieldType::Relation {
                        let (sql_type_opt, length_opt) = extract_sql_type_options(col_info);
                        if !existing_field.options.is_object() {
                            existing_field.options = serde_json::json!({});
                        }
                        if let Some(obj) = existing_field.options.as_object_mut() {
                            if let Some(st) = sql_type_opt {
                                if obj.get("sqlType").and_then(|v| v.as_str()) != Some(st.as_str()) {
                                    obj.insert("sqlType".to_string(), serde_json::Value::String(st));
                                    schema_updated = true;
                                }
                            }
                            if let Some(len) = length_opt {
                                if obj.get("length").and_then(|v| v.as_u64()) != Some(len) {
                                    obj.insert("length".to_string(), serde_json::json!(len));
                                    schema_updated = true;
                                }
                            }
                        }
                    }
                } else {
                    existing_col.schema.push(map_column_to_schema_field(col_info));
                    schema_updated = true;
                }
            }

            for (from_col, target_tbl, to_col) in &physical_fks {
                if let Some(field) = existing_col
                    .schema
                    .iter_mut()
                    .find(|f| f.name.eq_ignore_ascii_case(from_col))
                {
                    if apply_fk_to_schema_field(field, target_tbl, to_col) {
                        schema_updated = true;
                    }
                }
            }

            let is_auth = (has_email && has_password) || table_name.eq_ignore_ascii_case("users");
            if is_auth && existing_col.collection_type != CollectionType::Auth {
                existing_col.collection_type = CollectionType::Auth;
                schema_updated = true;
            }

            if schema_updated {
                existing_col.updated = now.clone();
                let _ = save_collection_metadata(pool, &existing_col).await;
                pool.invalidate_schema_cache(table_name);
                synced_tables.push(table_name.clone());
            }
            continue;
        }

        // Register new collection from physical table
        let mut schema_fields = Vec::new();
        let mut has_email = false;
        let mut has_password = false;

        for col_info in &cols {
            let col_name_lower = col_info.name.to_lowercase();
            if col_name_lower == "email" {
                has_email = true;
            }
            if col_name_lower.contains("password") {
                has_password = true;
            }

            // Exclude system/audit fields as base record attributes in PadiBase
            if is_system_schema_field(&col_info.name) {
                continue;
            }

            schema_fields.push(map_column_to_schema_field(col_info));
        }

        for (from_col, target_tbl, to_col) in &physical_fks {
            if let Some(field) = schema_fields
                .iter_mut()
                .find(|f| f.name.eq_ignore_ascii_case(from_col))
            {
                apply_fk_to_schema_field(field, target_tbl, to_col);
            }
        }

        let is_auth = (has_email && has_password) || table_name.eq_ignore_ascii_case("users");
        let has_rel = schema_fields
            .iter()
            .any(|f| matches!(f.field_type, FieldType::Relation));

        let new_col = Collection {
            id: generate_id(),
            name: table_name.clone(),
            collection_type: if is_auth {
                CollectionType::Auth
            } else {
                CollectionType::Base
            },
            schema: schema_fields,
            realtime: true,
            auto_load_relations: has_rel,
            blameable: true,
            list_rule: Some("".to_string()),
            all_rule: Some("".to_string()),
            view_rule: Some("".to_string()),
            create_rule: Some("@request.auth.id != \"\"".to_string()),
            update_rule: Some("@request.auth.id != \"\"".to_string()),
            delete_rule: Some("@request.auth.id != \"\"".to_string()),
            resource_fields: None,
            resource_relations: None,
            resource_relation_fields: None,
            hide_foreign_keys: false,
            list_fields: None,
            all_fields: None,
            view_fields: None,
            list_relations: None,
            all_relations: None,
            view_relations: None,
            auth_options: None,
            created: now.clone(),
            updated: now.clone(),
        };

        save_collection_metadata(pool, &new_col).await?;
        synced_tables.push(table_name.clone());
    }

    // Pre-warm in-memory cache for all physical tables (metadata, relations, collections)
    for table_name in &tables {
        let _ = get_table_metadata(pool, table_name).await;
        let _ = get_table_relations(pool, table_name).await;
        let _ = get_collection_by_name_or_id(pool, table_name).await;
    }

    Ok(synced_tables)
}

fn sql_type_for_field(field_type: &FieldType, unique: bool) -> &'static str {
    match field_type {
        FieldType::Number => "DOUBLE PRECISION",
        FieldType::Bool => "INTEGER",
        _ => {
            if unique {
                "VARCHAR(255)"
            } else {
                "TEXT"
            }
        }
    }
}

/// Dynamically determine the matching physical SQL data type for a field.
/// If field is `Relation`, introspects the target referenced table to match its exact type (e.g. INT vs BIGINT vs VARCHAR).
pub async fn resolve_field_sql_type(pool: &DbPool, field: &SchemaField) -> String {
    if field.field_type == FieldType::Relation {
        let opt_target = field
            .options
            .get("targetTable")
            .or_else(|| field.options.get("collectionId"))
            .and_then(|v| v.as_str());

        let target_tbl = match opt_target {
            Some(t) if !t.is_empty() => Some(t.to_string()),
            _ => {
                if let Some(stripped) = field
                    .name
                    .strip_suffix("_id")
                    .or_else(|| field.name.strip_suffix("Id"))
                {
                    let all_tables = list_physical_tables(pool).await.unwrap_or_default();
                    all_tables.into_iter().find(|t| {
                        t.eq_ignore_ascii_case(stripped)
                            || t.eq_ignore_ascii_case(&format!("{}s", stripped))
                            || t.eq_ignore_ascii_case(&format!("{}es", stripped))
                    })
                } else {
                    None
                }
            }
        };

        if let Some(tbl) = target_tbl {
            let target_pk = field
                .options
                .get("targetField")
                .and_then(|v| v.as_str())
                .unwrap_or("id");

            if let Ok(cols) = introspect_table_columns(pool, &tbl).await {
                if let Some(col_info) = cols.iter().find(|c| c.name.eq_ignore_ascii_case(target_pk)) {
                    let t_lower = col_info.data_type.to_lowercase();
                    let ct_lower = col_info.column_type.to_lowercase();

                    if ct_lower.contains("bigint") || t_lower == "int8" || t_lower == "bigint" {
                        return if pool.is_sqlite() { "INTEGER".to_string() } else { "BIGINT".to_string() };
                    } else if ct_lower.contains("smallint") || t_lower == "int2" || t_lower == "smallint" {
                        return if pool.is_sqlite() { "INTEGER".to_string() } else { "SMALLINT".to_string() };
                    } else if ct_lower.contains("int") || t_lower == "int4" || t_lower == "integer" {
                        return if pool.is_sqlite() { "INTEGER".to_string() } else { "INT".to_string() };
                    } else if t_lower.contains("uuid") {
                        return "UUID".to_string();
                    } else if !col_info.column_type.is_empty() {
                        return col_info.column_type.clone();
                    }
                }
            }
        }

        if field.unique {
            "VARCHAR(255)".to_string()
        } else {
            "TEXT".to_string()
        }
    } else {
        if let Some(explicit_type) = field
            .options
            .get("sqlType")
            .or_else(|| field.options.get("nativeType"))
            .and_then(|v| v.as_str())
        {
            if !explicit_type.is_empty() {
                let mut resolved = explicit_type.to_string();
                if resolved.eq_ignore_ascii_case("varchar") {
                    let len = field
                        .options
                        .get("length")
                        .or_else(|| field.options.get("maxLength"))
                        .or_else(|| field.options.get("max"))
                        .and_then(|v| v.as_i64())
                        .unwrap_or(255)
                        .clamp(1, 65535);
                    resolved = format!("VARCHAR({})", len);
                }
                if crate::core::schema::is_safe_sql_type(&resolved) {
                    return resolved;
                }
            }
        }

        let custom_varchar_len = field
            .options
            .get("length")
            .or_else(|| field.options.get("maxLength"))
            .or_else(|| field.options.get("max"))
            .and_then(|v| v.as_i64())
            .unwrap_or(255);

        if pool.is_sqlite() {
            match field.field_type {
                FieldType::Number => "REAL".to_string(),
                FieldType::Bool => "INTEGER".to_string(),
                FieldType::Json => "TEXT".to_string(),
                FieldType::Date => "TEXT".to_string(),
                _ => "TEXT".to_string(),
            }
        } else if pool.is_postgres() {
            match field.field_type {
                FieldType::Number => "DOUBLE PRECISION".to_string(),
                FieldType::Bool => "BOOLEAN".to_string(),
                FieldType::Json => "JSONB".to_string(),
                FieldType::Date => "TIMESTAMPTZ".to_string(),
                _ => {
                    if field.unique {
                        format!("VARCHAR({})", custom_varchar_len)
                    } else {
                        "TEXT".to_string()
                    }
                }
            }
        } else if pool.is_mysql() {
            match field.field_type {
                FieldType::Number => "DOUBLE".to_string(),
                FieldType::Bool => "TINYINT(1)".to_string(),
                FieldType::Json => "JSON".to_string(),
                FieldType::Date => "DATETIME".to_string(),
                _ => {
                    if field.unique {
                        format!("VARCHAR({})", custom_varchar_len)
                    } else {
                        "TEXT".to_string()
                    }
                }
            }
        } else {
            sql_type_for_field(&field.field_type, field.unique).to_string()
        }
    }
}

pub async fn create_or_update_collection_table(pool: &DbPool, col: &Collection) -> Result<()> {
    if !crate::core::schema::is_safe_identifier(&col.name) {
        anyhow::bail!("Unsafe collection table name: {}", col.name);
    }
    for field in &col.schema {
        if !crate::core::schema::is_safe_identifier(&field.name) {
            anyhow::bail!("Unsafe field identifier: {}", field.name);
        }
    }
    let physical_tables = list_physical_tables(pool).await.unwrap_or_default();

    // 1. Create table if not exists with base columns
    let mut columns_sql = vec![
        "`id` VARCHAR(255) PRIMARY KEY NOT NULL".to_string(),
    ];

    if col.collection_type != CollectionType::Auth {
        columns_sql.push("`created_at` BIGINT".to_string());
        columns_sql.push("`updated_at` BIGINT".to_string());
        if col.blameable {
            columns_sql.push("`created_by` VARCHAR(255)".to_string());
            columns_sql.push("`updated_by` VARCHAR(255)".to_string());
        }
    }

    if col.collection_type == CollectionType::Auth {
        // Standard Padi User fields (compatible with padi_rust, padi_go, padi_php)
        columns_sql.push("`name` VARCHAR(255)".to_string());
        columns_sql.push("`username` VARCHAR(50)".to_string());
        columns_sql.push("`email` VARCHAR(255) UNIQUE NOT NULL".to_string());
        columns_sql.push("`password` VARCHAR(255)".to_string());
        columns_sql.push("`passwordHash` TEXT".to_string());
        columns_sql.push("`role` VARCHAR(50) DEFAULT 'user'".to_string());
        columns_sql.push("`status` VARCHAR(20) DEFAULT 'active'".to_string());
        columns_sql.push("`emailVisibility` INTEGER DEFAULT 0".to_string());
        columns_sql.push("`verified` INTEGER DEFAULT 0".to_string());
        columns_sql.push("`email_verified_at` BIGINT".to_string());
        columns_sql.push("`remember_token` VARCHAR(100)".to_string());
        columns_sql.push("`last_login_at` VARCHAR(64)".to_string());
        columns_sql.push("`created_by` VARCHAR(255)".to_string());
        columns_sql.push("`updated_by` VARCHAR(255)".to_string());
        columns_sql.push("`created_at` VARCHAR(64)".to_string());
        columns_sql.push("`updated_at` VARCHAR(64)".to_string());
        columns_sql.push("`tokenKey` VARCHAR(255) NOT NULL".to_string());
    }

    let mut fk_constraints = Vec::new();

    for field in &col.schema {
        if columns_sql.iter().any(|c| c.starts_with(&format!("`{}` ", field.name))) {
            continue;
        }
        let col_type = resolve_field_sql_type(pool, field).await;
        let nullability = if field.required { "NOT NULL" } else { "" };
        let unique = if field.unique { "UNIQUE" } else { "" };
        columns_sql.push(
            format!("`{}` {} {} {}", field.name, col_type, nullability, unique)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" "),
        );

        if field.field_type == FieldType::Relation {
            let opt_target = field
                .options
                .get("targetTable")
                .or_else(|| field.options.get("collectionId"))
                .and_then(|v| v.as_str());

            let target_tbl = match opt_target {
                Some(t) if !t.is_empty() => Some(t.to_string()),
                _ => {
                    if let Some(stripped) = field
                        .name
                        .strip_suffix("_id")
                        .or_else(|| field.name.strip_suffix("Id"))
                    {
                        physical_tables.iter().find(|t| {
                            t.eq_ignore_ascii_case(stripped)
                                || t.eq_ignore_ascii_case(&format!("{}s", stripped))
                                || t.eq_ignore_ascii_case(&format!("{}es", stripped))
                        }).cloned()
                    } else {
                        None
                    }
                }
            };

            if let Some(tbl) = target_tbl {
                if crate::core::schema::is_safe_identifier(&tbl)
                    && physical_tables.iter().any(|t| t.eq_ignore_ascii_case(&tbl))
                    && !tbl.eq_ignore_ascii_case(&col.name)
                {
                    let target_pk = field
                        .options
                        .get("targetField")
                        .and_then(|v| v.as_str())
                        .filter(|s| crate::core::schema::is_safe_identifier(s))
                        .unwrap_or("id");
                    let on_delete = if field.required { "CASCADE" } else { "SET NULL" };
                    fk_constraints.push(format!(
                        "CONSTRAINT `fk_{}_{}` FOREIGN KEY (`{}`) REFERENCES `{}`(`{}`) ON DELETE {}",
                        col.name, field.name, field.name, tbl, target_pk, on_delete
                    ));
                }
            }
        }
    }

    let mut full_create_parts = columns_sql.clone();
    full_create_parts.extend(fk_constraints);

    let create_sql = format!(
        "CREATE TABLE IF NOT EXISTS `{}` ({});",
        col.name,
        full_create_parts.join(", ")
    );

    pool.execute(&create_sql, &[]).await?;

    // 2. Add missing columns if table already existed (ALTER TABLE across SQLite / MySQL / MariaDB / Postgres)
    let existing_cols = get_existing_table_columns(pool, &col.name).await?;
    let has_col = |target: &str| existing_cols.iter().any(|c| c.eq_ignore_ascii_case(target));

    if col.collection_type == CollectionType::Auth {
        let auth_extra_cols = [
            ("name", "VARCHAR(255)"),
            ("username", "VARCHAR(50)"),
            ("password", "VARCHAR(255)"),
            ("passwordHash", "TEXT"),
            ("role", "VARCHAR(50) DEFAULT 'user'"),
            ("status", "VARCHAR(20) DEFAULT 'active'"),
            ("emailVisibility", "INTEGER DEFAULT 0"),
            ("verified", "INTEGER DEFAULT 0"),
            ("email_verified_at", "BIGINT"),
            ("remember_token", "VARCHAR(100)"),
            ("last_login_at", "VARCHAR(64)"),
            ("created_by", "VARCHAR(255)"),
            ("updated_by", "VARCHAR(255)"),
            ("created_at", "VARCHAR(64)"),
            ("updated_at", "VARCHAR(64)"),
            ("tokenKey", "VARCHAR(255)"),
        ];

        for (col_name, col_def) in auth_extra_cols {
            if !has_col(col_name) {
                let _ = pool
                    .execute(
                        &format!("ALTER TABLE `{}` ADD COLUMN `{}` {};", col.name, col_name, col_def),
                        &[],
                    )
                    .await;
            }
        }
    } else {
        if !has_col("created_at") {
            let _ = pool
                .execute(
                    &format!("ALTER TABLE `{}` ADD COLUMN `created_at` BIGINT;", col.name),
                    &[],
                )
                .await;
        }
        if !has_col("updated_at") {
            let _ = pool
                .execute(
                    &format!("ALTER TABLE `{}` ADD COLUMN `updated_at` BIGINT;", col.name),
                    &[],
                )
                .await;
        }
        if col.blameable {
            if !has_col("created_by") {
                let _ = pool
                    .execute(
                        &format!("ALTER TABLE `{}` ADD COLUMN `created_by` VARCHAR(255);", col.name),
                        &[],
                    )
                    .await;
            }
            if !has_col("updated_by") {
                let _ = pool
                    .execute(
                        &format!("ALTER TABLE `{}` ADD COLUMN `updated_by` VARCHAR(255);", col.name),
                        &[],
                    )
                    .await;
            }
        }
    }

    for field in &col.schema {
        if !has_col(&field.name) {
            let col_type = resolve_field_sql_type(pool, field).await;
            let alter_sql = format!(
                "ALTER TABLE `{}` ADD COLUMN `{}` {};",
                col.name, field.name, col_type
            );
            let _ = pool.execute(&alter_sql, &[]).await;

            // Attempt to add physical foreign key for MySQL / PostgreSQL if target table exists
            if field.field_type == FieldType::Relation && (pool.is_mysql() || pool.is_postgres()) {
                let opt_target = field
                    .options
                    .get("targetTable")
                    .or_else(|| field.options.get("collectionId"))
                    .and_then(|v| v.as_str());

                let target_tbl = match opt_target {
                    Some(t) if !t.is_empty() => Some(t.to_string()),
                    _ => {
                        if let Some(stripped) = field
                            .name
                            .strip_suffix("_id")
                            .or_else(|| field.name.strip_suffix("Id"))
                        {
                            physical_tables.iter().find(|t| {
                                t.eq_ignore_ascii_case(stripped)
                                    || t.eq_ignore_ascii_case(&format!("{}s", stripped))
                                    || t.eq_ignore_ascii_case(&format!("{}es", stripped))
                            }).cloned()
                        } else {
                            None
                        }
                    }
                };

                if let Some(tbl) = target_tbl {
                    if crate::core::schema::is_safe_identifier(&tbl)
                        && physical_tables.iter().any(|t| t.eq_ignore_ascii_case(&tbl))
                        && !tbl.eq_ignore_ascii_case(&col.name)
                    {
                        let target_pk = field
                            .options
                            .get("targetField")
                            .and_then(|v| v.as_str())
                            .filter(|s| crate::core::schema::is_safe_identifier(s))
                            .unwrap_or("id");
                        let on_delete = if field.required { "CASCADE" } else { "SET NULL" };
                        let fk_sql = format!(
                            "ALTER TABLE `{}` ADD CONSTRAINT `fk_{}_{}` FOREIGN KEY (`{}`) REFERENCES `{}`(`{}`) ON DELETE {};",
                            col.name, col.name, field.name, field.name, tbl, target_pk, on_delete
                        );
                        let _ = pool.execute(&fk_sql, &[]).await;
                    }
                }
            }
        }
    }

    pool.invalidate_schema_cache(&col.name);
    pool.invalidate_schema_cache(&col.id);

    // 3. Auto-create database indexes on common filter, sort, and foreign-key relation columns for fast SQL execution
    let latest_cols = get_existing_table_columns(pool, &col.name).await.unwrap_or(existing_cols);
    let has_latest_col = |target: &str| latest_cols.iter().any(|c| c.eq_ignore_ascii_case(target));

    let mut indexed_cols: Vec<String> = Vec::new();
    for std_col in ["created_at", "updated_at", "created_by", "updated_by", "user_id", "status", "role"] {
        if has_latest_col(std_col) {
            indexed_cols.push(std_col.to_string());
        }
    }
    for field in &col.schema {
        if field.field_type == FieldType::Relation
            && has_latest_col(&field.name)
            && !indexed_cols.iter().any(|c| c.eq_ignore_ascii_case(&field.name))
        {
            indexed_cols.push(field.name.clone());
        }
    }

    let safe_tbl: String = col
        .name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();

    if pool.is_sqlite() || pool.is_postgres() {
        for idx_col in indexed_cols {
            let safe_col: String = idx_col
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                .collect();
            let idx_sql = format!(
                "CREATE INDEX IF NOT EXISTS `idx_{}_{}` ON `{}` (`{}`);",
                safe_tbl, safe_col, col.name, idx_col
            );
            let _ = pool.execute(&idx_sql, &[]).await;
        }
    } else if pool.is_mysql() {
        let mut existing_lead_cols: std::collections::HashSet<String> = std::collections::HashSet::new();
        if let Ok(rows) = pool
            .fetch_all(
                "SELECT DISTINCT COLUMN_NAME FROM information_schema.statistics WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? AND SEQ_IN_INDEX = 1",
                &[Val::from(col.name.clone())],
            )
            .await
        {
            for r in rows {
                if let Some(cn) = r.get("COLUMN_NAME").or_else(|| r.get("column_name")).and_then(|v| v.as_str()) {
                    existing_lead_cols.insert(cn.to_lowercase());
                }
            }
        }

        let mut col_types: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        if let Ok(rows) = pool
            .fetch_all(
                "SELECT COLUMN_NAME, DATA_TYPE FROM information_schema.columns WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ?",
                &[Val::from(col.name.clone())],
            )
            .await
        {
            for r in rows {
                if let (Some(cn), Some(dt)) = (
                    r.get("COLUMN_NAME").or_else(|| r.get("column_name")).and_then(|v| v.as_str()),
                    r.get("DATA_TYPE").or_else(|| r.get("data_type")).and_then(|v| v.as_str()),
                ) {
                    col_types.insert(cn.to_lowercase(), dt.to_lowercase());
                }
            }
        }

        for idx_col in indexed_cols {
            let lower = idx_col.to_lowercase();
            if existing_lead_cols.contains(&lower) {
                continue;
            }
            let safe_col: String = idx_col
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                .collect();
            let needs_prefix = col_types
                .get(&lower)
                .map(|dt| {
                    matches!(
                        dt.as_str(),
                        "text" | "tinytext" | "mediumtext" | "longtext" | "blob" | "tinyblob" | "mediumblob" | "longblob"
                    )
                })
                .unwrap_or(false);
            let col_expr = if needs_prefix {
                format!("`{}`(64)", idx_col)
            } else {
                format!("`{}`", idx_col)
            };
            let idx_sql = format!(
                "CREATE INDEX `idx_{}_{}` ON `{}` ({});",
                safe_tbl, safe_col, col.name, col_expr
            );
            let _ = pool.execute(&idx_sql, &[]).await;
        }
    }

    Ok(())
}

/// Apply optional custom (including composite and unique) indexes defined in a JSON migration's `"indexes"` array.
pub async fn apply_custom_indexes(
    pool: &DbPool,
    table_name: &str,
    raw_indexes: &[serde_json::Value],
) -> Result<usize> {
    if raw_indexes.is_empty() {
        return Ok(0);
    }

    let safe_tbl: String = table_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();

    let mut existing_index_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut col_types: std::collections::HashMap<String, String> = std::collections::HashMap::new();

    if pool.is_mysql() {
        if let Ok(rows) = pool
            .fetch_all(
                "SELECT DISTINCT INDEX_NAME FROM information_schema.statistics WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ?",
                &[Val::from(table_name.to_string())],
            )
            .await
        {
            for r in rows {
                if let Some(inm) = r.get("INDEX_NAME").or_else(|| r.get("index_name")).and_then(|v| v.as_str()) {
                    existing_index_names.insert(inm.to_lowercase());
                }
            }
        }
        if let Ok(rows) = pool
            .fetch_all(
                "SELECT COLUMN_NAME, DATA_TYPE FROM information_schema.columns WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ?",
                &[Val::from(table_name.to_string())],
            )
            .await
        {
            for r in rows {
                if let (Some(cn), Some(dt)) = (
                    r.get("COLUMN_NAME").or_else(|| r.get("column_name")).and_then(|v| v.as_str()),
                    r.get("DATA_TYPE").or_else(|| r.get("data_type")).and_then(|v| v.as_str()),
                ) {
                    col_types.insert(cn.to_lowercase(), dt.to_lowercase());
                }
            }
        }
    }

    let mut created = 0usize;
    for item in raw_indexes {
        let (opt_name, columns, unique): (Option<String>, Vec<String>, bool) = if let Some(arr) = item.as_array() {
            let cols = arr
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                .filter(|s| !s.is_empty())
                .collect();
            (None, cols, false)
        } else if let Some(obj) = item.as_object() {
            let cols = obj
                .get("columns")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            let nm = obj.get("name").and_then(|v| v.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
            let uniq = obj.get("unique").and_then(|v| v.as_bool()).unwrap_or(false);
            (nm, cols, uniq)
        } else {
            continue;
        };

        if columns.is_empty() {
            continue;
        }
        for c in &columns {
            if !is_safe_identifier(c) {
                return Err(anyhow::anyhow!(
                    "Invalid column name '{}' in custom index for table '{}'.",
                    c,
                    table_name
                ));
            }
        }

        let index_name = if let Some(nm) = opt_name {
            if !is_safe_identifier(&nm) {
                return Err(anyhow::anyhow!(
                    "Invalid index name '{}' for table '{}'.",
                    nm,
                    table_name
                ));
            }
            nm
        } else {
            let joined: String = columns
                .iter()
                .map(|c| {
                    c.chars()
                        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("_");
            let mut auto_name = format!("idx_{}_{}", safe_tbl, joined);
            if auto_name.len() > 60 {
                auto_name.truncate(60);
            }
            auto_name
        };

        if pool.is_mysql() && existing_index_names.contains(&index_name.to_lowercase()) {
            continue;
        }

        let cols_sql = columns
            .iter()
            .map(|c| {
                if pool.is_mysql() {
                    let needs_prefix = col_types
                        .get(&c.to_lowercase())
                        .map(|dt| {
                            matches!(
                                dt.as_str(),
                                "text" | "tinytext" | "mediumtext" | "longtext" | "blob" | "tinyblob" | "mediumblob" | "longblob"
                            )
                        })
                        .unwrap_or(false);
                    if needs_prefix {
                        format!("`{}`(64)", c)
                    } else {
                        format!("`{}`", c)
                    }
                } else {
                    format!("`{}`", c)
                }
            })
            .collect::<Vec<_>>()
            .join(", ");

        let unique_kw = if unique { "UNIQUE " } else { "" };
        let idx_sql = if pool.is_mysql() {
            format!(
                "CREATE {}INDEX `{}` ON `{}` ({});",
                unique_kw, index_name, table_name, cols_sql
            )
        } else {
            format!(
                "CREATE {}INDEX IF NOT EXISTS `{}` ON `{}` ({});",
                unique_kw, index_name, table_name, cols_sql
            )
        };

        pool.execute(&idx_sql, &[]).await?;
        existing_index_names.insert(index_name.to_lowercase());
        created += 1;
    }

    Ok(created)
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TableIndexInfo {
    pub name: String,
    pub columns: Vec<String>,
    pub unique: bool,
    pub primary: bool,
}

/// Introspects physical indexes on a table across SQLite, PostgreSQL, MySQL, and MariaDB.
pub async fn introspect_table_indexes(pool: &DbPool, table_name: &str) -> Result<Vec<TableIndexInfo>> {
    if !is_safe_identifier(table_name) {
        return Err(anyhow!("Invalid table name '{}'.", table_name));
    }

    if pool.is_sqlite() {
        let list_sql = format!("PRAGMA index_list(`{}`);", table_name);
        let rows = pool.fetch_all(&list_sql, &[]).await?;
        let mut indexes = Vec::new();
        for r in rows {
            let name = json_get_str(&r, "name");
            if name.is_empty() || !is_safe_identifier(&name) {
                continue;
            }
            let unique = json_get_i64(&r, "unique") > 0;
            let origin = json_get_str(&r, "origin");
            let primary = origin.eq_ignore_ascii_case("pk");

            let info_sql = format!("PRAGMA index_info(`{}`);", name);
            let cols_rows = pool.fetch_all(&info_sql, &[]).await.unwrap_or_default();
            let mut cols: Vec<(i64, String)> = cols_rows
                .into_iter()
                .filter_map(|cr| {
                    let cname = json_get_str(&cr, "name");
                    if cname.is_empty() {
                        None
                    } else {
                        Some((json_get_i64(&cr, "seqno"), cname))
                    }
                })
                .collect();
            cols.sort_by_key(|(seq, _)| *seq);
            indexes.push(TableIndexInfo {
                name,
                columns: cols.into_iter().map(|(_, c)| c).collect(),
                unique,
                primary,
            });
        }
        return Ok(indexes);
    }

    if pool.is_postgres() {
        let sql = r#"
            SELECT
                i.relname AS index_name,
                ix.indisunique AS is_unique,
                ix.indisprimary AS is_primary,
                a.attname AS column_name,
                ord.n AS seq_no
            FROM pg_class t
            JOIN pg_namespace ns ON ns.oid = t.relnamespace
            JOIN pg_index ix ON t.oid = ix.indrelid
            JOIN pg_class i ON i.oid = ix.indexrelid
            JOIN LATERAL unnest(ix.indkey) WITH ORDINALITY AS ord(attnum, n) ON TRUE
            JOIN pg_attribute a ON a.attrelid = t.oid AND a.attnum = ord.attnum
            WHERE t.relkind = 'r' AND ns.nspname = 'public' AND t.relname = ?
            ORDER BY i.relname ASC, ord.n ASC
        "#;
        let rows = pool.fetch_all(sql, &[Val::from(table_name)]).await?;
        let mut ordered: Vec<TableIndexInfo> = Vec::new();
        let mut pos_map: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for r in rows {
            let name = json_get_str(&r, "index_name");
            let col_name = json_get_str(&r, "column_name");
            if name.is_empty() || col_name.is_empty() {
                continue;
            }
            let unique = r.get("is_unique").and_then(|v| v.as_bool()).unwrap_or(false)
                || json_get_i64(&r, "is_unique") > 0;
            let primary = r.get("is_primary").and_then(|v| v.as_bool()).unwrap_or(false)
                || json_get_i64(&r, "is_primary") > 0;
            if let Some(&idx) = pos_map.get(&name) {
                ordered[idx].columns.push(col_name);
            } else {
                pos_map.insert(name.clone(), ordered.len());
                ordered.push(TableIndexInfo {
                    name,
                    columns: vec![col_name],
                    unique,
                    primary,
                });
            }
        }
        return Ok(ordered);
    }

    // MySQL / MariaDB (use information_schema.statistics for clean typed decoding on sqlx::Any)
    let sql = r#"
        SELECT
            INDEX_NAME AS index_name,
            COLUMN_NAME AS column_name,
            NON_UNIQUE AS non_unique,
            SEQ_IN_INDEX AS seq_in_index
        FROM information_schema.statistics
        WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ?
        ORDER BY INDEX_NAME ASC, SEQ_IN_INDEX ASC
    "#;
    let rows = pool.fetch_all(sql, &[Val::from(table_name)]).await?;
    let mut ordered: Vec<(String, bool, bool, Vec<(i64, String)>)> = Vec::new();
    let mut pos_map: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for r in rows {
        let name = json_get_str(&r, "index_name");
        let name = if name.is_empty() { json_get_str(&r, "INDEX_NAME") } else { name };
        let col_name = json_get_str(&r, "column_name");
        let col_name = if col_name.is_empty() { json_get_str(&r, "COLUMN_NAME") } else { col_name };
        if name.is_empty() || col_name.is_empty() {
            continue;
        }
        let non_unique = if r.get("non_unique").is_some() {
            json_get_i64(&r, "non_unique")
        } else {
            json_get_i64(&r, "NON_UNIQUE")
        };
        let seq = if r.get("seq_in_index").is_some() {
            json_get_i64(&r, "seq_in_index")
        } else {
            json_get_i64(&r, "SEQ_IN_INDEX")
        };
        let unique = non_unique == 0;
        let primary = name.eq_ignore_ascii_case("PRIMARY");
        if let Some(&idx) = pos_map.get(&name) {
            ordered[idx].3.push((seq, col_name));
        } else {
            pos_map.insert(name.clone(), ordered.len());
            ordered.push((name, unique, primary, vec![(seq, col_name)]));
        }
    }
    let result = ordered
        .into_iter()
        .map(|(name, unique, primary, mut cols)| {
            cols.sort_by_key(|(s, _)| *s);
            TableIndexInfo {
                name,
                columns: cols.into_iter().map(|(_, c)| c).collect(),
                unique,
                primary,
            }
        })
        .collect();
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_db_config_drivers() {
        let tmp = Path::new("./padi_data");

        let (url, drv) = resolve_db_config(tmp, Some("mysql://root:pass@localhost:3306/mydb"));
        assert_eq!(drv, DbDriver::MySql);
        assert_eq!(url, "mysql://root:pass@localhost:3306/mydb");

        let (url, drv) = resolve_db_config(tmp, Some("mariadb://root:pass@localhost:3306/mydb"));
        assert_eq!(drv, DbDriver::MariaDb);
        assert_eq!(url, "mysql://root:pass@localhost:3306/mydb");

        let (url, drv) = resolve_db_config(tmp, Some("postgres://postgres:pass@localhost:5432/mydb"));
        assert_eq!(drv, DbDriver::Postgres);
        assert_eq!(url, "postgres://postgres:pass@localhost:5432/mydb");

        let (url, drv) = resolve_db_config(tmp, Some("postgresql://postgres:pass@localhost:5432/mydb"));
        assert_eq!(drv, DbDriver::Postgres);
        assert_eq!(url, "postgresql://postgres:pass@localhost:5432/mydb");

        let (url, drv) = resolve_db_config(tmp, Some("sqlite://./test.db"));
        assert_eq!(drv, DbDriver::Sqlite);
        assert_eq!(url, "sqlite://./test.db");
    }

    #[test]
    fn test_parse_json_str_or_val() {
        let raw_obj = r#"{"id": 1, "username": "admin"}"#.to_string();
        let val = parse_json_str_or_val(raw_obj);
        assert!(val.is_object());
        assert_eq!(val["id"], 1);
        assert_eq!(val["username"], "admin");

        let raw_arr = r#"[1, 2, "three"]"#.to_string();
        let val2 = parse_json_str_or_val(raw_arr);
        assert!(val2.is_array());
        assert_eq!(val2[0], 1);

        let normal_str = "hello world".to_string();
        let val3 = parse_json_str_or_val(normal_str);
        assert_eq!(val3, Value::String("hello world".to_string()));
    }

    #[tokio::test]
    async fn test_sqlite_json_object_parse() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();

        let db_pool = DbPool {
            driver_pool: DbDriverPool::Sqlite(pool),
            cache: Arc::new(SchemaCache::default()),
        };

        let rows = db_pool
            .fetch_all("SELECT 1 AS id, JSON_OBJECT('id', 4, 'username', 'alina') AS user;", &[])
            .await
            .unwrap();

        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row["id"], 1);
        // Ensure user is parsed as an Object, NOT an escaped string!
        assert!(row["user"].is_object(), "Expected user to be an Object, got: {:?}", row["user"]);
        assert_eq!(row["user"]["id"], 4);
        assert_eq!(row["user"]["username"], "alina");
    }
}
