# Troubleshooting

Common bumps collected in one place. If something isn't here, please open
an issue so we can add it.

## Install / build

### `pio: command not found`

You probably forgot `uv sync`. Run it from the repo root:

```sh
uv sync
```

Then use `uv run pio …` (or `just build-firmware`) instead of calling
`pio` directly — the latter uses your system Python which doesn't have
PlatformIO installed.

### `uv: command not found`

Install uv from <https://docs.astral.sh/uv/>:

```sh
curl -LsSf https://astral.sh/uv/install.sh | sh
```

### Python venv not finding tools

If `uv run pio` errors with "command not found" or "no module named pio",
make sure you're running from the repo root where `pyproject.toml` lives.
`uv sync` writes a `.venv/` at that location.

### Rust build error: `linker 'cc' not found`

You need a C compiler. Install `build-essential` (Debian/Ubuntu),
`base-devel` (Arch), or "Command Line Tools" (macOS).

### `error: toolchain '...' is not installed`

Run `rustup default stable`, then re-run.

## Station

### Dashboard opens but no data

With `--mock` you should see a moving sine wave. If not:

- Check the terminal for errors from `cargo run`.
- Hard-refresh the browser (`Ctrl+Shift+R`).
- Verify `ws://127.0.0.1:8000/ws` is reachable. Browser dev-tools "Network
  → WS" tab will show whether the WebSocket connected.

### Port already in use

```sh
just station -- --addr 0.0.0.0:8001   # different port
```

### Station can't see the robot

- The robot and station must be on the same Wi-Fi.
- Confirm the station's `--telemetry-port` matches the firmware's
  destination port.
- Watch firewall prompts — Windows usually pops up on first bind.

## Wokwi

### "Failed to load diagram"

The JSON probably has a typo. Wokwi shows the row/column of the problem.
Validate with <https://jsonlint.com/>.

### LEDs don't light up

Double-check pin names. The board id `board-esp32-s3-devkitc-1` exposes
`D0`, `D1`, … not raw GPIO numbers. Pin mapping lives at
<https://docs.wokwi.com/parts-board-esp32-s3-devkitc-1>.

## Webots

### "Library `_voorbeeld_proto` not found"

Webots caches protos; restart it after editing `.wbt` files outside the GUI.

### Controller doesn't take over the robot

Make sure the `controller` field in the world file points to a *binary*
that exists (`cargo build -p werkudoro-webots-controller --release`). Webots
will run the binary in the world's controller folder if you give it a
relative path.

## Git / CI

### markdownlint complaining

```sh
just lint
```

Fixes the obvious ones. If a rule is too strict, edit
[`/.markdownlint.yml`](https://github.com/<owner>/werkudoro-line/blob/main/.markdownlint.yml).

### Pre-commit hooks aren't running

Install them once after `uv sync`:

```sh
just setup
# or: uv run pre-commit install
```

To run all hooks on demand:

```sh
uv run pre-commit run --all-files
```

## Still stuck?

Open an issue at <https://github.com/<owner>/werkudoro-line/issues> with:

1. The exact command you ran.
2. The exact error message.
3. Your OS + Rust/PlatformIO versions (`rustc --version`, `pio --version`).