# `protocol` crate — wire format shared by station & firmware-side mock.

This Rust crate defines the binary (and JSON debug) payloads that travel over
UDP between the **robot** (ESP32-S3 firmware) and the **base station** (Rust on
the Pi 4). Both sides decode against the same Rust types, so we can't drift.

See [`docs/protocol.md`](../docs/protocol.md) for the human-readable spec and
the rationale for picking CBOR over plain JSON.

## Wire summary (v1)

Two channels over one UDP socket:

| Direction | Kind | Rate | Notes |
|---|---|---|---|
| robot → station | `TelemetryFrame` | 20-50 Hz | sensor error, PID internal, battery, state |
| station → robot | `ConfigFrame`    | on push  | PID gains, base speed, run/halt |
| robot → station | `Ack`            | reply    | confirms applied config |

Encoding: tagged-CBOR (`serde_cbor` disabled features) for efficiency over
Wi-Fi, with a JSON fallback mode for debug builds and offline logging.

## Usage

```rust
use protocol::{TelemetryFrame, ConfigFrame, encode, decode};

let f = TelemetryFrame { tick_ms: 1234, error: -42, /* ... */ };
let bytes = encode(&f).unwrap();           // CBOR bytes
let back: TelemetryFrame = decode(&bytes).unwrap();
```

The crate has no I/O — only encode/decode + types. Networking lives in
`station` and in the firmware's `comms` C++ code (which uses a hand-written
decoder mirroring this spec).