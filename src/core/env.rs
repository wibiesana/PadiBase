//! Env - Ultra-Fast Single-Read Environment & Configuration Cache for PadiBase
//!
//! Reads `.env` and process environment variables ONCE at startup and caches
//! both raw key-values and pre-parsed hot-path atomic flags in RAM (zero disk I/O,
//! zero syscalls, and lock-free atomic reads during HTTP requests and SQL queries).

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::{LazyLock, RwLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ResponseFormat {
    Full = 0,
    Simple = 1,
    Raw = 2,
}

impl ResponseFormat {
    #[inline]
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => ResponseFormat::Simple,
            2 => ResponseFormat::Raw,
            _ => ResponseFormat::Full,
        }
    }

    #[inline]
    pub fn as_str(&self) -> &'static str {
        match self {
            ResponseFormat::Full => "full",
            ResponseFormat::Simple => "simple",
            ResponseFormat::Raw => "raw",
        }
    }
}

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub app_name: String,
    pub app_env: String,
    pub app_host: String,
    pub app_port: String,
    pub jwt_secret: String,
    pub cors_allowed_origins: String,
    pub db_max_connections: u32,
    pub is_production: bool,
    pub is_development: bool,
    pub is_debug: bool,
    pub auto_load_relations: bool,
    pub response_format: ResponseFormat,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app_name: "PadiBase Studio".to_string(),
            app_env: "development".to_string(),
            app_host: "127.0.0.1".to_string(),
            app_port: "8085".to_string(),
            jwt_secret: "PadiBase_default_secure_secret_key_change_me_in_prod".to_string(),
            cors_allowed_origins: "*".to_string(),
            db_max_connections: 20,
            is_production: false,
            is_development: true,
            is_debug: true,
            auto_load_relations: false,
            response_format: ResponseFormat::Full,
        }
    }
}

static CACHE: LazyLock<RwLock<HashMap<String, String>>> =
    LazyLock::new(|| RwLock::new(HashMap::with_capacity(64)));

static APP_CONFIG: LazyLock<RwLock<AppConfig>> =
    LazyLock::new(|| RwLock::new(AppConfig::default()));

static LOADED: AtomicBool = AtomicBool::new(false);

// Lock-free hot-path atomic flags (updated once on load or when Env::set is called)
static FAST_IS_PRODUCTION: AtomicBool = AtomicBool::new(false);
static FAST_IS_DEVELOPMENT: AtomicBool = AtomicBool::new(true);
static FAST_IS_DEBUG: AtomicBool = AtomicBool::new(true);
static FAST_AUTO_LOAD_RELATIONS: AtomicBool = AtomicBool::new(false);
static FAST_SECURITY_HEADERS: AtomicBool = AtomicBool::new(true);
static FAST_RATE_LIMIT_PER_MINUTE: AtomicU32 = AtomicU32::new(0);
static FAST_RESPONSE_FORMAT: AtomicU8 = AtomicU8::new(ResponseFormat::Full as u8);
static FAST_TRUST_PROXY: AtomicBool = AtomicBool::new(false);
static FAST_AUTH_RATE_LIMIT: AtomicU32 = AtomicU32::new(60);
static FAST_SCHEMA_CACHE_TTL_MS: AtomicU64 = AtomicU64::new(0);
static FAST_PADI_PUBLIC_ENABLED: AtomicBool = AtomicBool::new(false);

fn parse_bool_str(v: &str) -> bool {
    let s = v.trim();
    s.eq_ignore_ascii_case("true")
        || s == "1"
        || s.eq_ignore_ascii_case("yes")
        || s.eq_ignore_ascii_case("on")
}

fn map_get_non_empty<'a>(map: &'a HashMap<String, String>, key: &str) -> Option<&'a str> {
    map.get(key).map(|s| s.as_str()).filter(|s| !s.is_empty())
}

fn refresh_derived_config(cache: &HashMap<String, String>) {
    let app_env = map_get_non_empty(cache, "APP_ENV")
        .unwrap_or("development")
        .trim()
        .to_string();
    let env_lower = app_env.to_ascii_lowercase();

    let is_prod = env_lower == "production" || env_lower == "prod";
    let is_dev = env_lower == "development" || env_lower == "dev" || env_lower == "local";
    let is_debug = map_get_non_empty(cache, "APP_DEBUG")
        .map(parse_bool_str)
        .unwrap_or(is_dev);
    let auto_load = map_get_non_empty(cache, "AUTO_LOAD_RELATIONS")
        .map(parse_bool_str)
        .unwrap_or(false);
    let sec_headers = map_get_non_empty(cache, "SECURITY_HEADERS_ENABLED")
        .map(parse_bool_str)
        .unwrap_or(true);
    let rate_limit = map_get_non_empty(cache, "RATE_LIMIT_PER_MINUTE")
        .or_else(|| map_get_non_empty(cache, "RATE_LIMIT_MAX_REQUESTS"))
        .and_then(|v| v.trim().parse::<u32>().ok())
        .unwrap_or(0);
    let trust_proxy = map_get_non_empty(cache, "TRUST_PROXY")
        .map(parse_bool_str)
        .unwrap_or(false);
    let auth_rate_limit = map_get_non_empty(cache, "AUTH_RATE_LIMIT_PER_MINUTE")
        .and_then(|v| v.trim().parse::<u32>().ok())
        .unwrap_or(60);
    let schema_cache_ttl_secs = map_get_non_empty(cache, "SCHEMA_CACHE_TTL_SECS")
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(0);
    let padi_public_enabled = map_get_non_empty(cache, "PADI_PUBLIC_ENABLED")
        .map(parse_bool_str)
        .unwrap_or(false);

    let resp_fmt = match map_get_non_empty(cache, "RESPONSE_FORMAT") {
        Some(f) if f.trim().eq_ignore_ascii_case("simple") => ResponseFormat::Simple,
        Some(f) if f.trim().eq_ignore_ascii_case("raw") => ResponseFormat::Raw,
        _ => ResponseFormat::Full,
    };

    FAST_IS_PRODUCTION.store(is_prod, Ordering::Release);
    FAST_IS_DEVELOPMENT.store(is_dev, Ordering::Release);
    FAST_IS_DEBUG.store(is_debug, Ordering::Release);
    FAST_AUTO_LOAD_RELATIONS.store(auto_load, Ordering::Release);
    FAST_SECURITY_HEADERS.store(sec_headers, Ordering::Release);
    FAST_RATE_LIMIT_PER_MINUTE.store(rate_limit, Ordering::Release);
    FAST_RESPONSE_FORMAT.store(resp_fmt as u8, Ordering::Release);
    FAST_TRUST_PROXY.store(trust_proxy, Ordering::Release);
    FAST_AUTH_RATE_LIMIT.store(auth_rate_limit, Ordering::Release);
    FAST_SCHEMA_CACHE_TTL_MS.store(schema_cache_ttl_secs.saturating_mul(1000), Ordering::Release);
    FAST_PADI_PUBLIC_ENABLED.store(padi_public_enabled, Ordering::Release);

    let app_name = map_get_non_empty(cache, "APP_NAME")
        .unwrap_or("PadiBase Studio")
        .to_string();
    let app_host = map_get_non_empty(cache, "APP_HOST")
        .unwrap_or("127.0.0.1")
        .to_string();
    let app_port = map_get_non_empty(cache, "APP_PORT")
        .unwrap_or("8085")
        .to_string();
    let jwt_secret = map_get_non_empty(cache, "JWT_SECRET")
        .unwrap_or("PadiBase_default_secure_secret_key_change_me_in_prod")
        .to_string();
    let cors_allowed_origins = map_get_non_empty(cache, "CORS_ALLOWED_ORIGINS")
        .unwrap_or("*")
        .to_string();
    let db_max_connections = map_get_non_empty(cache, "DB_MAX_CONNECTIONS")
        .and_then(|v| v.trim().parse::<u32>().ok())
        .unwrap_or(20)
        .max(1);

    let mut cfg = APP_CONFIG
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *cfg = AppConfig {
        app_name,
        app_env,
        app_host,
        app_port,
        jwt_secret,
        cors_allowed_origins,
        db_max_connections,
        is_production: is_prod,
        is_development: is_dev,
        is_debug,
        auto_load_relations: auto_load,
        response_format: resp_fmt,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitDbDriver {
    Sqlite,
    MySql,
    MariaDb,
    Postgres,
}

#[derive(Clone, Debug)]
pub struct InitEnvConfig {
    pub app_name: String,
    pub app_env: String,
    pub app_debug: bool,
    pub app_host: String,
    pub app_port: String,
    pub padi_public_enabled: bool,
    pub padi_public_dir: String,
    pub db_driver: InitDbDriver,
    pub db_host: String,
    pub db_port: String,
    pub db_database: String,
    pub db_username: String,
    pub db_password: String,
}

impl Default for InitEnvConfig {
    fn default() -> Self {
        Self {
            app_name: "PadiBase Studio".to_string(),
            app_env: "development".to_string(),
            app_debug: true,
            app_host: "127.0.0.1".to_string(),
            app_port: "8085".to_string(),
            padi_public_enabled: false,
            padi_public_dir: "./padi_public".to_string(),
            db_driver: InitDbDriver::Sqlite,
            db_host: "127.0.0.1".to_string(),
            db_port: "3306".to_string(),
            db_database: "padi_data/data.db".to_string(),
            db_username: "root".to_string(),
            db_password: String::new(),
        }
    }
}

fn format_env_value(val: &str) -> String {
    if val.is_empty() {
        return String::new();
    }
    if val.contains(' ') || val.contains('#') || val.contains('\'') || val.contains('$') {
        if !val.contains('"') {
            return format!("\"{}\"", val);
        }
        if !val.contains('\'') {
            return format!("'{}'", val);
        }
    }
    val.to_string()
}

pub struct Env;

impl Env {
    /// Ensure `.env` and process environment are loaded once.
    #[inline]
    pub fn ensure_loaded() {
        if !LOADED.load(Ordering::Acquire) {
            Self::load(".env");
        }
    }

    /// Load `.env` file once. Subsequent calls are no-ops returning `false` with zero I/O.
    #[inline]
    pub fn load(path: impl AsRef<Path>) -> bool {
        Self::load_with(path, false)
    }

    /// Load `.env` file with optional forced reloading.
    pub fn load_with(path: impl AsRef<Path>, force_reload: bool) -> bool {
        if LOADED.load(Ordering::Acquire) && !force_reload {
            return false;
        }

        let path = path.as_ref();
        let file_content = fs::read_to_string(path).ok();

        let mut cache = CACHE
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        // 1. Snapshot current process environment variables once into memory
        for (k, v) in std::env::vars() {
            if !v.is_empty() {
                cache.entry(k).or_insert(v);
            }
        }

        // 2. Parse `.env` file if present
        let loaded_from_file = if let Some(content) = file_content {
            for line in content.lines() {
                if let Some((name, value)) = Self::parse_line(line) {
                    let already_in_process = std::env::var_os(&name).is_some();
                    if force_reload || !already_in_process {
                        cache.insert(name, value);
                    } else if let Ok(process_val) = std::env::var(&name) {
                        cache.insert(name, process_val);
                    }
                }
            }
            true
        } else {
            false
        };

        refresh_derived_config(&cache);
        LOADED.store(true, Ordering::Release);

        loaded_from_file
    }

    /// Parse a single line from a `.env` file.
    pub fn parse_line(line: &str) -> Option<(String, String)> {
        let mut trimmed = line.trim_start();

        if let Some(rest) = trimmed.strip_prefix("export ") {
            trimmed = rest.trim_start();
        }

        if trimmed.is_empty() || trimmed.starts_with('#') {
            return None;
        }

        let eq_pos = trimmed.find('=')?;
        let name = trimmed[..eq_pos].trim();
        if name.is_empty() {
            return None;
        }

        let mut value = trimmed[eq_pos + 1..].trim();

        if !value.is_empty() && !value.starts_with('"') && !value.starts_with('\'') {
            if let Some(hash_pos) = value.find(" #") {
                value = value[..hash_pos].trim_end();
            }
        }

        let clean_value = if value.len() >= 2 {
            let bytes = value.as_bytes();
            let first = bytes[0];
            let last = bytes[bytes.len() - 1];
            if (first == b'"' && last == b'"') || (first == b'\'' && last == b'\'') {
                &value[1..value.len() - 1]
            } else {
                value
            }
        } else {
            value
        };

        Some((name.to_string(), clean_value.to_string()))
    }

    /// Get environment variable value from in-memory cache with zero disk I/O and zero syscalls.
    #[inline]
    pub fn get(key: &str) -> Option<String> {
        Self::ensure_loaded();
        let cache = CACHE
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        cache.get(key).filter(|v| !v.is_empty()).cloned()
    }

    /// Get environment variable or return default.
    #[inline]
    pub fn get_or(key: &str, default: &str) -> String {
        Self::get(key).unwrap_or_else(|| default.to_string())
    }

    /// Get environment variable parsed as `i64` or return default.
    #[inline]
    pub fn get_int(key: &str, default: i64) -> i64 {
        Self::get(key)
            .and_then(|v| v.trim().parse::<i64>().ok())
            .unwrap_or(default)
    }

    /// Get environment variable parsed as boolean or return default.
    #[inline]
    pub fn get_bool(key: &str, default: bool) -> bool {
        match Self::get(key) {
            Some(v) => parse_bool_str(&v),
            None => default,
        }
    }

    /// Check if variable is true (`true`, `1`, `yes`, `on`).
    #[inline]
    pub fn is_true(key: &str) -> bool {
        Self::get_bool(key, false)
    }

    /// Lock-free O(1) check: True when running in production mode (`APP_ENV=production` or `prod`).
    #[inline]
    pub fn is_production() -> bool {
        Self::ensure_loaded();
        FAST_IS_PRODUCTION.load(Ordering::Relaxed)
    }

    /// Lock-free O(1) check: True when running in development mode (`APP_ENV=development`, `dev`, `local`).
    #[inline]
    pub fn is_development() -> bool {
        Self::ensure_loaded();
        FAST_IS_DEVELOPMENT.load(Ordering::Relaxed)
    }

    /// Lock-free O(1) check: True when `APP_DEBUG=true` (or default true in development).
    #[inline]
    pub fn is_debug() -> bool {
        Self::ensure_loaded();
        FAST_IS_DEBUG.load(Ordering::Relaxed)
    }

    /// Lock-free O(1) read: Metadata/settings RAM cache TTL in milliseconds (`0` = never expire).
    #[inline]
    pub fn schema_cache_ttl_ms() -> u64 {
        Self::ensure_loaded();
        FAST_SCHEMA_CACHE_TTL_MS.load(Ordering::Relaxed)
    }

    /// Lock-free O(1) check: True when `AUTO_LOAD_RELATIONS=true`.
    #[inline]
    pub fn auto_load_relations() -> bool {
        Self::ensure_loaded();
        FAST_AUTO_LOAD_RELATIONS.load(Ordering::Relaxed)
    }

    /// Lock-free O(1) check: True when `SECURITY_HEADERS_ENABLED=true` (default true).
    #[inline]
    pub fn security_headers_enabled() -> bool {
        Self::ensure_loaded();
        FAST_SECURITY_HEADERS.load(Ordering::Relaxed)
    }

    /// Lock-free O(1) getter for `RATE_LIMIT_PER_MINUTE` (0 = disabled).
    #[inline]
    pub fn rate_limit_per_minute() -> u32 {
        Self::ensure_loaded();
        FAST_RATE_LIMIT_PER_MINUTE.load(Ordering::Relaxed)
    }

    /// Lock-free O(1) getter for `RESPONSE_FORMAT` (`Full`, `Simple`, `Raw`).
    #[inline]
    pub fn response_format() -> ResponseFormat {
        Self::ensure_loaded();
        ResponseFormat::from_u8(FAST_RESPONSE_FORMAT.load(Ordering::Relaxed))
    }

    /// Lock-free O(1) check: True when `TRUST_PROXY=true`.
    #[inline]
    pub fn trust_proxy() -> bool {
        Self::ensure_loaded();
        FAST_TRUST_PROXY.load(Ordering::Relaxed)
    }

    /// Lock-free O(1) getter for `AUTH_RATE_LIMIT_PER_MINUTE`.
    #[inline]
    pub fn auth_rate_limit_per_minute() -> u64 {
        Self::ensure_loaded();
        FAST_AUTH_RATE_LIMIT.load(Ordering::Relaxed) as u64
    }

    /// Lock-free O(1) check: True when `PADI_PUBLIC_ENABLED=true` (default false).
    #[inline]
    pub fn padi_public_enabled() -> bool {
        Self::ensure_loaded();
        FAST_PADI_PUBLIC_ENABLED.load(Ordering::Relaxed)
    }

    /// Get the cached `AppConfig` snapshot.
    #[inline]
    pub fn config() -> AppConfig {
        Self::ensure_loaded();
        APP_CONFIG
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Set an environment variable in the in-memory cache and lock-free atomic flags.
    pub fn set(key: &str, value: &str) {
        Self::ensure_loaded();
        let mut cache = CACHE
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        cache.insert(key.to_string(), value.to_string());
        refresh_derived_config(&cache);
    }

    /// Create a default English `.env` file with a random 64-character `JWT_SECRET`
    /// and `localhost` / `127.0.0.1` CORS examples if the file does not already exist.
    ///
    /// Returns `Ok(true)` if a new file was created, or `Ok(false)` if it already existed.
    pub fn ensure_default_file(path: impl AsRef<Path>) -> std::io::Result<bool> {
        Self::write_configured_file(path, &InitEnvConfig::default(), false)
    }

    /// Write a `.env` file from an [`InitEnvConfig`] with a random 64-character `JWT_SECRET`.
    ///
    /// When `overwrite` is `false` and `path` already exists, returns `Ok(false)` without modifying it.
    pub fn write_configured_file(
        path: impl AsRef<Path>,
        cfg: &InitEnvConfig,
        overwrite: bool,
    ) -> std::io::Result<bool> {
        let path = path.as_ref();
        if !overwrite && path.exists() {
            return Ok(false);
        }

        let jwt_secret = format!(
            "{}{}",
            uuid::Uuid::new_v4().simple(),
            uuid::Uuid::new_v4().simple()
        );

        let app_name = if cfg.app_name.trim().is_empty() {
            "PadiBase Studio"
        } else {
            cfg.app_name.trim()
        };
        let app_env = if cfg.app_env.trim().is_empty() {
            "development"
        } else {
            cfg.app_env.trim()
        };
        let app_host = if cfg.app_host.trim().is_empty() {
            "127.0.0.1"
        } else {
            cfg.app_host.trim()
        };
        let app_port = if cfg.app_port.trim().is_empty() {
            "8085"
        } else {
            cfg.app_port.trim()
        };
        let padi_public_dir = if cfg.padi_public_dir.trim().is_empty() {
            "./padi_public"
        } else {
            cfg.padi_public_dir.trim()
        };
        let padi_public_dir_line = if cfg.padi_public_enabled {
            format!("PADI_PUBLIC_DIR={}", format_env_value(padi_public_dir))
        } else {
            format!("# PADI_PUBLIC_DIR={}", format_env_value(padi_public_dir))
        };

        let sqlite_block = if cfg.db_driver == InitDbDriver::Sqlite {
            let db_path = if cfg.db_database.trim().is_empty() {
                "padi_data/data.db"
            } else {
                cfg.db_database.trim()
            };
            format!(
                "# ----------------------------------------------------------------------------\n\
                 # 1. SQLITE (Default - Active)\n\
                 # ----------------------------------------------------------------------------\n\
                 DB_DRIVER=sqlite\n\
                 DB_DATABASE={}\n\
                 DB_MAX_CONNECTIONS=20",
                format_env_value(db_path)
            )
        } else {
            "# ----------------------------------------------------------------------------\n\
             # 1. SQLITE (Uncomment to use SQLite)\n\
             # ----------------------------------------------------------------------------\n\
             # DB_DRIVER=sqlite\n\
             # DB_DATABASE=padi_data/data.db\n\
             # DB_MAX_CONNECTIONS=20"
                .to_string()
        };

        let mysql_block = if cfg.db_driver == InitDbDriver::MySql {
            format!(
                "# ----------------------------------------------------------------------------\n\
                 # 2. MYSQL (Active)\n\
                 # ----------------------------------------------------------------------------\n\
                 DB_DRIVER=mysql\n\
                 DB_HOST={}\n\
                 DB_PORT={}\n\
                 DB_DATABASE={}\n\
                 DB_USERNAME={}\n\
                 DB_PASSWORD={}\n\
                 DB_MAX_CONNECTIONS=20",
                format_env_value(&cfg.db_host),
                format_env_value(&cfg.db_port),
                format_env_value(&cfg.db_database),
                format_env_value(&cfg.db_username),
                format_env_value(&cfg.db_password),
            )
        } else {
            "# ----------------------------------------------------------------------------\n\
             # 2. MYSQL (Uncomment to use MySQL)\n\
             # ----------------------------------------------------------------------------\n\
             # DB_DRIVER=mysql\n\
             # DB_HOST=127.0.0.1\n\
             # DB_PORT=3306\n\
             # DB_DATABASE=db_padi\n\
             # DB_USERNAME=root\n\
             # DB_PASSWORD=\n\
             # DB_MAX_CONNECTIONS=20"
                .to_string()
        };

        let mariadb_block = if cfg.db_driver == InitDbDriver::MariaDb {
            format!(
                "# ----------------------------------------------------------------------------\n\
                 # 3. MARIADB (Active)\n\
                 # ----------------------------------------------------------------------------\n\
                 DB_DRIVER=mariadb\n\
                 DB_HOST={}\n\
                 DB_PORT={}\n\
                 DB_DATABASE={}\n\
                 DB_USERNAME={}\n\
                 DB_PASSWORD={}\n\
                 DB_MAX_CONNECTIONS=20",
                format_env_value(&cfg.db_host),
                format_env_value(&cfg.db_port),
                format_env_value(&cfg.db_database),
                format_env_value(&cfg.db_username),
                format_env_value(&cfg.db_password),
            )
        } else {
            "# ----------------------------------------------------------------------------\n\
             # 3. MARIADB (Uncomment to use MariaDB)\n\
             # ----------------------------------------------------------------------------\n\
             # DB_DRIVER=mariadb\n\
             # DB_HOST=127.0.0.1\n\
             # DB_PORT=3306\n\
             # DB_DATABASE=db_padi\n\
             # DB_USERNAME=root\n\
             # DB_PASSWORD=\n\
             # DB_MAX_CONNECTIONS=20"
                .to_string()
        };

        let postgres_block = if cfg.db_driver == InitDbDriver::Postgres {
            format!(
                "# ----------------------------------------------------------------------------\n\
                 # 4. POSTGRESQL (Active)\n\
                 # ----------------------------------------------------------------------------\n\
                 DB_DRIVER=postgres\n\
                 DB_HOST={}\n\
                 DB_PORT={}\n\
                 DB_DATABASE={}\n\
                 DB_USERNAME={}\n\
                 DB_PASSWORD={}\n\
                 DB_MAX_CONNECTIONS=20",
                format_env_value(&cfg.db_host),
                format_env_value(&cfg.db_port),
                format_env_value(&cfg.db_database),
                format_env_value(&cfg.db_username),
                format_env_value(&cfg.db_password),
            )
        } else {
            "# ----------------------------------------------------------------------------\n\
             # 4. POSTGRESQL (Uncomment to use PostgreSQL)\n\
             # ----------------------------------------------------------------------------\n\
             # DB_DRIVER=postgres\n\
             # DB_HOST=127.0.0.1\n\
             # DB_PORT=5432\n\
             # DB_DATABASE=db_padi\n\
             # DB_USERNAME=postgres\n\
             # DB_PASSWORD=postgres\n\
             # DB_MAX_CONNECTIONS=20"
                .to_string()
        };

        let active_label = match cfg.db_driver {
            InitDbDriver::Sqlite => "SQLite",
            InitDbDriver::MySql => "MySQL",
            InitDbDriver::MariaDb => "MariaDB",
            InitDbDriver::Postgres => "PostgreSQL",
        };

        let content = format!(
            r#"# ============================================================================
# PadiBase - Environment & Database Configuration (.env)
# Compatible with Padi Rust API Framework (padi_core)
# ============================================================================

APP_NAME="{app_name}"
APP_ENV={app_env}
APP_DEBUG={app_debug}
APP_HOST={app_host}
APP_PORT={app_port}

# ============================================================================
# DATABASE SELECTION
# Default: {active_label} (Active).
# To switch databases, comment out ('#') the active configuration below,
# then uncomment the database block you want to use.
# ============================================================================

{sqlite_block}

{mysql_block}

{mariadb_block}

{postgres_block}

# ----------------------------------------------------------------------------
# 5. OR USE A SINGLE FULL DATABASE_URL LINE (Optional)
# ----------------------------------------------------------------------------
# DATABASE_URL=sqlite://padi_data/data.db
# DATABASE_URL=mysql://root:@127.0.0.1:3306/db_padi
# DATABASE_URL=mariadb://root:@127.0.0.1:3306/db_padi
# DATABASE_URL=postgres://postgres:postgres@127.0.0.1:5432/db_padi

# ============================================================================
# API Response Format (Padi Rust Standard)
# Options: full (default: message, message_code, success, item, meta, debug)
#          simple (message, success, item, meta)
#          raw (raw data without envelope)
# ============================================================================
RESPONSE_FORMAT=full

# ============================================================================
# Relationships & Eager Loading (Padi Rust Standard)
# Auto-loads related models (e.g. author_id -> author: {{ id, name }})
# Global option:
#   true  = Eager load relations automatically for ALL tables globally.
#   false = Follow per-table setting configured in Dashboard (table default: false).
# ============================================================================
AUTO_LOAD_RELATIONS=false

# ============================================================================
# Security, Rate Limiting & CORS (Padi Framework Standard)
# CORS_ALLOWED_ORIGINS:
#   * = Allow all origins (default for development; restrict in production)
#   Or provide a comma-separated list of allowed origins (localhost / 127.0.0.1):
#   e.g. http://localhost:3000,http://127.0.0.1:3000,http://localhost:5173,http://127.0.0.1:5173
# ============================================================================
JWT_SECRET={jwt_secret}
# Session token lifetimes (days)
# JWT_EXPIRY_DAYS=14
# JWT_REMEMBER_DAYS=30
# ADMIN_JWT_EXPIRY_DAYS=7
CORS_ALLOWED_ORIGINS=http://localhost:3000,http://127.0.0.1:3000,http://localhost:5173,http://127.0.0.1:5173,http://localhost:8080,http://127.0.0.1:8080,http://localhost:9000,http://127.0.0.1:9000,http://localhost:4200,http://127.0.0.1:4200,http://localhost:4321,http://127.0.0.1:4321
# CORS_ALLOWED_ORIGINS=*
SECURITY_HEADERS=true
RATE_LIMIT_PER_MINUTE=0
# TRUST_PROXY=false
# TRUST_PROXY_HOPS=1
# ADMIN_UI_ENABLED: Set to false in production to disable /_padibase and /dashboard UI (returns 404).
ADMIN_UI_ENABLED=true
# PADI_PUBLIC_ENABLED: Set to true to host a public SPA/static site from PADI_PUBLIC_DIR at /.
PADI_PUBLIC_ENABLED={padi_public_enabled}
{padi_public_dir_line}
# ADMIN_ALLOWED_IPS: Comma-separated IPs allowed to access /_padibase, /dashboard, and admin APIs
#   Supports `localhost`, IPv4, IPv6 (e.g. 127.0.0.1,::1,192.168.1.10). Leave commented or `*` to allow all IPs.
# ADMIN_ALLOWED_IPS=127.0.0.1,::1
# ADMIN_2FA_SKIP_LOCAL: Skip Admin Studio Google Authenticator 2FA on direct localhost access (default: true).
#   Remote and reverse-proxied requests always require 2FA when enabled. Set false to enforce locally too.
ADMIN_2FA_SKIP_LOCAL=true
# HTTP_ALLOW_PRIVATE_NETWORKS: SSRF guard for ctx.http (JS functions) and HTTP cron jobs (default: false).
#   Blocks loopback/private/link-local (cloud metadata) targets. Relative URLs (/api/...) are always allowed.
# HTTP_ALLOW_PRIVATE_NETWORKS=false

# ============================================================================
# Multi-Node, Redis Cache & Horizontal Scaling (Optional)
# ============================================================================
# REDIS_URL: Enable Redis cache (ctx.cache & search query caching). Falls back to RAM when empty.
#   No auth          : redis://127.0.0.1:6379
#   Password only    : redis://:your_password@127.0.0.1:6379
#   Username + pass  : redis://your_username:your_password@127.0.0.1:6379/0
#   TLS (cloud/etc.) : rediss://your_username:your_password@your-redis-host:6379
#   Note: URL-encode special chars in passwords (e.g. @ -> %40, : -> %3A, / -> %2F, # -> %23).
# REDIS_URL=redis://127.0.0.1:6379
REDIS_CACHE_PREFIX=padibase:cache:
# CACHE_SEARCH_TTL_SECS: Cache GET /api/{{table}} search/list responses for N seconds (0 = disabled)
CACHE_SEARCH_TTL_SECS=0
# REALTIME_REDIS_URL: Enable cross-node Realtime SSE via Redis Pub/Sub (leave empty for single-node in-memory)
# REALTIME_REDIS_URL=redis://127.0.0.1:6379
REALTIME_REDIS_CHANNEL=padibase:realtime
# REALTIME_CHANNEL_CAPACITY=4096
# REALTIME_MAX_CONNECTIONS=1000
# STORAGE_DIR: Custom shared storage path (e.g. NFS/EFS mount). Defaults to <data_dir>/storage
# STORAGE_DIR=/mnt/nfs/padibase_storage
# STORAGE_MAX_TOTAL_MB: Optional total local storage quota in MiB (0 = unlimited)
# STORAGE_MAX_TOTAL_MB=0
# STORAGE_DRIVER: local (default) | s3 (S3 / MinIO / Cloudflare R2 / Spaces)
STORAGE_DRIVER=local
# S3_ENDPOINT=https://s3.ap-southeast-1.amazonaws.com
# S3_BUCKET=my-padibase-bucket
# S3_REGION=ap-southeast-1
# S3_ACCESS_KEY=
# S3_SECRET_KEY=
# S3_FORCE_PATH_STYLE=true
# S3_PREFIX=
# CRON_ENABLED: Set to false on worker nodes if a dedicated node or external scheduler runs cron jobs
CRON_ENABLED=true
# CRON_DISTRIBUTED_LOCK: Atomic DB lock in `_cron_locks` so only 1 node executes each scheduled job per minute
CRON_DISTRIBUTED_LOCK=true
# SCHEMA_CACHE_TTL_SECS: Refresh `_tables` & `_params` RAM cache every N seconds (0 = never expire, default: 0)
# SCHEMA_CACHE_TTL_SECS=0
# SCHEMA_PREWARM: Load table metadata & relations into RAM in background at startup (default: true)
# SCHEMA_PREWARM=true

# ============================================================================
# SMTP & Outgoing Email Configuration (PadiBase Standard)
# Can also be configured directly from Dashboard -> Settings -> Mail & SMTP
# ============================================================================
SMTP_ENABLED=false
SMTP_HOST=smtp.example.com
SMTP_PORT=587
SMTP_USERNAME=
SMTP_PASSWORD=
SMTP_ENCRYPTION=starttls # starttls | tls | none
SMTP_FROM_NAME="{app_name}"
SMTP_FROM_ADDRESS=noreply@example.com
"#,
            app_name = app_name.replace('"', ""),
            app_env = app_env,
            app_debug = cfg.app_debug,
            app_host = app_host,
            app_port = app_port,
            padi_public_enabled = cfg.padi_public_enabled,
            padi_public_dir_line = padi_public_dir_line,
            active_label = active_label,
            sqlite_block = sqlite_block,
            mysql_block = mysql_block,
            mariadb_block = mariadb_block,
            postgres_block = postgres_block,
            jwt_secret = jwt_secret,
        );

        let mut file = if overwrite {
            fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(path)?
        } else {
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
            {
                Ok(f) => f,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => return Ok(false),
                Err(e) => return Err(e),
            }
        };

        file.write_all(content.as_bytes())?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::Env;
    use std::fs;

    #[test]
    fn ensure_default_file_creates_english_env_with_cors_examples_and_random_jwt() {
        let path = std::env::temp_dir().join(format!(
            "padibase_test_env_{}.env",
            uuid::Uuid::new_v4().simple()
        ));
        let _ = fs::remove_file(&path);

        let created = Env::ensure_default_file(&path).expect("first call should succeed");
        assert!(created);

        let contents = fs::read_to_string(&path).expect("created .env should be readable");
        assert!(contents.contains("DATABASE SELECTION"));
        assert!(contents.contains("Default: SQLite (Active)."));
        assert!(contents.contains("Uncomment to use MySQL"));
        assert!(contents.contains(
            "http://localhost:3000,http://127.0.0.1:3000,http://localhost:5173,http://127.0.0.1:5173"
        ));

        let jwt_line = contents
            .lines()
            .find(|l| l.starts_with("JWT_SECRET="))
            .expect("JWT_SECRET line should exist");
        let jwt_val = jwt_line.trim_start_matches("JWT_SECRET=");
        assert_eq!(jwt_val.len(), 64);
        assert_ne!(jwt_val, "PadiBase_default_secure_secret_key_change_me_in_prod");

        for indonesian in ["Aktif", "Untuk ganti", "jika ingin", "tanpa envelope"] {
            assert!(
                !contents.contains(indonesian),
                "unexpected Indonesian text found: {indonesian}"
            );
        }

        let created_again = Env::ensure_default_file(&path).expect("second call should succeed");
        assert!(!created_again);

        let contents_after = fs::read_to_string(&path).expect("file should remain readable");
        assert_eq!(contents, contents_after);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn write_configured_file_supports_mysql_and_postgres_and_overwrite() {
        use super::{InitDbDriver, InitEnvConfig};

        let path = std::env::temp_dir().join(format!(
            "padibase_test_init_{}.env",
            uuid::Uuid::new_v4().simple()
        ));
        let _ = fs::remove_file(&path);

        let mysql_cfg = InitEnvConfig {
            app_name: "My Padi App".to_string(),
            app_env: "production".to_string(),
            app_debug: false,
            app_host: "0.0.0.0".to_string(),
            app_port: "9090".to_string(),
            padi_public_enabled: true,
            padi_public_dir: "./custom_public".to_string(),
            db_driver: InitDbDriver::MySql,
            db_host: "10.0.0.5".to_string(),
            db_port: "3307".to_string(),
            db_database: "prod_db".to_string(),
            db_username: "padi_user".to_string(),
            db_password: "secret #1".to_string(),
        };

        let created = Env::write_configured_file(&path, &mysql_cfg, false)
            .expect("writing mysql .env should succeed");
        assert!(created);

        let contents = fs::read_to_string(&path).expect("mysql .env should be readable");
        assert!(contents.contains("APP_NAME=\"My Padi App\""));
        assert!(contents.contains("APP_ENV=production"));
        assert!(contents.contains("APP_DEBUG=false"));
        assert!(contents.contains("DB_DRIVER=mysql"));
        assert!(contents.contains("DB_HOST=10.0.0.5"));
        assert!(contents.contains("DB_PORT=3307"));
        assert!(contents.contains("DB_DATABASE=prod_db"));
        assert!(contents.contains("DB_USERNAME=padi_user"));
        assert!(contents.contains("DB_PASSWORD=\"secret #1\""));
        assert!(contents.contains("PADI_PUBLIC_ENABLED=true"));
        assert!(contents.contains("PADI_PUBLIC_DIR=./custom_public"));
        assert!(contents.contains("# DB_DRIVER=sqlite"));
        assert!(contents.contains("# DB_DRIVER=postgres"));

        // Without overwrite=true, should return false
        let skipped = Env::write_configured_file(&path, &mysql_cfg, false)
            .expect("non-overwrite should succeed with false");
        assert!(!skipped);

        // With overwrite=true, should update to postgres
        let pg_cfg = InitEnvConfig {
            db_driver: InitDbDriver::Postgres,
            db_port: "5432".to_string(),
            db_username: "pg_admin".to_string(),
            db_password: "pg_secret".to_string(),
            ..mysql_cfg
        };
        let overwritten = Env::write_configured_file(&path, &pg_cfg, true)
            .expect("overwrite should succeed");
        assert!(overwritten);

        let pg_contents = fs::read_to_string(&path).expect("pg .env should be readable");
        assert!(pg_contents.contains("DB_DRIVER=postgres"));
        assert!(pg_contents.contains("DB_USERNAME=pg_admin"));
        assert!(pg_contents.contains("# DB_DRIVER=mysql"));

        let _ = fs::remove_file(&path);
    }
}
