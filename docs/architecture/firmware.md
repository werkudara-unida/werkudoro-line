# Firmware modules

The firmware lives in [`firmware/src/`](https://github.com/<owner>/werkudoro-line/tree/main/firmware/src)
and is organised into five subsystems. Each one has a `.h` interface and a
`.cpp` implementation; `main.cpp` just wires them together.

```
firmware/src/
├── main.cpp        bootstraps the subsystems, runs loop()
├── sensors/        IR reflective array driver + calibration
├── control/        PID + line detection (decides "turn" from "error")
├── motor/          TB6612FNG abstraction (drives left/right wheel PWM)
├── comms/          UDP payload encode/decode + Wi-Fi connection
└── state/          robot FSM (Idle → Calibrating → LineFollow → ...)
```

## Sensors (`sensors/`)

Reads N analog IR sensor values, computes a single **line position error**
in `[-1000, +1000]` using a weighted average. Returns `false` if no sensor
sees a line (lost-line condition, handled by the FSM).

Calibration runs once at boot: drag the robot side-to-side over the line
boundary so we capture min/max of each sensor. Values are normalised to
`[0, 1]` (0 = white, 1 = black line).

See: [`sensors.h`](https://github.com/<owner>/werkudoro-line/blob/main/firmware/src/sensors/sensors.h).

## Control (`control/`)

Standard PID with extras:

- **Anti-windup**: clamp the integral term so a long offset doesn't dump
  the robot off the line on recovery.
- **Derivative low-pass**: a one-pole IIR on the derivative term to kill
  ADC noise amplification.
- **Live tuning**: gains (`Kp`, `Ki`, `Kd`) and `base_speed` / `max_turn`
  can be changed over the wire by the station. See [Config reference](../reference/config.md).

Output is a turn command `[-1, +1]` fed to `motor::drive()`.

See: [`control.h`](https://github.com/<owner>/werkudoro-line/blob/main/firmware/src/control/control.h)
and [PID tuning](../control/pid-tuning.md).

## Motor (`motor/`)

The TB6612FNG has two channels, each built from:

- `IN1`, `IN2` — direction bits (forward / reverse / brake / coast).
- `PWM` — speed duty cycle.
- `STBY` — pulled HIGH to enable both channels.

`drive(base_speed, turn)` distributes the turn across left/right wheels:
`left = base + turn`, `right = base - turn`. Both sides are clamped to
`[0, 1]`; we don't reverse in Phase 0–3 (no benefit on a forward-following
tracer).

See: [`motor.h`](https://github.com/<owner>/werkudoro-line/blob/main/firmware/src/motor/motor.h).

## Comms (`comms/`)

A UDP socket bound to port 9009. Two logical channels:

- **Telemetry** (robot -> station): `TelemetryFrame` at 20–50 Hz.
- **Config** (station -> robot): `ConfigFrame` pushed by the dashboard;
  robot replies with `Ack`.

Wire bytes are CBOR-encoded with a one-byte header (version + frame kind).
See [Wire protocol](../reference/protocol.md).

See: [`comms.h`](https://github.com/<owner>/werkudoro-line/blob/main/firmware/src/comms/comms.h).

## State (`state/`)

A tiny FSM that gates when the controller is allowed to drive the motors.
Read the dedicated page: [Robot FSM](fsm.md).

See: [`state.h`](https://github.com/<owner>/werkudoro-line/blob/main/firmware/src/state/state.h).

## Build environments

The same source tree builds for three targets (see
[`firmware/platformio.ini`](https://github.com/<owner>/werkudoro-line/blob/main/firmware/platformio.ini)):

| Env           | Use                                 |
|---|---|
| `esp32s3`     | Real ESP32-S3 Sense board (`just build-firmware`) |
| `wokwi`       | Wokwi simulation (defines `WOKWI`)  |
| `native`      | Host-PC unit tests with `pio test`   |

Compile-time switches (`WOKWI`, `ROBOT_NATIVE_TESTS`, …) gate any
hardware-only code paths so the simulator and tests don't trip on missing
pins.