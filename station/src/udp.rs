//! inbound UDP listener: read `TelemetryFrame` packets and fan them out to
//! the WebSocket bus + the CSV logger.

use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::Result;
use tokio::net::UdpSocket;

use crate::logs::Logger;
use crate::ws::TelemetryBus;

/// The thing to spawn. Returned to main so it owns the task.
pub async fn listen(port: u16, bus: TelemetryBus, logger: Logger) -> Result<()> {
    let sock = UdpSocket::bind(("0.0.0.0", port)).await?;
    let mut buf = vec![0u8; 256];
    loop {
        let (n, peer) = match sock.recv_from(&mut buf).await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(?e, "udp recv_from error");
                continue;
            }
        };
        match protocol::decode(&buf[..n]) {
            Ok(protocol::Frame::Telemetry(t)) => {
                logger.record(&t);
                bus.publish(&t);
            }
            Ok(other) => tracing::debug!(?other, "unexpected inbound frame from {peer}"),
            Err(e) => tracing::warn!(?e, %peer, "decode failed"),
        }
    }
}

/// Outbound config sender. Encodes a ConfigFrame and ships it to the robot.
/// The peer address is set the first time we receive a telemetry packet —
/// for mock mode we just drop the bytes on the floor.
#[derive(Clone, Default)]
pub struct ConfigSender {
    /// Stored inside an `Arc<Option<SocketAddr>>` so the HTTP handler can
    /// update it without mut self once we've seen the robot's source addr.
    peer: Arc<std::sync::Mutex<Option<SocketAddr>>>,
}

impl ConfigSender {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record the robot's source address so we can reply with config packets.
    /// Called from the inbound listener when the first telemetry arrives.
    #[allow(dead_code)] // wired in Phase 1 once a real robot is online
    pub fn set_peer(&self, peer: SocketAddr) {
        *self.peer.lock().unwrap() = Some(peer);
    }

    pub async fn send(&self, frame: &protocol::ConfigFrame) -> Result<()> {
        let peer = *self.peer.lock().unwrap();
        let Some(peer) = peer else {
            return Ok(());
        }; // mock: no peer yet
        let bytes = protocol::encode(&protocol::Frame::Config(frame.clone()))?;
        let sock = UdpSocket::bind("0.0.0.0:0").await?;
        sock.send_to(&bytes, peer).await?;
        Ok(())
    }
}
