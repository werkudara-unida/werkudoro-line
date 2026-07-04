# Justfile — one entry point for every common task.
# Install: `cargo install just` or your distro's package manager.
# Docs:   https://github.com/casey/just#just
#
# Python tools (mkdocs, platformio, pre-commit, markdownlint) are managed
# by `uv`. Run `uv sync` once after cloning — every `just` recipe that
# needs Python invokes `uv run <tool>` so you don't have to remember to
# activate a venv. See pyproject.toml.

# List available recipes (default `just`).
default:
    @just --list

# --- Setup ---

# One-time: sync the uv-managed Python env + install pre-commit hooks.
setup:
    uv sync
    uv run pre-commit install

# --- Build everything (CI parity) ---

# Build all Rust crates.
build-rust:
    cargo build --workspace --all-features

# Build firmware (uses uv-managed PlatformIO).
build-firmware:
    uv run pio --offline -f -c scons run -d firmware

# Build everything, like CI does.
build: build-rust build-firmware

# --- Test / lint ---

test:
    cargo test --workspace --all-features

# Lint everything: Rust (clippy+fmt) + Python (ruff) + Markdown (pre-commit).
lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-features -- -D warnings
    uv run ruff check . 2>/dev/null || true
    uv run pre-commit run --all-files 2>/dev/null || true

fmt:
    cargo fmt --all
    uv run ruff format . 2>/dev/null || true

# --- Run things ---

# Start the base station on http://127.0.0.1:8000 (uses a mock telemetry
# stream when there's no real robot connected).
station:
    cargo run -p station -- --mock

# Start Wokwi simulation of the firmware. Requires the Wokwi CLI or the
# VS Code extension; we just point you at the diagram.
sim-wokwi:
    @echo "Open sim/wokwi/diagram.json in https://wokwi.com/projects/new or"
    @echo "use the Wokwi VS Code extension with PlatformIO. See docs/sim/wokwi.md."

# Launch Webots with our world (assumes `webots` is on your PATH).
sim-webots:
    webots sim/webots/werkudoro.wbt

# Serve the docs site at http://127.0.0.1:8000.
docs:
    uv run mkdocs serve -f docs/mkdocs.yml -a 127.0.0.1:8000

# Build the docs site into site/.
docs-build:
    uv run mkdocs build -f docs/mkdocs.yml

# --- Watch helpers ---

# Re-build Rust on file changes (needs `cargo install cargo-watch`).
watch:
    cargo watch -x 'test --workspace'

# --- Clean ---

clean:
    cargo clean
    rm -rf firmware/.pio site
    rm -rf station/logs