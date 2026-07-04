# ADR-0002: Station written in Rust (axum)

## Status

Accepted

## Context

The base station needs to:

- Listen on UDP for telemetry at 20-50 Hz.
- Serve a live web dashboard with WebSocket updates and PID sliders.
- Log telemetry to CSV for offline replay.
- Run comfortably on a Raspberry Pi 4 (ARM64, 2-8 GB RAM).
- Be approachable to a student who's already writing the firmware in
  C++ — we don't want to introduce too many new languages.

Languages considered:

- Python (FastAPI) — most common for this kind of thing.
- Rust (axum) — strong typing, great async story, reuse across the
  workspace.
- Go (echo/fiber) — also fine, but no strong reason over Python/Rust.

## Decision

Write the station in **Rust**, using axum for HTTP and tokio for the
async runtime. We make it a workspace member of the same Cargo workspace
that holds `protocol` and `werk-track`, so the wire types and the track
model are shared between the station and the Webots controller without
generating code.

## Consequences

Good:

- The `protocol` crate is shared by the station, the Webots controller,
  and `werk-track`. One source of truth, no codegen drift.
- Strong types catch wire mismatches at compile time.
- Single toolchain (`cargo`) for all three Rust crates.

Bad:

- Newcomers have to learn some Rust. Mitigation: keep the station small
  and document each module in `docs/architecture/station.md`.
- Compile times for axum are non-trivial on a Pi 4. We recommend building
  on a dev laptop and shipping the binary.

## Alternatives considered

- **Python (FastAPI)**: would have been faster to write, but adding a
  second ecosystem to the project doubles dependency management and
  complicates the wire types (now we'd have to generate Python from
  Rust, or duplicate).
- **Go**: nice, but we'd lose the unified workspace with `werk-track`
  and the Webots controller.

## References

- [Station modules](../architecture/station.md)
- [`protocol` crate](https://github.com/<owner>/werkudoro-line/tree/main/protocol)