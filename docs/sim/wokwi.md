# Wokwi guide

[Wokwi](https://wokwi.com) is a browser/VS Code simulator for ESP32 and
Arduino. Idealised: no motor inertia, no friction, no ambient IR noise.
Perfect for algorithm and comms work where you just want to know "does my
code do what I think it does".

## How to run

See [getting-started/wokwi.md](../getting-started/wokwi.md) — both the web
and VS Code paths are documented there.

## Project layout

[`sim/wokwi/`](https://github.com/<owner>/werkudoro-line/tree/main/sim/wokwi)

```
sim/wokwi/
├── diagram.json    Wokwi project JSON (parts + connections)
└── tracks/         Virtual track floor textures (Phase 1+)
```

## Running the firmware

The firmware project (PlatformIO) has an `wokwi` env specifically for
running inside Wokwi:

```sh
pio run -e wokwi
```

This produces `firmware/.pio/build/wokwi/firmware.bin`, which the Wokwi VS
Code extension picks up automatically.

For the **web editor** path (no PlatformIO integration), you copy
`firmware/src/main.cpp` into the Wokwi `sketch.ino` by hand. This is a
trade-off for not having to install anything.

## What works in Wokwi (Phase 0 → Phase 1 plan)

| Feature | Phase 0 | Phase 1 |
|---|---|---|
| Boot + heartbeat | ✅ | ✅ |
| IR sensor array | stub | analog pins + virtual track |
| Motor + TB6612 | stub | PWM + direction pins |
| Wi-Fi + UDP | stub | yes (using Wokwi's virtual Wi-Fi) |
| Telemetry to station | no | yes |

## Limitations

- No physics — motors spin instantly at the commanded PWM.
- No sensor noise. ADC reads are ideal.
- No wheel slip or mass.

When these matter, switch to [Webots](webots.md).

## Customising the diagram

The diagram is plain JSON. Wokwi docs are the source of truth:
<https://docs.wokwi.com>. Pin names follow the
`board-esp32-s3-devkitc-1` reference.

## Sharing with Webots

The same `Track` from [`werk-track`](https://github.com/<owner>/werkudoro-line/tree/main/werk-track)
is used to generate the Wokwi floor texture. So if you edit the track,
*both* sims get the update. See [Sharing tracks](shared-tracks.md).