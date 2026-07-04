# PID tuning guide

This page explains what the **PID controller** in `firmware/src/control/`
actually does, and how to tune it from the station dashboard.

## TL;DR

1. Use conservative defaults: `Kp=0.3, Ki=0, Kd=1.0`.
2. Run on a straight track, increase `Kp` until the robot oscillates, then
   back off ~30%.
3. Increase `Kd` to dampen oscillations.
4. Add `Ki` only if you see a persistent offset on long straights.
5. Log every run in `docs/control/tuning-logbook.md`.

## The error signal

`sensors::read_line_position()` returns `error ∈ [-1000, +1000]`:

- `0` = line centered,
- `-1000` = line under the leftmost sensor,
- `+1000` = line under the rightmost sensor.

We use a weighted average so the error changes *continuously* as the line
moves under the sensor array. Discrete ("which sensor sees the line?") works
but jumps cause sluggish control.

## The control law

```text
turn(t) = Kp·err(t) + Ki·∫err·dt + Kd·d err/dt
```

- `Kp` — Proportional. Steer harder when the error is bigger. Without `Kp`
  the robot won't track at all.
- `Ki` — Integral. Eliminates a constant bias (e.g. robot chassis skewed by
  a degree). Often `0` for line tracers because the robot doesn't have a
  constant bias if the sensor bar is mounted straight.
- `Kd` — Derivative. Looks at how fast the error is changing; used to damp
  oscillation. The single most important term for a stable line tracer.

`turn` is then applied as a differential to the wheels:

```text
left_speed  = base_speed + turn
right_speed = base_speed - turn
```

## Anti-windup

Without a clamp, the integral `Ki·∫err` can grow unbounded while the robot
is sitting still (e.g. during the lost-line search). We clamp it to a
symmetric range, `-I_max ≤ ∫err ≤ +I_max`, in the controller. Set `Ki = 0`
if you don't need an integral term.

## Derivative low-pass

ADC noise gets amplified by the derivative. We apply a one-pole IIR with a
5 ms time constant:

```text
d_filt = α·err(t) + (1-α)·d_filt
```

where `α = dt/(dt + τ)`. If you change the telemetry rate, recurse `τ`.

## Tuning procedure

### Step 1 — Proportional only

1. Set `Ki = 0, Kd = 0`.
2. Start with `Kp = 0.1` on a slow `base_speed = 0.3`.
3. Run on a straight + gentle curve track.
4. Increase `Kp` in 0.05 steps until the robot oscillates side-to-side
   continuously.
5. Back off to `0.7 × Kp_oscillation`.

### Step 2 — Add derivative

1. Set `Kd = 1.0`.
2. Run again. Oscillation should be dampened.
3. Increase `Kd` in 0.5 steps until the robot "freezes" at high `Kd`
   (motor PWM jitter but no motion).
4. Pick `Kd ≈ 0.6 × Kd_freeze`.

### Step 3 — Integral (optional)

1. If you see a constant offset on straights (the error doesn't sit at zero),
   add `Ki = 0.0001`.
2. Check that `Ki` doesn't cause wind-up during the lost-line search state.
3. If it does, lower `Ki`; do not increase `I_max`, that's a workaround.

### Step 4 — Base speed

1. Increase `base_speed` in 0.05 steps.
2. Re-tune `Kp` & `Kd` for the new speed. The robot's stability depends on
   its reaction time relative to distance traveled, so faster = needs
   *less* `Kp` (it covers the same correction in less time).

## Symptom → cause → fix

| Symptom                          | Likely cause             | Fix |
|---|---|---|
| Robot oscillates continuously around the line | `Kd` too low or `Kp` too high | Add `Kd`; if persists, lower `Kp`. |
| Robot drifts off and never recovers          | `Kp` too low or sensors not calibrated | Recalibrate; raise `Kp`. |
| Robot "frozen" with jittery motors          | `Kd` too high | Lower `Kd`. |
| Robot overshoots corners                     | `base_speed` too high for the corner radius | Lower `base_speed` or raise `Kd`. |
| Robot reduces offset slowly but never zero  | Needs a bit of `Ki` | Add small `Ki`. |

## Live tuning workflow

1. Open `just station`. Make sure the robot is connected (state goes to
   `LineFollow`).
2. Pause: HALT.
3. Slide `Kp`, `Ki`, `Kd`, `base_speed`, `max_turn` to new values.
4. RUN. Watch the charts respond in ~1s.
5. Save the run: write the gain values into `tuning-logbook.md` with a
   short note about the lap result.

## Pitfalls

- **Don't tune on a track with sharp turns early.** You'll set `Kd` so high
  the robot becomes sluggish on straights. Tune on a straight + 1 curve
  first.
- **Don't trust the simulation alone** after Phase 0. Wokwi has no inertia;
  `Kp` that works in sim will *overshoot* on the real robot.
- **Calibrate every session.** Sunlight, room light, and battery voltage
  all drift the sensor baseline.

## Useful links

- [Brett Beauregard's "Improving the Beginner's PID"](https://brettbeauregard.com/blog/2011/04/improving-the-beginners-pid-introduction/)
  — the canonical article on Arduino-style PID refinement.
- [`werk-track` demo loop](https://github.com/<owner>/werkudoro-line/blob/main/werk-track/src/lib.rs) —
  the track used for sim tuning.