# Config reference

The configuration the station pushes to the robot via `ConfigFrame`, plus
the firmware-side defaults and clamps.

## Defaults

```rust
// firmware/src/control/control.h
inline constexpr PidGains kDefaultGains{ 0.40f, 0.0005f, 4.0f };

struct Config {
  PidGains pid{};
  float    base_speed   = 0.45f;  // 0..1 of max PWM
  float    max_turn     = 0.6f;   // clamp for |turn|
  uint32_t tick_rate_hz = 100;
}
```

## Field reference

| Field | Type | Range | Meaning |
|---|---|---|---|
| `kp`         | f32  | 0 .. 2.0    | Proportional gain. |
| `ki`         | f32  | 0 .. 0.05   | Integral gain. Set to 0 if no constant bias. |
| `kd`         | f32  | 0 .. 20.0   | Derivative gain. |
| `base_speed` | f32  | 0 .. 1.0    | Wheel PWM at zero turn. 1.0 = max PWM (1023 at 10-bit). |
| `max_turn`   | f32  | 0 .. 1.0    | Clamp for the absolute turn output. Smaller = smoother corner, more sag. |
| `run`        | bool | —           | True → FSM goes to `LINE_FOLLOW` / `CALIBRATING`. False → FSM → `IDLE` (motors coast). |
| `seq`        | u32  | 0 .. 2^32-1 | Counter the station increments per config push; robot echoes in `Ack`. |

## Clamps & limits (firmware-side)

These are *not* part of the wire protocol — they live in the firmware and
protect against bad configs that would cause wheel spin or brown-out:

- `base_speed ∈ [0, 1]` — anything outside is clamped.
- `max_turn ∈ [0, 1]`.
- Per-wheel `left = base + turn`, `right = base - turn`; each clamped to
  `[0, 1]`. (No reverse in Phase 0–3.)
- Integral term clamped to `±I_max = ± max_turn / max(ki, ε)`.

## Station → robot flow

```mermaid
sequenceDiagram
  participant U as User (browser)
  participant S as Station
  participant R as Robot

  U->>S: POST /api/config {kp,ki,kd,base_speed,max_turn,run}
  S->>S: build ConfigFrame{seq=++}
  S->>R: UDP packet (header + CBOR)
  R->>R: decode, apply
  R->>S: UDP Ack{seq, ok=true}
  S->>U: 200 OK "queued"
```

The station doesn't wait for the ack synchronously; the UI shows ack status
based on whether the next `Ack` packet's `seq` matches what was sent. If
no ack arrives within 200 ms, the slider edge turns yellow in the UI.

## Persistence (Phase 1+)

The robot should persist the last received `ConfigFrame` to NVS so that a
reboot during a session doesn't lose your tuning. The firmware uses
ESP-IDF's `nvs_flash` (PlatformIO exposes it as the `Preferences` library
in Arduino-ESP32).

## CLI equivalent

There's no CLI yet (planned for Phase 1). When it lands:

```sh
cargo run -p station -- config --kp 0.4 --kd 4.0 --run
```

will build a `ConfigFrame` and send it to whatever peer the station has
seen recently, without the dashboard UI.