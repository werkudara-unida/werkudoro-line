# Phase 4 — Contest-grade

**Goal**: track contest scenarios — maze with intersections, speed runs,
obstacle detection, and adaptive PID. Optional vision fusion using the
ESP32-S3 Sense camera.

**Exit criterion**: robot completes a contest-style maze with intersection
detection and shortest-path memory; tune survives a speed run within the
target time budget.

## Tasks

### Encoders + odometry
- [ ] Buy / retrofit encoder discs + IR interrupt sensors on the wheel.
- [ ] Velocity PID inner loop wrapped around the line-follow outer loop.
- [ ] Wheel-slip detection (encoder disagreement -> weight sensor array).

### Intersections
- [ ] Sensor pattern recognition: "all sensors active" => perpendicular
      line / T-junction / crossroad.
- [ ] Count intersections via the FSM (debounced).
- [ ] Maze-solving algorithm (left-hand rule first, then BFS over the
      discovered graph).
- [ ] Re-run shortest path after solve ("memory run").

### Sharp turns
- [ ] Pre-programmed maneuvers: spin-in-place 90°/180°.
- [ ] Triggered when error magnitude suggests the line jumped past the
      sensor bar.

### Adaptive PID
- [ ] Gain scheduling: Kp up on straights, Kd up on curves.
- [ ] Curvature estimator (from error derivative history).
- [ ] Optional: model-reference adaptive control (MRAC) — future.

### Vision fusion (optional)
- [ ] Switch on the ESP32-S3 Sense camera.
- [ ] Lane detection pipeline (threshold + morphology + contour).
- [ ]Sensor fusion: combine IR error + camera lane centroid via weighted
      average. Tunable weights from station.

### Hardware
- [ ] Stiffer chassis if higher speeds demand it.
- [ ] Larger wheels or different gear ratio for speed runs.
- [ ] Voltage telemetry + auto-cutoff at low SoC.

### Engineering
- [ ] Reproducible builds (PlatformIO lockfile) — done in Phase 0, just
      check we still respect it.
- [ ] Snapshot tests for trajectories.
- [ ] Documentation: turn the "tuning logbook" into a recipe set.

## Stretch

- [ ] **SLAP-style local map**: store the maze in robot memory, replay.
- [ ] **Reinforcement-learning pilot** — out of scope for goals, but fun
      spinoff once the project is mature.
- [ ] **Open-source release**: pick MIT/Apache, write a README demo GIF,
  publish a v1.0.0 tag.

## Beyond

Once Phase 4 is solid, we'll likely split this repo:

- `werkudoro-firmware` (the embedded C++ project)
- `werkudoro-station`  (the Rust station)
- `werkudoro-track`    (the track crate, useful even outside this project)

But that's a long way off.