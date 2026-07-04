# Contributing

Thanks for helping out. This file is short on purpose — the real context lives
in [`docs/`](docs/).

## TL;DR

1. Open an issue first for anything bigger than a typo.
2. Work on a branch named `feat/…`, `fix/…`, `docs/…`, or `chore/…`.
3. Use [Conventional Commits](https://www.conventionalcommits.org/):
   ```
   feat(control): add derivative low-pass filter
   fix(comms): correct UDP checksum endianness
   docs(pid-tuning): add Kp sweep worksheet
   ```
4. Make sure `just build` and `just test` pass before pushing.
5. Keep the changelog in `CHANGELOG.md` up to date under `[Unreleased]`.

## Repo layout & where things go

See [`README.md`](README.md) for the layout. If you add a new subsystem, follow
the existing pattern and add a one-paragraph note to
[`docs/architecture.md`](docs/architecture.md).

## First-time setup

```sh
uv sync                       # Python tools (mkdocs, pio, pre-commit)
uv run pre-commit install     # wire git hooks
just build                    # verify everything compiles
```

## Code style

- **Rust**: formatted with `rustfmt`, linted with `clippy`. Run `cargo fmt`
  and `cargo clippy -- -D warnings`.
- **Python**: formatted with `ruff format`, linted with `ruff`. Both
  run via `uv run ruff …`. Config in [`pyproject.toml`](pyproject.toml).
- **C++**: formatted with `clang-format` (config in `firmware/`). Run
  `pio run -t compiledb` style checks via CI.
- **Markdown**: linted with `markdownlint` (config at repo root).
- **Comments**: English only, explain *why* (the *what* is the code).

## Architecture Decision Records (ADRs)

Any non-trivial decision (component choice, protocol change, library swap)
should get a new ADR in `docs/adr/`. Copy
[`docs/adr/0001-hybrid-esp32-pi4.md`](docs/adr/0001-hybrid-esp32-pi4.md) as a
template. A short "Status: Proposed/Accepted/Superseded" header is enough.

## Updating docs

The docs site is built with [MkDocs Material](https://squidfunk.github.io/mkdocs-material/),
installed via `uv` (see [`pyproject.toml`](pyproject.toml)). Preview locally with:

```sh
just docs
```

Or manually:

```sh
uv run mkdocs serve -f docs/mkdocs.yml
```

## Releases

We use Semver `MAJOR.MINOR.PATCH`. Until `1.0.0`, anything can break; minor
bumps signal "user-facing change worth knowing about". Releases are tagged
`vx.y.z` and produce a `CHANGELOG.md` section automatically (planned:
[`git-cliff`](https://git-cliff.eu/)).