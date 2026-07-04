# Run the Wokwi simulation

Wokwi is a browser-based simulator for ESP32 and Arduino. Perfect for
iterating on firmware without any physical hardware. Docs:
<https://docs.wokwi.com/>.

## TL;DR

Open [`sim/wokwi/diagram.json`](https://github.com/<owner>/werkudoro-line/blob/main/sim/wokwi/diagram.json)
at <https://wokwi.com/projects/new> and import it.

## Option A — Wokwi web editor (quickest)

1. Go to <https://wokwi.com/projects/new>.
2. Click the upload-arrow (or press `Ctrl+Shift+V`) and load
   `sim/wokwi/diagram.json`.
3. Replace the auto-generated `sketch.ino` with the contents of
   `firmware/src/main.cpp`.
4. Hit the red **Play** button.

You should see five debug LEDs blink; that's the firmware heartbeat.

## Option B — VS Code extension (recommended)

The VS Code extension lets you simulate your real PlatformIO build, so what
you see in Wokwi is exactly what would run on the ESP32-S3.

1. Install [Wokwi for VS Code](https://marketplace.visualstudio.com/items?itemName=wokwi.wokwi-vscode).
2. Open the `firmware/` folder in VS Code.
3. Build the Wokwi env:
   ```sh
   uv run pio run -d firmware -e wokwi
   # or: just build-firmware  (then `pio run -e wokwi` once Justfile supports it)
   ```
4. From the Command Palette, run **Wokwi: Start Simulator**. It picks up
   `sim/wokwi/diagram.json` and the build artefact from
   `firmware/.pio/build/wokwi/firmware.bin`.

## What's in the diagram (Phase 0)

- 1× ESP32-S3 DevKitC board.
- 5× debug LEDs (red, orange, yellow, green, blue) — a stand-in for the IR
  sensor array debug indicators.

In Phase 1 we'll add: IR sensor array (analog), a TB6612FNG motor driver,
two DC motors, and a virtual track fixture on the Wokwi floor.

## Editing the diagram

The diagram is a plain JSON file. The Wokwi reference for board parts and
pin names lives at <https://docs.wokwi.com/parts-board-esp32-s3-devkitc-1>.
See [`sim/wokwi/README.md`](https://github.com/<owner>/werkudoro-line/blob/main/sim/wokwi/README.md)
for our conventions.

## Limitations

Wokwi simulates the *digital* logic of the ESP32. It does not model motor
inertia, wheel slip, or sensor optics. Once those matter (Phase 2+), switch
to Webots.

## Next

- [Run Webots sim](webots.md) for physics-realistic sim.