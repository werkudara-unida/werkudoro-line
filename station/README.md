# `station` crate — Werkudoro base station (Rust, axum).

The base station runs on the Raspberry Pi 4 (or any laptop) and provides:

- A small web dashboard at `http://<pi>:8000/`.
- Live PID tuning sliders that push `ConfigFrame`s back to the robot over UDP.
- A live plot of `TelemetryFrame`s received from the robot (Plotly + WS).
- CSV logging of every session to `station/logs/<timestamp>.csv`.

Until the real robot is online, run it with `--mock` to generate a synthetic
telemetry stream so you can develop the UI without hardware.

## Run

```sh
# from repo root
just station
# or manually
cargo run -p station -- --mock --addr 0.0.0.0:8000 --telemetry-port 9000
```

## Module map

```
station/
├── src/
│   ├── main.rs     CLI entry point (clap), wires everything together
│   ├── udp.rs      UDP listener for inbound telemetry, sender for config
│   ├── mock.rs     synthetic telemetry when no robot is connected
│   ├── server.rs   axum routes: GET /, GET /ws, POST /api/config
│   ├── ws.rs       WebSocket broadcast of telemetry frames
│   └── logs.rs     rotating CSV logger
└── static/         vanilla JS + Plotly dashboard (served by axum)
```