# ADR-0004: Top-level robot FSM

## Status

Accepted

## Context

A naive line follower is just `read_sensor(); pid(); drive();` in a loop.
That works for the happy path but leaves no place to:

- HALT the robot cleanly from the station,
- distinguish "lost line" from "running",
- require a calibration step before the first run,
- count a completed lap,
- (Phase 4) drive a maze-solving mode.

## Decision

Introduce a tiny FSM in `firmware/src/state/` with five states:

```
Idle → Calibrating → LineFollow → LostLine → Finish → Idle
```

Each transition is guarded by sensor observations and station commands.
The FSM doesn't itself drive the motors — it gates whether `control::tick()`
is allowed to.

## Consequences

Good:

- The dashboard sees `state: u8` in every telemetry frame and can colour
  the chart by phase.
- HALT is *guaranteed*: in `Idle`, the PID isn't even allowed to call
  `motor::drive()` — no race between user-intent and the algorithm.
- Future Phase 4 modes (`MazeSolve`, `SpinInPlace`, `MemoryRun`) slot in
  as new states without touching the PID.

Bad:

- One more layer of indirection. A reader has to learn the state names.
- Sometimes a behavior could be implemented simpler with a flag — but
  the long-term cost of "just add another flag" is worse.

## Alternatives considered

- **No FSM, just flags**: a `bool running`, a `bool lost_line`, a `bool
  calibrating`. Spaghetti after the third flag.
- **Hierarchical state machine (HSM)**: overkill for a 5-state control
  problem; the indirection-reward trade-off doesn't pay off until
  we're well into Phase 4 maze work.

## References

- [Robot FSM](../architecture/fsm.md)
- [`firmware/src/state/state.h`](https://github.com/<owner>/werkudoro-line/blob/main/firmware/src/state/state.h)