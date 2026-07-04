# Conventions

How we keep the repo consistent. Read this once; if everyone follows it, the
rest of the project stays readable.

## Commit messages

[Conventional Commits](https://www.conventionalcommits.org/) format:

```
<type>(<scope>): <subject>

<body optional>
```

Examples:

```
feat(control): add derivative low-pass filter
fix(comms): correct UDP checksum endianness
docs(pid-tuning): add Kp sweep worksheet
chore(ci): bump platformio to 6.5
```

Common types: `feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `perf`,
`ci`. Scopes match the module names (`firmware`, `control`, `comms`,
`station`, `sim`, `docs`, `protocol`, `track`).

## Branch naming

- `feat/<short>` — new feature
- `fix/<short>` — bug fix
- `docs/<short>` — docs only
- `chore/<short>` — tooling, deps, CI

## File headers

Every Rust/C++ source file starts with a one-line description of the module,
then `//`-style prose explaining the *why* if it's not obvious. Keep headers
short — the docs site is the place for the long story.

## Code comments

- English only.
- Comments explain *why*, not *what*. The code is the *what*.
- No commented-out code in committed files. Delete it; git remembers.

## Naming

| Language | Style | Example |
|---|---|---|
| Rust types, traits, modules | UpperCamelCase | `TelemetryFrame` |
| Rust functions, variables | snake_case | `publish_telemetry` |
| Rust constants | SCREAMING_SNAKE | `PROTOCOL_VERSION` |
| C++ types, functions | UpperCamelCase | `read_line_position` |
| C++ member variables | snake_case with `g_` for file-static or `m_` for member | `g_raw[]`, `m_pid` |
| C++ macros | SCREAMING_SNAKE | `SENSOR_COUNT` |
| Files | snake_case | `pid_tuning.md`, `control.cpp` |

## Testing

- Every Rust crate has unit tests in `src/lib.rs` (or `src/<module>.rs`).
- Integration tests go in `tests/` if they exercise multiple modules.
- Firmware: native unit tests in `firmware/test/` run with `pio test -e native`.
- Sim regression: future Phase 1 CI job runs the Wokwi sketch against a
  set of tracks and asserts no lost-line events.

## Pull requests

- One PR per feature or fix.
- Title mirrors the commit message (Conventional Commits).
- Description includes:
    - What changed,
    - Why,
    - How to test it (commands or manual steps),
    - Anything a reviewer should know.
- Link the related issue (`Closes #N`).

## Formatting

Run `just fmt` before pushing:

- `cargo fmt --all`
- `pio run -d firmware -t clangformat` (when available)
- markdownlint for prose

## Don't

- Don't commit `target/`, `firmware/.pio/`, or `.DS_Store`.
- Don't commit credentials. `firmware/src/secrets.h` is gitignored.
- Don't push directly to `main`. Use a PR.
- Don't amend commits already on `main`; create a new fix commit.
- Don't add a dependency without an ADR explaining why.