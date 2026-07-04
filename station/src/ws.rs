//! WebSocket fan-out for live telemetry frames.
//!
//! Every connection subscribes to a broadcast channel; the UDP listener
//! (or mock generator) writes telemetry into it.

use tokio::sync::broadcast;

use protocol::TelemetryFrame;

/// Default buffer size: 256 frames. At 50 Hz telemetry we lag < 5 s before
/// backpressure kicks in, which is plenty.
const CHANNEL_CAPACITY: usize = 256;

#[derive(Clone)]
pub struct TelemetryBus {
    tx: broadcast::Sender<String>,
}

impl Default for TelemetryBus {
    fn default() -> Self {
        let (tx, _rx) = broadcast::channel(CHANNEL_CAPACITY);
        Self { tx }
    }
}

impl TelemetryBus {
    /// Publish a telemetry frame. Built into JSON for the JS frontend.
    pub fn publish(&self, frame: &TelemetryFrame) {
        let json = match serde_json::to_string(frame) {
            Ok(s) => s,
            Err(e) => {
                tracing::warn!(?e, "fail to serialise telemetry for ws");
                return;
            }
        };
        // Errors here are simply "no subscribers": safe to ignore.
        let _ = self.tx.send(json);
    }

    /// Subscribe. Returns a receiver used by a WebSocket handler.
    pub fn subscribe(&self) -> broadcast::Receiver<String> {
        self.tx.subscribe()
    }
}
