# Webots guide

[Webots](https://cyberbotics.com) is a professional robotics simulator with
realistic physics. Heavier than Wokwi but truer to the real robot — inertia,
friction, sensor noise, and even collisions.

## How to run

See [getting-started/webots.md](../getting-started/webots.md).

## Project layout

[`sim/webots/`](https://github.com/<owner>/werkudoro-line/tree/main/sim/webots)

```
sim/webots/
├── werkudoro.wbt         The world you open in Webots
├── protos/
│   └── WerkudoroRobot/  Phase 1: our robot proto (body + motors + IR array)
└── controller/
    ├── Cargo.toml
    └── src/main.rs       Rust controller, links `protocol` + `werk-track`
```

## The Rust controller

The controller lives in the workspace member `werkudoro-webots-controller`.
In Phase 0 it's *headless* — no FFI to Webots yet, it just loads the track
and writes files (SVG, CSV). Phase 1 introduces the Webots C API binding.

We deliberately kept it in Rust so we can reuse `protocol` and `werk-track`
without writing the same data structures twice. See
[ADR-0003](../adr/0003-webots-rust-controller.md).

## Running the controller in Webots

Webots looks up a `controller` field on each robot node in the world file,
which points to our compiled binary. To run:

```sh
cargo build -p werkudoro-webots-controller --release
webots sim/webots/werkudoro.wbt
```

The release build is recommended so the controller doesn't fight Webots'
own real-time clock.

## Phase plan

| Phase | Webots contents |
|---|---|
| 0 (now) | Placeholder robot box, headless controller writes CSV+SVG |
| 1 | Real `WerkudoroRobot` proto with motors + 5 IR sensors; controller drives them via Webots API |
| 2 | Floor texture generated from `werk-track::Track::rasterize` |
| 3 | Add sensor noise + wheel slip model so PI tuning transfers to real robot |
| 4 | Encoders; maze track with intersections |

## Performance notes

A tight Webots + Rust loop is plenty fast for a 5-IR, 2-motor robot:

- Webots time-step is 8 ms (see `WorldInfo.basicTimeStep` in the world file).
- Our controller reads sensors, runs PID, and writes motor commands every
  N time-steps — typically N=2 → 16 ms, ~60 Hz; faster than real hardware.

## Limitations

- Real-world sensor noise is still idealised in Webots (perfect IR model).
  Phase 3 will inject a Gaussian noise model. See
  [ADR-0007](../adr/0007-noise-model.md).
- Lighting in Webots can be made to vary by adding lamps/diffusers, but
  the IR sensor model currently ignores it.

## Sharing with Wokwi

Both sims consume the same `werk-track::Track`. Editing the track in Rust
renders both worlds simultaneously. See [Sharing tracks](shared-tracks.md).