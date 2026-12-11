//! Cache Service for PadiBase (Redis + Automatic In-Memory RAM Fallback)
//!
//! Uses `REDIS_URL` (or falls back to `REALTIME_REDIS_URL` if set) for distributed
//! Redis caching (`GET`, `SET`/`SETEX`, `DEL`, `SCAN` prefix invalidation).
//! When no Redis URL is configured, transparently falls back to a thread-safe
//! in-memory TTL cache so `ctx.cache` and search caching work out of the box.

use anyhow::{anyhow, Result};
use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};
use std::time::{Duration, Instant};
use tokio::io::{AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::sync::Mutex;

use super::env::Env;
use super::realtime::{connect_redis, encode_resp_cmd, read_resp_value, RespValue};

struct MemoryEntry {
    value: String,
    expires_at: Option<Instant>,
}

static MEMORY_CACHE: LazyLock<RwLock<HashMap<String, MemoryEntry>>> =
    LazyLock::new(|| RwLock::new(HashMap::with_capacity(256)));

static REDIS_CONN: LazyLock<Mutex<Option<BufReader<TcpStream>>>> =
    LazyLock::new(|| Mutex::new(None));

fn redis_url() -> Option<String> {
    Env::get("REDIS_URL")
        .filter(|s| !s.trim().is_empty())
        .or_else(|| Env::get("REALTIME_REDIS_URL").filter(|s| !s.trim().is_empty()))
}

fn cache_prefix() -> String {
    let raw = Env::get_or("REDIS_CACHE_PREFIX", "padibase:cache:");
    if raw.ends_with(':') {
        raw
    } else {
        format!("{}:", raw)
    }
}

fn full_key(key: &str) -> String {
    format!("{}{}", cache_prefix(), key)
}

async fn exec_redis_cmd(args: &[&str]) -> Result<RespValue> {
    let url = redis_url().ok_or_else(|| anyhow!("REDIS_URL not configured"))?;
    let mut guard = REDIS_CONN.lock().await;

    for attempt in 0..2 {
        if guard.is_none() {
            *guard = Some(connect_redis(&url).await?);
        }
        if let Some(ref mut reader) = *guard {
            let cmd = encode_resp_cmd(args);
            let res = async {
                reader.get_mut().write_all(&cmd).await?;
                reader.get_mut().flush().await?;
                read_resp_value(reader).await
            }
            .await;

            match res {
                Ok(RespValue::Error(e)) => return Err(anyhow!("Redis error: {}", e)),
                Ok(val) => return Ok(val),
                Err(e) => {
                    *guard = None;
                    if attempt == 1 {
                        return Err(e);
                    }
                }
            }
        }
    }

    Err(anyhow!("Redis command failed"))
}

pub struct Cache;

impl Cache {
    /// Returns `true` when `REDIS_URL` (or `REALTIME_REDIS_URL`) is configured.
    #[inline]
    pub fn is_redis_enabled() -> bool {
        redis_url().is_some()
    }

    /// TTL in seconds for built-in record list/search caching (`CACHE_SEARCH_TTL_SECS`, `0` = disabled).
    #[inline]
    pub fn record_search_ttl_secs() -> u64 {
        Env::get_int("CACHE_SEARCH_TTL_SECS", 0).max(0) as u64
    }

    /// Retrieve a cached string value by key.
    pub async fn get(key: &str) -> Option<String> {
        let fkey = full_key(key);
        if Self::is_redis_enabled() {
            match exec_redis_cmd(&["GET", &fkey]).await {
                Ok(RespValue::Bulk(Some(bytes))) => String::from_utf8(bytes).ok(),
                Ok(_) => None,
                Err(e) => {
                    tracing::warn!("Redis GET '{}' failed: {}", key, e);
                    None
                }
            }
        } else {
            let now = Instant::now();
            let cache = MEMORY_CACHE
                .read()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(entry) = cache.get(&fkey) {
                if entry.expires_at.map_or(true, |exp| exp > now) {
                    return Some(entry.value.clone());
                }
            }
            None
        }
    }

    /// Store a string value in cache with optional TTL in seconds (`0` = no expiry).
    pub async fn set(key: &str, value: &str, ttl_secs: u64) -> Result<()> {
        let fkey = full_key(key);
        if Self::is_redis_enabled() {
            if ttl_secs > 0 {
                let ttl_str = ttl_secs.to_string();
                exec_redis_cmd(&["SETEX", &fkey, &ttl_str, value]).await?;
            } else {
                exec_redis_cmd(&["SET", &fkey, value]).await?;
            }
        } else {
            let expires_at = if ttl_secs > 0 {
                Some(Instant::now() + Duration::from_secs(ttl_secs))
            } else {
                None
            };
            let mut cache = MEMORY_CACHE
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if cache.len() >= 10_000 {
                let now = Instant::now();
                cache.retain(|_, v| v.expires_at.map_or(true, |exp| exp > now));
            }
            cache.insert(
                fkey,
                MemoryEntry {
                    value: value.to_string(),
                    expires_at,
                },
            );
        }
        Ok(())
    }

    /// Delete a single cache key.
    pub async fn del(key: &str) -> Result<()> {
        let fkey = full_key(key);
        if Self::is_redis_enabled() {
            let _ = exec_redis_cmd(&["DEL", &fkey]).await?;
        } else {
            let mut cache = MEMORY_CACHE
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            cache.remove(&fkey);
        }
        Ok(())
    }

    /// Delete all cache keys starting with `prefix`.
    pub async fn del_prefix(prefix: &str) -> Result<usize> {
        let fprefix = full_key(prefix);
        if Self::is_redis_enabled() {
            let pattern = format!("{}*", fprefix);
            let mut cursor = "0".to_string();
            let mut deleted = 0usize;

            loop {
                let resp = exec_redis_cmd(&["SCAN", &cursor, "MATCH", &pattern, "COUNT", "200"]).await?;
                let RespValue::Array(Some(mut parts)) = resp else {
                    break;
                };
                if parts.len() < 2 {
                    break;
                }
                let next_cursor = match parts.remove(0) {
                    RespValue::Bulk(Some(b)) => String::from_utf8_lossy(&b).into_owned(),
                    _ => "0".to_string(),
                };
                if let RespValue::Array(Some(keys_arr)) = parts.remove(0) {
                    let keys: Vec<String> = keys_arr
                        .into_iter()
                        .filter_map(|v| match v {
                            RespValue::Bulk(Some(b)) => String::from_utf8(b).ok(),
                            _ => None,
                        })
                        .collect();
                    if !keys.is_empty() {
                        let mut args: Vec<&str> = Vec::with_capacity(1 + keys.len());
                        args.push("DEL");
                        for k in &keys {
                            args.push(k.as_str());
                        }
                        let _ = exec_redis_cmd(&args).await?;
                        deleted += keys.len();
                    }
                }
                if next_cursor == "0" {
                    break;
                }
                cursor = next_cursor;
            }
            Ok(deleted)
        } else {
            let mut cache = MEMORY_CACHE
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let before = cache.len();
            cache.retain(|k, _| !k.starts_with(&fprefix));
            Ok(before.saturating_sub(cache.len()))
        }
    }
}
