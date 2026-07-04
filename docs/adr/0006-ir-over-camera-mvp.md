# ADR-0006: IR reflective array over camera for MVP

## Status

Accepted

## Context

The ESP32-S3 Sense has a built-in camera. We could detect the line via
computer vision and skip the IR sensor array entirely. The author is an
informatics student and computer vision is interesting.

Trade-offs:

- **IR reflective array**: 5 cheap analog sensors, dumb weighted
  average, completely stable, trivial to debug.
- **Camera + CV**: 1 sensor with rich information, but expensive to
  process at 50 Hz on an ESP32-S3, hard to debug, and lighting-sensitive.

## Decision

Use a 5-cell IR reflective array for the MVP and Phases 0-3. Reserve the
ESP32-S3 Sense camera for Phase 4 vision fusion (where it fuses with the
IR array, not replaces it).

## Consequences

Good:

- Sensor signal is a 5-element vector — easy to log, easy to plot.
- Robust against ambient light changes (compared to a camera).
- Recovery from "lost line" can be deterministic via the known array
  pattern.
- The author can finish a line follower *fast* (algorithm is one
  weighted average + a PID).

Bad:

- Less information than a camera. Sharp turns where the line briefly
  leaves the array are handled by the FSM search pattern rather than
  by camera lookahead.
- The ESP32-S3 camera sits unused for a while.

## Alternatives considered

- **Camera-only MVP**: would have been a fascinating project but
  5–10× the time to a working robot. We'd also face lighting
  sensitivity that's hard to tune as a beginner.
- **IR + camera from day 1**: would double the integration cost without
  giving much early benefit — the IR signal is already enough for a
  basic track.

## References

- [BOM](../hardware/bom.md)
- [Phase 4 vision fusion](../roadmap/phase-4.md)