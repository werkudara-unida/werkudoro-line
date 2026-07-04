# Glossary

Every term that may be unfamiliar to a newcomer is explained here. Keep
alphabetised.

## A

**ADR** — Architecture Decision Record. A short Markdown file capturing
*why* a non-trivial choice was made. See [`adr/index.md`](../adr/index.md).

**ADC** — Analog-to-Digital Converter. The ESP32 pin peripheral that turns
an analog voltage (0..3.3 V) into a 12-bit integer (0..4095).

**Anti-windup** — A clamp on the integral term of a PID controller,
preventing it from accumulating unboundedly while the error persists.

**Arc** — A circular-arc primitive in a [`Track`](../control/track-format.md).

## B

**base_speed** — The PWM duty cycle (0..1) applied to both wheels when the
line is centered. `left = base + turn`, `right = base - turn`.

## C

**CBOR** — Concise Binary Object Representation. A binary JSON-like format
used for wire packets. Picked for compactness over Wi-Fi.

**Chassis** — The mechanical frame holding motors, wheels, and electronics.

**Clamp** — A hard limit on a value (e.g. "max_turn ∈ [0, 1]").

**ConfigFrame** — A wire packet from the station to the robot, containing
PID gains and runtime flags. See [`reference/protocol.md`](protocol.md).

**Continuous error** — A line-position signal in `[-1000, +1000]` produced
by a weighted average across all IR sensors, as opposed to a discrete
"which sensor sees the line?" signal.

## D

**Derivative low-pass** — A one-pole IIR filter applied to the PID
derivative term to suppress ADC noise.

**DevKitC** — A common ESP32-S3 development board form factor. Pin labels
start with `D0`, `D1`, … and map to underlying GPIOs.

## E

**ESP32-S3** — A dual-core Xtensa LX7 microcontroller from Espressif with
Wi-Fi, Bluetooth, and many I/O pins. The robot's brain.

## F

**FSM** — Finite-State Machine. The robot's top-level behaviour model. See
[`architecture/fsm.md`](../architecture/fsm.md).

## I

**IR sensor** — Infrared reflective sensor. Shines IR onto the floor and
measures how much bounces back; white reflects, black absorbs.

**I_max** — The clamp on the PID integral term. Without it, `Ki · ∫err`
can grow unbounded.

## J

**Justfile** — A `just` task file at the repo root. Run `just` to list
recipes. See <https://github.com/casey/just>.

## K

**Kp / Ki / Kd** — Proportional / Integral / Derivative gains of the PID
controller.

## L

**LED** — Light-Emitting Diode. Used here for debugging; the heartbeat LED
tells you the firmware is alive.

**Line tracer** — A robot that follows a painted/taped line on the floor.
Synonym: line-following robot.

**LiPo** — Lithium-Polymer battery. High energy density; needs respect.
See [`hardware/safety.md`](../hardware/safety.md).

**LostLine** — A robot FSM state where no IR sensor sees the line. The
robot switches to a search pattern.

## M

**MkDocs Material** — A popular documentation site generator. We use it
for these pages.

## N

**NVS** — Non-Volatile Storage on the ESP32. Used to persist calibration
and config across reboots.

## P

**PID** — Proportional-Integral-Derivative controller. The algorithm that
maps a sensor error to a steering command. See
[`control/pid-tuning.md`](../control/pid-tuning.md).

**PlatformIO** — A cross-platform build system for embedded firmware.
Replaces Arduino IDE for serious projects.

**Primitive** — One stroke (`line` or `arc`) in a [`Track`](../control/track-format.md).

## R

**Rasterize** — Convert a vector track (lines + arcs) into a pixel grid
(Vec<bool>). Used to generate floor textures for sims.

## S

**STBY** — The "standby" pin on the TB6612FNG motor driver. Pulled HIGH to
enable the chip; pulled LOW (or floating) to disable.

**State** — Either a robot FSM state (see above) or the per-tick state
field in `TelemetryFrame`.

**Station** — The Rust app on a Pi 4 / laptop used to tune the robot live.

## T

**TB6612FNG** — A dual-channel brushed DC motor driver IC.

**TCRT5000** — A common, cheap IR reflective sensor module.

**TelemetryFrame** — A wire packet from the robot to the station, sent at
20-50 Hz. See [`reference/protocol.md`](protocol.md).

**Track** — The physical line (or its digital definition) the robot
follows. Defined as a `werk-track::Track` struct, serialised as JSON.

## U

**UDP** — User Datagram Protocol. Used for robot ↔ station packets. No
delivery guarantee; we treat late or dropped packets as "skip a frame".

## W

**Webots** — A professional robotics simulator with realistic physics.
See <https://cyberbotics.com>.

**Wokwi** — A browser/VS Code simulator for ESP32/Arduino. See
<https://wokwi.com>.

## X

**XT60** — A common high-current battery connector for LiPos.