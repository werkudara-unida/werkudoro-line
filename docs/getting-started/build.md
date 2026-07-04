# First build

After [installing the toolchain](install.md), clone and build everything.

## TL;DR

```sh
git clone https://github.com/<owner>/werkudoro-line.git
cd werkudoro-line
just build
```

## What `just build` does

1. `cargo build --workspace --all-features` — compiles the Rust crates:
   - `protocol` (wire format),
   - `werk-track` (track model used by sims),
   - `station` (the dashboard binary),
   - `werkudoro-webots-controller` (the Webots sim brain).
2. `uv run pio run -d firmware` — compiles the ESP32 firmware for the
   `esp32-s3-devkitc-1` board target via the uv-managed PlatformIO.

Each step is independent. If you only need one half:

```sh
cargo build --workspace          # just Rust
uv run pio run -d firmware       # just firmware (uses uv env)
```

## Useful `just` recipes

```sh
just             # list every recipe
just test        # cargo test --workspace
just lint        # clippy + fmt check + markdownlint
just fmt          # auto-format changes
just clean        # remove build artefacts
```

See [`Justfile`](https://github.com/<owner>/werkudoro-line/blob/main/Justfile)
for the full list.

## Common build errors

### `pio: command not found`

You probably forgot `uv sync` (see [install](install.md)). Run:

```sh
uv sync
```

Then retry. Don't run `pio` directly — use `uv run pio …` so it picks up
the project venv. `just build-firmware` does this for you.

### `uv: command not found`

Install uv (see [install](install.md)):

```sh
curl -LsSf https://astral.sh/uv/install.sh | sh
```

### `error: toolchain 'x86_64-unknown-linux-gnu' is not installed`

Run `rustup default stable` and try again.

### Disk space

A full workspace build needs about 1.5 GB. Run `just clean` to reclaim space.

## Next

- [Run the station](station.md) to see the dashboard in your browser.