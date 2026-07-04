# Station modules

The station is a Rust binary built on **axum**. It serves a small web UI for
live tuning + logs every telemetry frame to CSV.

```
station/
├── src/
│   ├── main.rs     CLI entry, wires tasks together
│   ├── server.rs   axum router (HTTP + WebSocket)
│   ├── ws.rs       Broadcast channel for telemetry frames
│   ├── udp.rs      Inbound UDP listener + outbound ConfigSender
│   ├── mock.rs     Synthetic telemetry generator (--mock)
│   └── logs.rs     CSV logger (one row per telemetry frame)
└── static/
    └── index.html  Vanilla JS + Plotly dashboard (no build step)
```

## Task layout

Three async tasks run concurrently under one `tokio` runtime:

| Task | What it does |
|---|---|
| **inbound** | `udp::listen` (or `mock::run` with `--mock`). Decodes frames and pushes them into the broadcast bus + logger. |
| **web**    | `axum::serve` — HTTP server, WebSocket upgrades, serves static files. |
| (per-WS)   | Spawned on each WebSocket connection; reads from the broadcast bus and writes to the socket. |

## Broadcast bus (`ws.rs`)

A `tokio::sync::broadcast` channel of JSON strings. Cheap clones: every
WebSocket subscriber holds a `Receiver`; the inbound task holds the single
`Sender`. At 50 Hz telemetry we lag < 5 s before backpressure kicks in,
which is plenty for live tuning.

## Logger (`logs.rs`)

Append-only CSV, one file per station session:

```
station/logs/telemetry_<YYYYMMDD>_<HHMMSS>.csv
```

Columns: `tick_ms, error, turn_cmd, base_speed, battery_mv, state, pid_p, pid_i, pid_d`.

Open in any spreadsheet for post-session review.

## Config sender (`udp.rs`)

When the user clicks **RUN** or drags a slider, the dashboard POSTs JSON to
`/api/config`. The handler builds a `ConfigFrame`, encodes it via the
`protocol` crate, and ships it over UDP to the robot's last-seen source
address. With no robot connected (`--mock`), the sender simply drops the
bytes — the UI still responds normally.

## Dashboard UI (`static/index.html`)

No build step. Just `<script src="https://cdn.plot.ly/...">` and a single
HTML file. Two Plotly charts (line error, turn command) extend traces on
each WebSocket message. Five sliders + RUN/HALT buttons POST to
`/api/config`.

This is deliberately tiny so you can read the whole thing in one sitting.
When it grows past ~300 lines, we'll split it into `static/js/*` modules.

## Webots controller

The Webots controller is a *separate* binary (the
`werkudoro-webots-controller` crate), not part of the station. It launches
as a child process by Webots; in Phase 0 it runs headless and writes a
synthetic CSV. See [sim/webots](../sim/webots.md).