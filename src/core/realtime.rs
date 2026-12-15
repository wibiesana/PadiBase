use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::ops::Deref;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::sync::{broadcast, mpsc};
use tracing::{info, warn};

use super::env::Env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealtimeMessage {
    pub action: String, // "create", "update", "delete"
    pub table: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collection: Option<String>,
    pub record: serde_json::Value,
}

impl RealtimeMessage {
    pub fn new(action: impl Into<String>, table: impl Into<String>, record: serde_json::Value) -> Self {
        let t = table.into();
        Self {
            action: action.into(),
            table: t.clone(),
            collection: Some(t),
            record,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RealtimeEvent {
    pub message: RealtimeMessage,
    /// Pre-serialized JSON payload shared across all SSE subscribers.
    pub serialized_json: Arc<str>,
}

impl RealtimeEvent {
    pub fn from_message(message: RealtimeMessage) -> Self {
        let json = serde_json::to_string(&message).unwrap_or_default();
        Self {
            message,
            serialized_json: Arc::from(json),
        }
    }
}

impl Deref for RealtimeEvent {
    type Target = RealtimeMessage;

    fn deref(&self) -> &Self::Target {
        &self.message
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct RedisRealtimeEnvelope {
    node_id: String,
    message: RealtimeMessage,
}

#[derive(Serialize)]
struct RedisRealtimeEnvelopeRef<'a> {
    node_id: &'a str,
    message: &'a RealtimeMessage,
}

#[derive(Clone)]
pub struct RealtimeHub {
    sender: broadcast::Sender<Arc<RealtimeEvent>>,
    node_id: String,
    redis_pub_tx: Option<mpsc::Sender<String>>,
}

impl RealtimeHub {
    pub fn new() -> Self {
        let capacity = Env::get_int("REALTIME_CHANNEL_CAPACITY", 4096).clamp(256, 65_536) as usize;
        let (sender, _) = broadcast::channel(capacity);
        let node_id = uuid::Uuid::new_v4().to_string();

        let redis_pub_tx = Env::get("REALTIME_REDIS_URL")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .and_then(|redis_url| {
                if tokio::runtime::Handle::try_current().is_err() {
                    return None;
                }
                let channel = Env::get_or("REALTIME_REDIS_CHANNEL", "padibase:realtime");
                let (tx, rx) = mpsc::channel::<String>(10_000);

                tokio::spawn(redis_publisher_loop(redis_url.clone(), channel.clone(), rx));
                tokio::spawn(redis_subscriber_loop(
                    redis_url,
                    channel.clone(),
                    node_id.clone(),
                    sender.clone(),
                ));
                info!("RealtimeHub: Redis Pub/Sub enabled on channel '{}'", channel);
                Some(tx)
            });

        Self {
            sender,
            node_id,
            redis_pub_tx,
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Arc<RealtimeEvent>> {
        self.sender.subscribe()
    }

    pub fn broadcast(&self, message: RealtimeMessage) {
        let has_local = self.sender.receiver_count() > 0;
        let has_redis = self.redis_pub_tx.is_some();
        if !has_local && !has_redis {
            return;
        }

        if let Some(ref tx) = self.redis_pub_tx {
            let env = RedisRealtimeEnvelopeRef {
                node_id: &self.node_id,
                message: &message,
            };
            if let Ok(json_str) = serde_json::to_string(&env) {
                // Bounded queue: drop the event if Redis is slow/down instead of growing memory.
                let _ = tx.try_send(json_str);
            }
        }

        if has_local {
            let event = Arc::new(RealtimeEvent::from_message(message));
            let _ = self.sender.send(event);
        }
    }
}

struct RedisConfig {
    addr: String,
    password: Option<String>,
    db: Option<String>,
}

fn parse_redis_url(raw: &str) -> Result<RedisConfig> {
    let trimmed = raw.trim();
    let without_scheme = trimmed
        .strip_prefix("redis://")
        .ok_or_else(|| anyhow!("Unsupported Redis URL scheme (expected redis://): {}", trimmed))?;

    let (auth_part, host_db) = match without_scheme.rsplit_once('@') {
        Some((auth, rest)) => (Some(auth), rest),
        None => (None, without_scheme),
    };

    let password = auth_part.and_then(|a| {
        let p = a.split_once(':').map(|(_, pass)| pass).unwrap_or(a);
        if p.is_empty() { None } else { Some(p.to_string()) }
    });

    let (host_port, db) = match host_db.split_once('/') {
        Some((hp, d)) if !d.trim().is_empty() => (hp, Some(d.trim().to_string())),
        Some((hp, _)) => (hp, None),
        None => (host_db, None),
    };

    let addr = if host_port.contains(':') {
        host_port.to_string()
    } else {
        format!("{}:6379", host_port)
    };

    Ok(RedisConfig { addr, password, db })
}

pub(crate) fn encode_resp_cmd(args: &[&str]) -> Vec<u8> {
    let mut buf = format!("*{}\r\n", args.len()).into_bytes();
    for arg in args {
        buf.extend_from_slice(format!("${}\r\n", arg.len()).as_bytes());
        buf.extend_from_slice(arg.as_bytes());
        buf.extend_from_slice(b"\r\n");
    }
    buf
}

#[derive(Debug)]
pub(crate) enum RespValue {
    Simple,
    Error(String),
    Integer,
    Bulk(Option<Vec<u8>>),
    Array(Option<Vec<RespValue>>),
}

async fn read_line_crlf(reader: &mut BufReader<TcpStream>) -> Result<String> {
    let mut line = String::new();
    let n = reader.read_line(&mut line).await?;
    if n == 0 {
        return Err(anyhow!("EOF from Redis"));
    }
    Ok(line.trim_end_matches(&['\r', '\n'][..]).to_string())
}

pub(crate) fn read_resp_value<'a>(
    reader: &'a mut BufReader<TcpStream>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<RespValue>> + Send + 'a>> {
    Box::pin(async move {
        let line = read_line_crlf(reader).await?;
        let (prefix, rest) = line
            .split_at_checked(1)
            .ok_or_else(|| anyhow!("Empty RESP line"))?;
        match prefix {
            "+" => Ok(RespValue::Simple),
            "-" => Ok(RespValue::Error(rest.to_string())),
            ":" => {
                let _ = rest.parse::<i64>()?;
                Ok(RespValue::Integer)
            }
            "$" => {
                let len = rest.parse::<isize>()?;
                if len < 0 {
                    return Ok(RespValue::Bulk(None));
                }
                let mut buf = vec![0u8; len as usize];
                reader.read_exact(&mut buf).await?;
                let mut crlf = [0u8; 2];
                reader.read_exact(&mut crlf).await?;
                Ok(RespValue::Bulk(Some(buf)))
            }
            "*" => {
                let count = rest.parse::<isize>()?;
                if count < 0 {
                    return Ok(RespValue::Array(None));
                }
                let mut items = Vec::with_capacity(count as usize);
                for _ in 0..count {
                    items.push(read_resp_value(reader).await?);
                }
                Ok(RespValue::Array(Some(items)))
            }
            other => Err(anyhow!("Unexpected RESP prefix: {}", other)),
        }
    })
}

pub(crate) async fn connect_redis(url: &str) -> Result<BufReader<TcpStream>> {
    let cfg = parse_redis_url(url)?;
    let stream = TcpStream::connect(&cfg.addr).await?;
    let _ = stream.set_nodelay(true);
    let mut reader = BufReader::new(stream);

    if let Some(ref pass) = cfg.password {
        reader.get_mut().write_all(&encode_resp_cmd(&["AUTH", pass])).await?;
        reader.get_mut().flush().await?;
        if let RespValue::Error(e) = read_resp_value(&mut reader).await? {
            return Err(anyhow!("Redis AUTH failed: {}", e));
        }
    }
    if let Some(ref db) = cfg.db {
        reader.get_mut().write_all(&encode_resp_cmd(&["SELECT", db])).await?;
        reader.get_mut().flush().await?;
        if let RespValue::Error(e) = read_resp_value(&mut reader).await? {
            return Err(anyhow!("Redis SELECT failed: {}", e));
        }
    }
    Ok(reader)
}

async fn redis_publisher_loop(
    redis_url: String,
    channel: String,
    mut rx: mpsc::Receiver<String>,
) {
    let mut conn: Option<BufReader<TcpStream>> = None;
    let mut batch: Vec<String> = Vec::with_capacity(64);

    while let Some(first) = rx.recv().await {
        batch.clear();
        batch.push(first);
        while batch.len() < 64 {
            match rx.try_recv() {
                Ok(next) => batch.push(next),
                Err(_) => break,
            }
        }

        if conn.is_none() {
            match connect_redis(&redis_url).await {
                Ok(c) => conn = Some(c),
                Err(e) => {
                    warn!("RealtimeHub Redis publisher connect error: {}", e);
                    continue;
                }
            }
        }

        if let Some(ref mut reader) = conn {
            let mut pipeline_buf = Vec::with_capacity(batch.len() * 256);
            for payload in &batch {
                pipeline_buf.extend_from_slice(&encode_resp_cmd(&["PUBLISH", &channel, payload]));
            }
            let count = batch.len();
            let res = async {
                reader.get_mut().write_all(&pipeline_buf).await?;
                reader.get_mut().flush().await?;
                for _ in 0..count {
                    let _ = read_resp_value(reader).await?;
                }
                Ok::<(), anyhow::Error>(())
            }
            .await;

            if let Err(e) = res {
                warn!("RealtimeHub Redis publish error (reconnecting): {}", e);
                conn = None;
            }
        }
    }
}

async fn redis_subscriber_loop(
    redis_url: String,
    channel: String,
    self_node_id: String,
    sender: broadcast::Sender<Arc<RealtimeEvent>>,
) {
    let mut backoff_ms: u64 = 500;
    loop {
        match connect_redis(&redis_url).await {
            Ok(mut reader) => {
                if let Err(e) = reader
                    .get_mut()
                    .write_all(&encode_resp_cmd(&["SUBSCRIBE", &channel]))
                    .await
                {
                    warn!("RealtimeHub Redis SUBSCRIBE write failed: {}", e);
                    tokio::time::sleep(std::time::Duration::from_millis(backoff_ms)).await;
                    backoff_ms = (backoff_ms * 2).min(3000);
                    continue;
                }
                let _ = reader.get_mut().flush().await;
                backoff_ms = 500;

                loop {
                    match read_resp_value(&mut reader).await {
                        Ok(RespValue::Array(Some(items))) if items.len() >= 3 => {
                            let is_msg = matches!(
                                &items[0],
                                RespValue::Bulk(Some(b)) if b.as_slice() == b"message"
                            );
                            if is_msg && sender.receiver_count() > 0 {
                                if let RespValue::Bulk(Some(payload_bytes)) = &items[2] {
                                    if let Ok(env) =
                                        serde_json::from_slice::<RedisRealtimeEnvelope>(payload_bytes)
                                    {
                                        if env.node_id != self_node_id {
                                            let event = Arc::new(RealtimeEvent::from_message(env.message));
                                            let _ = sender.send(event);
                                        }
                                    }
                                }
                            }
                        }
                        Ok(_) => {}
                        Err(e) => {
                            warn!("RealtimeHub Redis subscriber disconnected: {}", e);
                            break;
                        }
                    }
                }
            }
            Err(e) => {
                warn!("RealtimeHub Redis subscriber connect error: {}", e);
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(backoff_ms)).await;
        backoff_ms = (backoff_ms * 2).min(3000);
    }
}
