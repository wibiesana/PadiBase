use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode},
    response::sse::{Event, KeepAlive, Sse},
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::{convert::Infallible, time::Duration};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

use crate::core::app::AppState;
use crate::core::auth::{authenticate_with_query_token, check_permission, Claims, RecordAction};
use crate::core::db::get_collection_by_name_or_id;
use crate::core::env::Env;

#[derive(Deserialize, Default)]
pub struct RealtimeQuery {
    /// `EventSource` cannot set headers, so a token may be passed as `?token=`.
    pub token: Option<String>,
    /// Optional comma-separated list of table names to subscribe to (e.g. `?tables=orders,messages`).
    pub tables: Option<String>,
    /// Optional single table name alias (e.g. `?table=orders`).
    pub table: Option<String>,
}

fn parse_table_filter(query: &RealtimeQuery) -> Option<Arc<HashSet<String>>> {
    let mut set = HashSet::new();
    if let Some(ref raw) = query.tables {
        for part in raw.split(',') {
            let trimmed = part.trim();
            if !trimmed.is_empty() {
                set.insert(trimmed.to_string());
            }
        }
    }
    if let Some(ref single) = query.table {
        let trimmed = single.trim();
        if !trimmed.is_empty() {
            set.insert(trimmed.to_string());
        }
    }
    if set.is_empty() {
        None
    } else {
        Some(Arc::new(set))
    }
}

static ACTIVE_STREAMS: AtomicUsize = AtomicUsize::new(0);

/// Releases one SSE slot when the client disconnects and the stream is dropped.
struct StreamSlot;

impl Drop for StreamSlot {
    fn drop(&mut self) {
        ACTIVE_STREAMS.fetch_sub(1, Ordering::AcqRel);
    }
}

fn max_streams() -> usize {
    Env::get_int("REALTIME_MAX_CONNECTIONS", 1000).max(1) as usize
}

/// Realtime events are filtered per subscriber with the collection's `list` rule, so a client
/// never receives events for collections it could not list through the REST API.
pub async fn realtime_sse(
    State(state): State<AppState>,
    Query(query): Query<RealtimeQuery>,
    headers: HeaderMap,
) -> Response {
    let auth = match authenticate_with_query_token(&state, &headers, query.token.as_deref()).await {
        Ok(a) => a,
        Err(e) => return e.into_response(),
    };

    // Connection cap (each stream holds a broadcast receiver + task)
    if ACTIVE_STREAMS.fetch_add(1, Ordering::AcqRel) >= max_streams() {
        ACTIVE_STREAMS.fetch_sub(1, Ordering::AcqRel);
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "code": 503, "message": "Too many realtime connections." })),
        )
            .into_response();
    }
    let slot = Arc::new(StreamSlot);

    let rx = state.realtime.subscribe();
    let table_filter = parse_table_filter(&query);
    let auth: Option<Arc<Claims>> = auth.map(Arc::new);
    let is_admin = auth.as_deref().map(|c| c.is_admin()).unwrap_or(false);
    let state_clone = state.clone();
    let db = state.db.clone();

    let stream = BroadcastStream::new(rx).then(move |msg| {
        let state_clone = state_clone.clone();
        let db = db.clone();
        let auth = auth.clone();
        let table_filter = table_filter.clone();
        let _slot = slot.clone();
        async move {
            match msg {
                Ok(event) => {
                    if let Some(ref claims) = auth {
                        if chrono::Utc::now().timestamp() >= claims.exp {
                            return None;
                        }
                        if crate::core::auth::check_claims_session(&state_clone, claims)
                            .await
                            .is_err()
                        {
                            return None;
                        }
                    }

                    if let Some(ref filter) = table_filter {
                        if !filter.contains(&event.table) {
                            return None;
                        }
                    }

                    if !is_admin {
                        let col_opt = match db.get_cached_collection(&event.table) {
                            Some(col) => Some(col),
                            None => get_collection_by_name_or_id(&db, &event.table).await.ok().flatten(),
                        };
                        let col = match col_opt {
                            Some(c) => c,
                            None => return None,
                        };
                        if check_permission(RecordAction::List, &col, auth.as_deref(), event.record.as_object()).is_err() {
                            return None;
                        }
                        if let Some(allowed) = col.effective_resource_fields(Some("list")) {
                            if !allowed.iter().any(|f| f == "*") {
                                if let Some(obj) = event.record.as_object() {
                                    let mut projected = serde_json::Map::new();
                                    for (k, v) in obj {
                                        if k.eq_ignore_ascii_case("passwordHash")
                                            || k.eq_ignore_ascii_case("password")
                                            || k.eq_ignore_ascii_case("tokenKey")
                                            || k.eq_ignore_ascii_case("remember_token")
                                        {
                                            continue;
                                        }
                                        if k.eq_ignore_ascii_case("id")
                                            || allowed.iter().any(|af| af.eq_ignore_ascii_case(k))
                                        {
                                            projected.insert(k.clone(), v.clone());
                                        }
                                    }
                                    let payload = serde_json::json!({
                                        "action": event.action,
                                        "table": event.table,
                                        "collection": event.collection,
                                        "record": serde_json::Value::Object(projected),
                                    })
                                    .to_string();
                                    return Some(Ok::<Event, Infallible>(
                                        Event::default().data(payload),
                                    ));
                                }
                            }
                        }
                    }

                    Some(Ok::<Event, Infallible>(
                        Event::default().data(event.serialized_json.as_ref()),
                    ))
                }
                // Slow consumer: tell the client it missed events so it can resync.
                Err(_) => Some(Ok(Event::default().event("lagged").data("resync"))),
            }
        }
    });
    let stream = stream.filter_map(|e| e);

    let mut res = Sse::new(stream)
        .keep_alive(
            KeepAlive::new()
                .interval(Duration::from_secs(15))
                .text("keep-alive-ping"),
        )
        .into_response();

    let headers_mut = res.headers_mut();
    headers_mut.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-cache, no-transform"),
    );
    headers_mut.insert(
        HeaderName::from_static("x-accel-buffering"),
        HeaderValue::from_static("no"),
    );
    res
}
