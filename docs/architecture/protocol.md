# Protocol stack

How bytes get from the robot's `loop()` to the dashboard's Plotly chart.

## Layers

```text
+--------------------------------------------+
| Plotly chart (browser, JS)                  |  application
+--------------------------------------------+
| WebSocket text frames (JSON-encoded frame)  |  transport (browser)
+--------------------------------------------+
| Broadcast bus <--- axum::ws::Message        |  in-station
+--------------------------------------------+
| TelemetryFrame (Rust struct + serde)        |  protocol (Rust)
+--------------------------------------------+
| serde_cbor bytes + 1-byte header            |  wire (Rust + firmware)
+--------------------------------------------+
| UDP socket (port 9009)                       |  transport (network)
+--------------------------------------------+
| Wi-Fi STA (ESP32) <---> AP (Pi4 hotspot)    |  physical
+--------------------------------------------+
```

The two ends are kept in sync by:

- The Rust [`protocol`](https://github.com/<owner>/werkudoro-line/tree/main/protocol) crate, used by `station`, `sim/webots/controller`, `werk-track`.
- The C++ code in `firmware/src/comms/`, which decodes by hand using a tiny
  CBOR reader. We keep an integration test (`firmware/test/test_proto.cpp`)
  that round-trips a sample frame against bytes produced by the Rust crate,
  so the firmware side can silently drift.

## Why CBOR?

JSON over UDP works but is wasteful — every frame goes from ~60 bytes (CBOR)
to ~250 bytes (JSON), which matters when you push 50 Hz over Wi-Fi. CBOR
gives us compact binary with a stable schema. A JSON debug mode is supported
via `protocol::encode_json` for command-line tools and offline log analysis.

## Why a custom 1-byte header?

Cheap versioning. The high nibble is `PROTOCOL_VERSION` (currently `1`);
the low nibble is `FrameKind`. When we add a new kind or break a field, we
bump `PROTOCOL_VERSION` and reject mismatches explicitly:

```rust
match protocol::decode(&bytes) {
    Ok(Frame::Telemetry(t)) => { /* ... */ },
    Err(DecodeError::Version { got }) => warn!("robot is v{got}, station is v1"),
    _ => {} ,
}
```

## Where to look

| For | Read |
|---|---|
| Rust types & round-trip tests | [`protocol/src/lib.rs`](https://github.com/<owner>/werkudoro-line/tree/main/protocol/src/lib.rs) |
| Byte layout & fields | [Reference: Wire protocol](../reference/protocol.md) |
| C++ decoder | `firmware/src/comms/comms.cpp` |
| UI integration | `station/static/index.html` (the WebSocket script) |