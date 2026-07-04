# Calibration

Calibration teaches the firmware the per-sensor minimum and maximum readings
so it can normalise raw ADC values to "line confidence" — 0 meaning
definitely white surface, 1 meaning definitely black line.

## Why calibrate?

Every IR reflective sensor gives a slightly different reading under the
same lighting. Three causes:

1. **Component variance** — TCRT5000 modules aren't matched; some are
   hotter than others.
2. **Mounting tolerance** — sensor-to-floor distance differs by 0.5 mm.
3. **Ambient light** — sunlight through a window changes the floor's
   reflectance.

Without calibration the line-detection threshold becomes a guess. With
calibration, every sensor's reading maps to a stable `[0, 1]` no matter how
uneven the world is.

## When to calibrate

- Once at boot-time before the first run.
- Once more whenever the robot is moved to a different lighting
  environment (e.g. inside → outside).
- During a long session: low-pass dynamic calibration nudges min/max
  while running, to compensate for slow ambient drift.

## Static calibration at boot

The user (or the station UI) commands the robot into `CALIBRATING`:

1. The station says **RUN**; the FSM transitions to `Calibrating`.
2. The user physically drags the robot side-to-side across a section of
   line so every sensor crosses both white surface and black line.
3. The firmware tracks `min[i]` and `max[i]` per channel, updating on
   every analogRead.
4. After ~3 seconds, the user presses a "calibration done" button (or it
   auto-completes in Phase 1).
5. The firmware normalises future readings:

   ```text
   norm[i] = (raw[i] - min[i]) / (max[i] - min[i])
   ```

6. Optionally persist `min/max` to NVS so the robot remembers after a
   reboot (Phase 1+).

## Line-position error (post-calibration)

With N normalised sensor values `norm[0..N-1]` (0 = white, 1 = black), the
weighted-average line position is:

```text
num = Σ  i · (1000 · norm[i] - some_threshold)
den = Σ       (1000 · norm[i] - some_threshold)
error = (num / den) - (N-1)/2    scaled to [-1000, +1000]
```

If `den ≈ 0` (no sensor sees the line), the function returns "lost" and the
FSM takes over.

## Dynamic (continuous) calibration

Dirt on a sensor, a sluggish LED, or a slow change in sunlight can all push
min/max out of spec over a long session. We add a low-pass update:

```text
min[i] = (1-α)·min[i] + α·min(raw[i], current_run_min)
max[i] = (1-α)·max[i] + α·max(raw[i], current_run_max)
```

`α` is small (~0.001 at 50 Hz). This keeps calibration alive without ever
*resetting* it (which would be dangerous mid-lap).

## Things to watch for

- **Saturation**: if `min == max` for any channel, the channel is dead
  or always sees the same colour. Mark the sensor as faulty; the firmware
  should mask it and warn the station.
- **Sunlight**: direct sunlight usually saturates the photo-transistor. We
  see `min > kAdcMax - 100`. Don't try to calibrate in sunlight.
- **Mounting flex**: a sensor bar that can flex under finger pressure will
  have different readings every run. Lock it down: two M2 standoffs minimum.

## CLI / UI affordances

Phase 1 station UI:

- A "CALIBRATE" button commands the FSM into `CALIBRATING`.
- The dashboard shows a bar-chart of `norm[i]` for live feedback.
- After 3 seconds, it auto-transitions back to `IDLE` and the robot is
  ready to RUN.