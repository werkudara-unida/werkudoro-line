# Werkudoro-Line

A from-scratch line-tracer (line-following robot) project, hybrid architecture:

- **Robot (firmware)**: ESP32-S3 Sense running C++ via PlatformIO. Reads an IR
  reflective sensor array, runs a PID controller, drives two DC motors via a
  TB6612FNG H-bridge, and streams telemetry over UDP/Wi-Fi.
- **Base station**: Rust (axum) service running on a Raspberry Pi 4 (or any
  laptop). Provides a live tuning dashboard (vanilla JS + Plotly), logs
  sessions, and pushes config (PID gains) back to the robot in real time.
- **Simulation**: dual-track. [Wokwi](https://wokwi.com/) for fast
  firmware/algo iteration in the browser; [Webots](https://cyberbotics.com/)
  for physics-realistic runs (motor inertia, wheel slip) and future encoder
  support.

> **Status**: Phase 0 (skeleton + sim). See [`docs/roadmap.md`](docs/roadmap.md)
> for the full phase plan from MVP to contest-grade.

## Repository layout

```
werkudoro-line/
├── firmware/         PlatformIO C++ project for the ESP32-S3 robot
├── station/          Rust crate (axum) — base station / tuning dashboard
├── protocol/         Rust crate — wire format shared by station & sim
├── werk-track/       Rust crate — track model, SVG/raster, used by sims
├── sim/
│   ├── wokwi/        Wokwi diagram + track fixture (in-browser sim)
│   └── webots/       Webots world + Rust controller (physics sim)
├── docs/             MkDocs Material site (the place to read when confused)
├── scripts/          Small helper scripts (log converters, track tools)
├── .github/          CI workflows, issue/PR templates
└── Justfile          One-command entry points (sim, flash, station, logs)
```

## Quick start

Requirements (install as needed):
- [Rust toolchain](https://www.rust-lang.org/tools/install) (`rustup`)
- [uv](https://docs.astral.sh/uv/) — manages the Python env (MkDocs,
  PlatformIO, pre-commit) for you. One `uv sync` installs them all.
- [just](https://github.com/casey/just) (`cargo install just`) — task runner

```sh
# one-time: install Python tools and pre-commit hooks
uv sync
uv run pre-commit install

# list all available recipes
just

# build everything (cargo + pio) like CI does
just build

# run the base station locally (no robot needed; it serves a mock stream)
just station

# serve the docs at http://127.0.0.1:8000
just docs
```

See [`docs/getting-started.md`](docs/getting-started.md) for the beginner
walkthrough and [`docs/roadmap.md`](docs/roadmap.md) for the phase-by-phase plan.

## Where to read when you're confused

| You're asking… | Go to |
|---|---|
| "How does it all fit together?" | [`docs/architecture.md`](docs/architecture.md) |
| "What do I buy?" | [`docs/bom.md`](docs/bom.md) |
| "How do I wire it?" | [`docs/wiring.md`](docs/wiring.md) |
| "What bytes go on the wire?" | [`docs/protocol.md`](docs/protocol.md) |
| "How do I tune PID?" | [`docs/pid-tuning.md`](docs/pid-tuning.md) |
| "Why this choice?" | [`docs/adr/`](docs/adr/) |
| "What's next?" | [`docs/roadmap.md`](docs/roadmap.md) |

## License

TBD — currently all rights reserved. Will pick a permissive license (MIT or
Apache-2.0) before first public release.