//! Wire format shared between the ESP32-S3 robot and the Rust base station.
//!
//! See [`../docs/protocol.md`](../../docs/protocol.md) for the human-readable
//! spec. Keep this file in sync with `firmware/src/comms/` — when you change
//! a field here, mirror it on the firmware side and bump `PROTOCOL_VERSION`.
//!
//! Design goal: this crate is pure data (no I/O). The station decides whether
//! to send/receive over UDP, files, or a queue.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// Bump on any breaking wire change. The station and firmware must agree.
pub const PROTOCOL_VERSION: u8 = 1;

/// Header byte prepended to every frame so we can evolve the format later.
/// The high nibble is the protocol version, the low nibble is `FrameKind`.
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum FrameKind {
    Telemetry = 0x1,
    Config = 0x2,
    Ack = 0x3,
}

impl FrameKind {
    pub fn from_byte(b: u8) -> Option<Self> {
        match b & 0x0F {
            0x1 => Some(Self::Telemetry),
            0x2 => Some(Self::Config),
            0x3 => Some(Self::Ack),
            _ => None,
        }
    }

    pub fn header(self) -> u8 {
        (PROTOCOL_VERSION << 4) | (self as u8 & 0x0F)
    }
}

/// Robot -> station, sent at the configured telemetry rate.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TelemetryFrame {
    pub tick_ms: u32,
    pub error: i16,      // [-1000, +1000], INT16_MIN means "lost line"
    pub turn_cmd: f32,   // [-1, +1]
    pub base_speed: f32, // [0, 1]
    pub battery_mv: u16, // millivolts
    pub state: u8,       // mirrors firmware state::State
    pub pid_p: f32,
    pub pid_i: f32,
    pub pid_d: f32,
}

/// Station -> robot, pushed live when the user adjusts sliders.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConfigFrame {
    pub seq: u32,
    pub kp: f32,
    pub ki: f32,
    pub kd: f32,
    pub base_speed: f32,
    pub max_turn: f32,
    pub run: bool, // false = halt to Idle
}

/// Robot -> station, replies to a `ConfigFrame`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ack {
    pub seq: u32,
    pub ok: bool,
}

/// Any decoded frame.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "payload")]
pub enum Frame {
    Telemetry(TelemetryFrame),
    Config(ConfigFrame),
    Ack(Ack),
}

// --- encoding helpers -------------------------------------------------------

/// Encode a frame as `[header byte][serde_cbor payload]`.
pub fn encode(frame: &Frame) -> Result<Vec<u8>, EncodeError> {
    let (kind, payload) = match frame {
        Frame::Telemetry(t) => (FrameKind::Telemetry, serde_cbor::to_vec(t)?),
        Frame::Config(c) => (FrameKind::Config, serde_cbor::to_vec(c)?),
        Frame::Ack(a) => (FrameKind::Ack, serde_cbor::to_vec(a)?),
    };
    let mut out = Vec::with_capacity(payload.len() + 1);
    out.push(kind.header());
    out.extend_from_slice(&payload);
    Ok(out)
}

/// Decode a frame produced by [`encode`].
pub fn decode(bytes: &[u8]) -> Result<Frame, DecodeError> {
    if bytes.is_empty() {
        return Err(DecodeError::Empty);
    }
    let header = bytes[0];
    if (header >> 4) != PROTOCOL_VERSION {
        return Err(DecodeError::Version { got: header >> 4 });
    }
    let kind = FrameKind::from_byte(header).ok_or(DecodeError::UnknownKind { got: header })?;
    let payload = &bytes[1..];
    Ok(match kind {
        FrameKind::Telemetry => Frame::Telemetry(serde_cbor::from_slice(payload)?),
        FrameKind::Config => Frame::Config(serde_cbor::from_slice(payload)?),
        FrameKind::Ack => Frame::Ack(serde_cbor::from_slice(payload)?),
    })
}

// --- JSON convenience (debug / logging) ------------------------------------

pub fn encode_json(frame: &Frame) -> Result<String, EncodeError> {
    Ok(serde_json::to_string(frame)?)
}

pub fn decode_json(s: &str) -> Result<Frame, DecodeError> {
    Ok(serde_json::from_str(s)?)
}

// --- errors ----------------------------------------------------------------

#[derive(Debug, thiserror::Error)]
pub enum EncodeError {
    #[error("cbor encode: {0}")]
    Cbor(#[from] serde_cbor::Error),
    #[error("json encode: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    #[error("empty buffer")]
    Empty,
    #[error("protocol version mismatch: got {got}")]
    Version { got: u8 },
    #[error("unknown frame kind: header=0x{got:02x}")]
    UnknownKind { got: u8 },
    #[error("cbor decode: {0}")]
    Cbor(#[from] serde_cbor::Error),
    #[error("json decode: {0}")]
    Json(#[from] serde_json::Error),
}

// --- tests -----------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_telemetry() -> TelemetryFrame {
        TelemetryFrame {
            tick_ms: 1234,
            error: -42,
            turn_cmd: 0.12,
            base_speed: 0.45,
            battery_mv: 7800,
            state: 2,
            pid_p: 0.4,
            pid_i: 0.0005,
            pid_d: 4.0,
        }
    }

    #[test]
    fn roundtrip_telemetry() {
        let frame = Frame::Telemetry(sample_telemetry());
        let bytes = encode(&frame).unwrap();
        assert_eq!(bytes[0] >> 4, PROTOCOL_VERSION);
        let back = decode(&bytes).unwrap();
        assert_eq!(frame, back);
    }

    #[test]
    fn roundtrip_config() {
        let cfg = Frame::Config(ConfigFrame {
            seq: 7,
            kp: 0.5,
            ki: 0.0,
            kd: 5.0,
            base_speed: 0.5,
            max_turn: 0.7,
            run: true,
        });
        let bytes = encode(&cfg).unwrap();
        assert_eq!(decode(&bytes).unwrap(), cfg);
    }

    #[test]
    fn rejects_unknown_version() {
        let mut bad = encode(&Frame::Ack(Ack { seq: 1, ok: true })).unwrap();
        bad[0] = 0xF1; // version 15
        assert!(matches!(decode(&bad), Err(DecodeError::Version { .. })));
    }

    #[test]
    fn json_roundtrip() {
        let frame = Frame::Telemetry(sample_telemetry());
        let s = encode_json(&frame).unwrap();
        let back = decode_json(&s).unwrap();
        assert_eq!(frame, back);
    }
}
