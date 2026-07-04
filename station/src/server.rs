//! Axum HTTP server: serves the static dashboard and a WebSocket route
//! that streams telemetry to the browser.

use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::Json;
use serde::Deserialize;
use tower_http::services::ServeDir;

use crate::logs::Logger;
use crate::udp::ConfigSender;
use crate::ws::TelemetryBus;

#[derive(Clone)]
pub struct AppState {
    pub telemetry: TelemetryBus,
    pub logger: Logger,
    pub config_tx: ConfigSender,
}

pub fn router(state: Arc<AppState>) -> axum::Router {
    axum::Router::new()
        .route("/api/config", post(post_config))
        .route("/ws", get(ws_handler))
        .fallback_service(ServeDir::new("station/static"))
        .with_state(state)
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| ws_loop(socket, state))
}

async fn ws_loop(mut socket: WebSocket, state: Arc<AppState>) {
    let mut rx = state.telemetry.subscribe();
    while let Ok(msg) = rx.recv().await {
        if socket.send(Message::Text(msg)).await.is_err() {
            break;
        }
    }
}

#[derive(Debug, Deserialize)]
struct ConfigRequest {
    kp: f32,
    ki: f32,
    kd: f32,
    base_speed: f32,
    max_turn: f32,
    run: bool,
}

async fn post_config(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ConfigRequest>,
) -> impl IntoResponse {
    let cfg = protocol::ConfigFrame {
        seq: 0, // station should track its own counter in a real impl
        kp: req.kp,
        ki: req.ki,
        kd: req.kd,
        base_speed: req.base_speed,
        max_turn: req.max_turn,
        run: req.run,
    };
    match state.config_tx.send(&cfg).await {
        Ok(_) => (axum::http::StatusCode::OK, "queued"),
        Err(e) => {
            tracing::warn!(?e, "config send failed");
            (axum::http::StatusCode::BAD_GATEWAY, "send failed")
        }
    }
}
