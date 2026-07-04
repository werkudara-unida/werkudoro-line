# Wokwi simulation

Phase 0 Wokwi setup for the Werkudoro firmware. Wokwi is a browser/VS Code
simulator for ESP32 (and Arduino) — perfect for iterating on the algorithm
and the comms protocol *before* the hardware arrives.

## Open in Wokwi web

1. Go to <https://wokwi.com/projects/new>.
2. Click the upload-arrow icon (or press `Ctrl+Shift+V`) and load
   `sim/wokwi/diagram.json`.
3. Replace the `sketch.ino` with the contents of `firmware/src/main.cpp`
   (Wokwi's web editor doesn't read PlatformIO source layout).

## Open in VS Code (recommended)

1. Install the [Wokwi for VS Code](https://marketplace.visualstudio.com/items?itemName=wokwi.wokwi-vscode) extension.
2. Open the `firmware/` folder as the PlatformIO project.
3. Build the Wokwi env:
   ```sh
   pio run -e wokwi
   ```
4. Run "Wokwi: Start Simulator" — it picks up `sim/wokwi/diagram.json` and the
   build artifact from `firmware/.pio/build/wokwi/firmware.bin`.

## Phase plan

| Phase | What's in Wokwi |
|---|---|
| 0 (now) | ESP32-S3 + 5 debug LEDs (sanity build) |
| 1 | + IR sensor array (analog) + TB6612 + 2x DC motor + virtual track |
| 2 | + live telemetry seen by the station via the simulated Wi-Fi |
| 4+ | Encoders, intersection detection — main loop tested with replay |

## Changing the diagram

The diagram is plain JSON at [`diagram.json`](diagram.json). The Wokwi
reference for parts and pin names is the Wokwi docs:
<https://docs.wokwi.com/parts-board-esp32-s3-devkitc-1>.

## When to move to Webots

Wokwi simulates the *digital* robot (sensors and motors are idealised). When
motor inertia, wheel slip, and mass start to matter (Phase 2+), switch to
[`sim/webots/`](../webots/). The two sims share the track model via the
[`werk-track`](../../werk-track/) Rust crate.