# ADR-0007: Sensor noise model in Webots

## Status

Proposed

## Context

Webots' default IR distance sensor model gives a clean, deterministic
reading. Real-world IR reflective sensors have:

- Per-sensor gain variance (calibrated out at boot).
- Gaussian noise from ambient IR and ADC quantisation.
- Sporadic dropouts from uneven floor.
- Drift as the sensor heats up over a long run.

If we tune PID in Webots with no noise and then port to the real robot, the
gains may not transfer. We want a Webots noise model that's close enough to
reality that tuning in sim is *useful* but not so noisy that it dominates
real performance.

## Decision (proposed)

Inject the following noise model in the Webots controller before returning
the sensor value to the PID:

1. **Per-sensor baseline offset** sampled once at start from
   `N(0, σ_offset)` with σ_offset = 50 ADC counts.
2. **Gaussian sample noise** per read: `N(0, σ_read)` with σ_read = 25
   ADC counts (about 6% of full scale).
3. **Drift**: low-pass walk on the per-sensor baseline: every 60 s,
   `baseline += N(0, σ_drift)` with σ_drift = 5.
4. **Dropout**: with probability `p_drop = 0.001` per tick, force the
   sensor reading to the "white" value. (Simulates a brief dust speck.)

These are first guesses; we'll calibrate against measurements from the
real robot in Phase 2.

## Consequences

Good:

- Tuning in Webots will be more representative of real laps.
- We can *disable* the noise model with a feature flag for clean
  algorithm debugging.

Bad:

- Per-sensor noise model adds state to the controller. Keep it isolated
  behind a `NoiseModel` struct so the controller main loop stays
  readable.
- The constants above are guesses until we measure. Treat as
  placeholders until Phase 2.

## Alternatives considered

- **No noise model** (status quo): simpler, but tuning will mislead.
- **Replay real-world noise** from Phase 3 logs: more accurate but
  requires Phase 3 first.

## References

- [Webots guide](../sim/webots.md)
- [Calibration](../control/calibration.md)