# Robot finite-state machine

The robot's behaviour is driven by a tiny FSM in
[`firmware/src/state/state.cpp`](https://github.com/<owner>/werkudoro-line/blob/main/firmware/src/state/state.cpp).

```mermaid
stateDiagram-v2
  [*] --> Idle
  Idle --> Calibrating : start cmd
  Calibrating --> LineFollow : calibration ok
  LineFollow --> LostLine : no sensor sees line
  LostLine --> LineFollow : line found within timeout
  LostLine --> Idle      : timeout (give up)
  LineFollow --> Finish  : lap counter >= 1
  Finish --> Idle
  * --> Idle : halt cmd
```

## State list

| State ID | Name         | Why we're here |
|---|---|---|
| 0 | `Idle`         | Power-on / halt. Motors coast. |
| 1 | `Calibrating`  | Learning min/max for each IR sensor. Station slider sends "start". |
| 2 | `LineFollow`   | Normal running. PID active, motors driven. |
| 3 | `LostLine`     | No sensor sees a line for N ticks. Run a search pattern (small weave + slow forward). |
| 4 | `Finish`        | Completed a lap (Phase 1+). Stop, report to station, transition to Idle. |

Each telemetry frame includes `state: u8` so the station can colour the
chart by phase and pause logging during calibration.

## Transitions are conservative

We only "fail" out of `LostLine` after a timeout. This is to avoid
oscillating `LostLine <-> LineFollow` when the line is sporadic — the search
pattern will frequently brush past the line briefly and we don't want to
restart PID before we've actually recovered.

## Why a state machine at all

You can write a line follower without one: just `read_sensor(); pid();
drive();` forever. We use an FSM so that:

- The dashboard knows what the robot is doing (state field in telemetry).
- Halt is *guaranteed* — once the FSM is in `Idle`, the PID isn't even
  allowed to drive the motors.
- The future maze-solver can add states (`MazeSolve`, `MemoryRun`,
  `SpinInPlace`) without touching the PID itself.

See [ADR-0004](../adr/0004-fsm-design.md) for the trade-offs we considered.