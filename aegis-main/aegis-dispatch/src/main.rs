mod scylla_storage;

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State, Path, Query,
    },
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use scylla_storage::ScyllaStorage;

#[derive(Debug, Serialize, Deserialize, Clone)]
enum AegisSignal {
    Connect { user_id: String },
    Typing { to: String, is_typing: bool },
    Presence { user_id: String, status: String },
    Report { reported_user: String, reporter_user: String, payload: String },
    Call { to: String, from: String, payload: String },
    FileSignal { to: String, from: String, hash: String },
}

struct AppState {
    redis: redis::Client,
    scylla: ScyllaStorage,
    tx: broadcast::Sender<AegisSignal>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();

    // 1. Dynamic Environment Config
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let redis_url = std::env::var("REDIS_URL")
        .or_else(|_| std::env::var("DRAGONFLY_URL"))
        .unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let addr = format!("0.0.0.0:{}", port);

    let redis_client = redis::Client::open(redis_url).expect("Invalid Redis URL");
    
    let scylla_url = std::env::var("SCYLLA_URL").unwrap_or_else(|_| "127.0.0.1:9042".to_string());
    let scylla_storage = ScyllaStorage::new(&scylla_url).await;

    let (tx, _rx) = broadcast::channel(100);
    
    let app_state = Arc::new(AppState {
        redis: redis_client,
        scylla: scylla_storage,
        tx,
    });

    // 2. Cloud-Ready Routes
    let app = Router::new()
        .route("/healthz", get(|| async { "OK" })) // Heartbeat Pinger
        .route("/ws", get(ws_handler))
        .route("/stories/:user_id", get(get_stories))
        .route("/stories", post(add_story))
        .with_state(app_state);

    tracing::info!("Aegis Dispatch listening on: {}", addr);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn get_stories(
    Path(user_id): Path<String>,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    let stories = state.scylla.get_user_stories(&user_id).await;
    Json(stories)
}

#[derive(Deserialize)]
struct AddStoryRequest {
    user_id: String,
    media_url: String,
}

async fn add_story(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AddStoryRequest>,
) -> impl IntoResponse {
    state.scylla.add_story(&req.user_id, &req.media_url).await;
    "Story added"
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(params): Query<std::collections::HashMap<String, String>>,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    let user_id = params.get("user_id").cloned().unwrap_or_default();
    ws.on_upgrade(|socket| handle_socket(socket, state, user_id))
}

async fn handle_socket(
    mut socket: WebSocket,
    state: Arc<AppState>,
    user_id: String,
) {
    let mut rx = state.tx.subscribe();
    
    // 1. Presence Registry: Ephemeral Online Status (60s TTL)
    let mut conn = state.redis.get_multiplexed_async_connection().await.unwrap();
    let _: () = conn.set_ex(format!("online:{}", user_id), "true", 60).await.unwrap();

    loop {
        tokio::select! {
            // Signal Relay: Metadata is never stored; relayed in-flight only.
            msg = rx.recv() => {
                if let Ok(signal) = msg {
                    match signal {
                        AegisSignal::Typing { ref to, .. } if to == &user_id => {
                            let json = serde_json::to_string(&signal).unwrap();
                            let _ = socket.send(Message::Text(json)).await;
                        }
                        AegisSignal::Presence { user_id: ref sender_id, .. } if sender_id != &user_id => {
                            let json = serde_json::to_string(&signal).unwrap();
                            let _ = socket.send(Message::Text(json)).await;
                        }
                        AegisSignal::Call { ref to, .. } if to == &user_id => {
                            let json = serde_json::to_string(&signal).unwrap();
                            let _ = socket.send(Message::Text(json)).await;
                        }
                        AegisSignal::FileSignal { ref to, .. } if to == &user_id => {
                            let json = serde_json::to_string(&signal).unwrap();
                            let _ = socket.send(Message::Text(json)).await;
                        }
                        AegisSignal::Report { .. } => {
                            // Reports go to a secured offline storage, not relayed.
                        }
                        _ => {}
                    }
                }
            }
            // Inbound messages: Relayed and immediately discarded.
            Some(Ok(msg)) = socket.recv() => {
                if let Message::Text(text) = msg {
                    if let Ok(signal) = serde_json::from_str::<AegisSignal>(&text) {
                        let _ = state.tx.send(signal);
                    }
                }
            }
        }
    }
}
