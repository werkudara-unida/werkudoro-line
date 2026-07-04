# Phase 0 — Foundations

**Goal**: a working repo and dev environment, plus a Wokwi smoke test. No
hardware required. We're chasing the "everything builds" milestone.

**Exit criterion**: a new contributor can run `just build`, `just test`,
and `just station -- --mock`, see the dashboard light up, and watch the
Wokwi sketch blink — all on a fresh checkout.

## Deliverables

- [x] Repo skeleton with clear paths
  ([architecture overview](../architecture/index.md)).
- [x] Cargo workspace: `protocol`, `werk-track`, `station`,
  `werkudoro-webots-controller`.
- [x] PlatformIO project for ESP32-S3 with native unit tests.
- [x] Wokwi diagram with 5 debug LEDs.
- [x] Webots world placeholder + Rust controller (headless).
- [x] CI: build firmware, `cargo test --workspace`, build docs.
- [x] Docs site (MkDocs Material), beginner-friendly.
- [x] Justfile entry points (`just build`, `just test`, `just docs`).

## What's *not* in Phase 0

- No real PID controller yet (control module is a stub).
- No real sensor reads (sensors are stubs returning 0).
- No real motor output (motor module is a stub).
- No protocol over the *wire* yet; the protocol crate only defines types
  and tests encoding in-memory.

## Check

```sh
just build      # firmware + rust
just test       # cargo tests pass
just station    # opens at http://127.0.0.1:8000 with mock waveform
```

## Next

[Phase 1 — Sim MVP](phase-1.md).