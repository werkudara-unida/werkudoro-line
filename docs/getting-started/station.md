# Run the station

The **station** is the Rust app that shows a live dashboard in your browser.
You can run it without any robot hardware by passing `--mock`.

## TL;DR

```sh
just station
# or: cargo run -p station -- --mock --addr 0.0.0.0:8000
```

Then open <http://127.0.0.1:8000>.

## What you should see

- A panel on the left with sliders for `Kp`, `Ki`, `Kd`, `base_speed`,
  `max_turn`, plus **RUN** / **HALT** buttons.
- Two live plots on the right: **line error** (from the IR sensor array) and
  **turn command** (PID output).
- A connection status indicator at the top.

In `--mock` mode, the charts wiggle with a synthetic sine wave so you can
develop the UI without a real robot. The buttons send config packets into the
void — that's expected.

## CLI flags

```
Options:
      --addr <ADDR>              HTTP bind address [default: 0.0.0.0:8000]
      --telemetry-port <PORT>    UDP port for robot telemetry [default: 9009]
      --mock                     Generate fake telemetry (no real robot)
      --log-file <PATH>          Override CSV log path
  -h, --help                     Print help
```

## Where logs go

Every telemetry frame is appended to a CSV file under `station/logs/`. The
default filename includes a local-timestamp suffix so each run is preserved
separately. Open the CSV in any spreadsheet to inspect a session.

## Connecting a real robot

Once the firmware is configured (Phase 1+), the robot will:

1. Join the same Wi-Fi network (or the station hosts an AP).
2. Send `TelemetryFrame` packets to the station's UDP port (`9009` by
   default).
3. Receive `ConfigFrame` packets back when you move the sliders.

See [Wire protocol](../reference/protocol.md) for the byte layout.

## Next

- [Run Wokwi sim](wokwi.md) to see the firmware half in action.