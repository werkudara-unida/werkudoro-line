# ADR-0003: Webots controller written in Rust

## Status

Accepted

## Context

The Webots simulator runs a controller binary as a child process. Webots
ships with a C/C++ API (the canonical, well-documented path) and has
community Rust bindings (the `webots` / `webots-sys` crates, slightly
out-of-date against recent Webots revisions).

For Phase 0 the controller does nothing that needs the Webots API at all —
it loads the shared track, writes an SVG preview, and dumps a synthetic
CSV. The integration work (real motor drives, real sensor reads) lands in
Phase 1+.

## Decision

Write the controller in **Rust** as a workspace member
(`werkudoro-webots-controller`), without depending on `webots-sys` in
Phase 0. In Phase 1+ we'll either adopt `webots-sys` or write a thin FFI
shim to the Webots C headers, depending on the state of upstream bindings
at that time.

## Consequences

Good:

- Shares `protocol` and `werk-track` with the station via the workspace.
- One build system (`cargo`) for the whole Rust half.
- The Phase 0 headless mode lets us check the Webots world + controller
  pipeline *without* fighting upstream binding churn.

Bad:

- Tighter integration with Webots later will require either:
  a) Updating a community crate (contributes maintenance upstream), or
  b) Maintaining a small FFI shim in-tree.
- Some friction when copying data between Rust and Webots' C structs
  (RC wheels, wall solids, etc). Acceptable for a Phase 1+ concern.

## Alternatives considered

- **C++ controller using Webots' canonical API**: would avoid binding
  churn, but loses the shared `werk-track` model and requires
  maintaining two source-of-truth track representations.
- **Python controller**: easier than C++ but adds a third language.

## References

- [Webots guide](../sim/webots.md)
- [Werkudoro Webots controller](https://github.com/<owner>/werkudoro-line/tree/main/sim/webots/controller)