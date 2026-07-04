# Architecture Decision Records (ADRs)

ADRs record *why* a non-trivial decision was made. We can revisit a decision
later, but we don't second-guess it without understanding the original
reasoning.

## Index

| # | Title | Status |
|---|---|---|
| [0001](0001-hybrid-esp32-pi4.md) | Hybrid architecture: ESP32-S3 robot + Pi 4 station | Accepted |
| [0002](0002-rust-station.md) | Station written in Rust (axum) | Accepted |
| [0003](0003-webots-rust-controller.md) | Webots controller written in Rust | Accepted |
| [0004](0004-fsm-design.md) | Top-level robot FSM | Accepted |
| [0005](0005-motor-driver-tb6612.md) | Motor driver: TB6612FNG over L298N | Accepted |
| [0006](0006-ir-over-camera-mvp.md) | IR reflective array over camera for MVP | Accepted |
| [0007](0007-noise-model.md) | Sensor noise model in Webots | Proposed |

## How to write a new ADR

1. Copy [`_template.md`](_template.md) to `00NN-short-title.md`.
2. Fill in the sections.
3. Set `Status: Proposed`.
4. Add a row to the index above.
5. Open a PR; discuss; flip to `Accepted` once approved.

If an ADR is replaced, don't delete it — mark it `Superseded by 00NN`
and create the new one that points back.