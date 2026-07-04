# Phase 1 — Sim MVP

**Goal**: a robust line-following algorithm working end-to-end in *both*
sims (Wokwi + Webots). The user can tune PID from the station's dashboard
and see the simulated robot react within seconds.

**Exit criterion**: the simulated robot can complete three tracks (straight
+ curve, S-curve, sharp zigzag) without losing the line; a CI regression
job re-runs the sims and asserts zero "lost-line" events.

## Tasks

### Sensors
- [ ] Pin assignment (`firmware/src/board.h`).
- [ ] Real analogRead loop; populate `g_raw[]`.
- [ ] Calibration flow (min/max per sensor) + persist to NVS.
- [ ] Weighted-average error into `[-1000, +1000]`.
- [ ] Lost-line detection: no sensor above threshold for N ticks.

### Control
- [ ] PID math with anti-windup + derivative low-pass.
- [ ] Drive output -> `motor::drive(base, turn)`.
- [ ] Live tuning via `comms::ConfigFrame`.

### Motor
- [ ] LEDC PWM channels on the ESP32-S3.
- [ ] TB6612 pin table (IN1/IN2/PWM per side) + STBY.
- [ ] `drive(base, turn)` with clamp.

### Comms
- [ ] Wi-Fi STA mode; UDP socket bound to 9009.
- [ ] Send `TelemetryFrame` at 20 Hz (50 Hz when tuning).
- [ ] Receive `ConfigFrame` and ack with `Ack`.
- [ ] C++ decoder mirroring the `protocol` Rust crate.

### Station
- [ ] Subscribe to live `TelemetryFrame` over UDP.
- [ ] Update peer addr when first packet arrives.
- [ ] Wire sliders to `ConfigSender::send`.
- [ ] CSV logging already exists; verify rotating.

### Wokwi
- [ ] Replace debug-LED-only diagram with IR sensor array + TB6612 + motors.
- [ ] Custom virtual track floor (SVG exported by `werk-track`).
- [ ] Loop closure: a "lap counter" via start/finish marker on the track.

### Webots
- [ ] Real `WerkudoroRobot` proto (2 motors, 5 IR distance sensors).
- [ ] Wire controller to Webots C API via `webots-sys` (or thin FFI).
- [ ] Floor texture generated from `werk-track::Track::rasterize`.

### CI
- [ ] Regression sim runner: run Wokwi sketch on N virtual tracks, assert
      completion count.
- [ ] Snapshot test: a known track must produce a known trajectory hash.

## New files this phase

- `firmware/src/board.h` (pin map)
- `sim/wokwi/tracks/*.svg` (virtual track fixtures)
- `sim/webots/protos/WerkudoroRobot/` (custom proto + textures)

## Next

[Phase 2 — Hardware bring-up](phase-2.md).