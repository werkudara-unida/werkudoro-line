# ADR-0001: Hybrid architecture — ESP32-S3 robot + Pi 4 station

## Status

Accepted

## Context

We need to design a line tracer that:

- Is beginner-friendly (the author is an informatics student new to
  robotics).
- Has a clear path from hobbyist MVP to contest-grade.
- Uses hardware the author already owns: an ESP32-S3 Sense and a
  Raspberry Pi 4.
- Should not become throwaway — we want the software to outlive the
  first chassis.

Three options:

1. **Single-board robot**: ESP32 does everything, including a small OLED
   for tuning. No station.
2. **Pi 4 as the brain**: Pi 4 + camera + motor HAT. ESP32 unused.
3. **Hybrid**: ESP32 is the real-time brain; Pi 4 is the tuning station.

## Decision

Go with option 3 — a hybrid architecture where the ESP32-S3 Sense runs the
real-time control loop on the robot, and the Raspberry Pi 4 (or any laptop)
runs a Rust base station for live PID tuning, logging, and replay.

## Consequences

Good:

- Real-time control stays on a microcontroller (predictable timing, no
  Linux jitter).
- The Pi 4 is freed from real-time duties; we can write the station in
  high-level Rust with axum and not worry about scheduling.
- We can develop the station UI without the robot plugged in (`--mock`
  mode).
- The hybrid split keeps the firmware small and the station rich.

Bad:

- Two codebases instead of one.
- Need a wire protocol between the two halves.
- Need Wi-Fi (or another transport) on the robot.

The bad parts are paid for by the `protocol` crate and Phase 1 comms work.

## Alternatives considered

- **Single-board ESP32**: limits the dashboard to a small OLED; no way to
  plot a 50 Hz error trace in real time. Tuning would be done by hand with
  potentiometers — much slower.
- **Pi 4 as brain**: loses the ESP32-S3 Sense (which has a camera for Phase
  4 vision fusion), and Pi 4's Linux is a poor fit for a 100 Hz control
  loop without RT patches.

## References

- [Architecture overview](../architecture/index.md)