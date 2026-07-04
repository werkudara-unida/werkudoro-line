# Webots simulation

Physics-realistic simulation for the Werkudoro line tracer. Use this when
motor inertia, wheel slip, and mass matter (Phase 2+).

## Run

1. Install [Webots](https://cyberbotics.com/) (R2023b or later).
2. Open `sim/webots/werkudoro.wbt` in Webots or run from the CLI:
   ```sh
   just sim-webots
   # or
   webots sim/webots/werkudoro.wbt
   ```
3. The world is wired to launch the Rust controller at the path
   `sim/webots/controller/`. Build it first:
   ```sh
   cargo build -p werkudoro-webots-controller --release
   ```
4. Hit Play. You should see the robot drive around the demo loop.

## Layout

```
sim/webots/
├── werkudoro.wbt          Webots world file (track floor + robot proto)
├── protos/
│   └── WerkudoroRobot/    Custom proto (esp32-s3 + 2 motors + 5 IR sensors)
└── controller/            Rust crate, linked as the world's controller
    ├── Cargo.toml
    └── src/main.rs
```

## Sharing the track with Wokwi

The Rust controller loads a `werk-track::Track`, reuses it for both:
- ground truth (where the line physically is), and
- generating the Webots floor texture automatically when the world loads.

You shouldn't have to keep two track files in sync — edit `Track::demo_loop()`
(or the JSON loaded in Phase 2) and both sims reflect it.

## Why a Rust controller instead of C++?

The line-tracer's brain is being written in Rust indirectly (the station is).
A Rust controller lets us reuse `protocol` and `werk-track` directly, and
keeps the whole stack in one language family. See ADR-0003.