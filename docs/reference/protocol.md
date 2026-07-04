# Wire protocol

This is the *byte-level* spec of what travels over UDP between the robot and
the station. The Rust `protocol` crate is the source-of-truth; this page is
the readable rendering.

!!! info "Version 1"

    Current `PROTOCOL_VERSION = 1`. When the format breaks, bump the version;
    the station and the firmware must both upgrade.

## Frame header

Every UDP packet starts with a 1-byte header:

```text
bits: 7 6 5 4 | 3 2 1 0
       version  | frame kind
```

- `version` (high nibble): currently `0x1`.
- `frame kind` (low nibble):
    - `0x1 = Telemetry` (robot → station)
    - `0x2 = Config`    (station → robot)
    - `0x3 = Ack`        (robot → station)

So a typical header byte is `0x11` (telemetry), `0x12` (config), or `0x13`
(ack).

## Payload encoding

The rest of the packet is the [CBOR](https://cbor.io/) encoding of the
matching struct. CBOR was chosen for compactness (60-byte frames vs. 250
for JSON) and well-supported Rust encode/decode via `serde_cbor`.

## Struct shapes

```rust
struct TelemetryFrame {
  tick_ms:    u32,
  error:      i16,    // [-1000, +1000], INT16_MIN = lost line
  turn_cmd:   f32,
  base_speed: f32,
  battery_mv: u16,
  state:      u8,
  pid_p:      f32,
  pid_i:      f32,
  pid_d:      f32,
}

struct ConfigFrame {
  seq:        u32,
  kp:         f32,
  ki:         f32,
  kd:         f32,
  base_speed: f32,
  max_turn:   f32,
  run:        bool,
}

struct Ack {
  seq: u32,
  ok:  bool,
}
```

## Telemetry stream

- Default rate: 20 Hz.
- During dashboard-initiated tuning: 50 Hz.
- Each row's `state` field mirrors the FSM (see [`fsm.md`](../architecture/fsm.md)).

## Config push

The user moves a slider in the dashboard; the station POSTs to `/api/config`,
which builds a `ConfigFrame` with `seq = <incremented counter>` and ships it
over UDP to the robot's last-seen source address. The robot:

1. Decodes the frame.
2. Applies the PID gains / speeds to the controller.
3. Pushes an `Ack` back with `seq == ConfigFrame.seq`, `ok = true`.

The station shows the ack in the UI; if no ack arrives within 200 ms, the UI
shows "no ack".

## Error handling

The station normalises decode errors into a single line in the logs:

```
[WARN station::udp] decode err=Version { got: 15 } from=192.168.1.42:9009
```

Decoding packets the firmware didn't send (random internet noise on port
9009) is also logged at debug; if you see many such, consider switching to
a unicast SSH tunnel instead of broadcasting.

## Future evolution

If a v2 ever happens (e.g. extra telemetry fields, binary-encoded enums
instead of integers), both sides bump the high-nibble header. Old v1
packets are ignored by v2 stations; v1 firmware replies with `Ack { ok:
false }` when it sees an unknown frame kind so the station can adapt.