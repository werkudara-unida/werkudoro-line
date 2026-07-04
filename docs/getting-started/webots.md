# Run the Webots simulation

Webots is a robotics simulator with realistic physics: motor inertia, wheel
slip, mass. Heavier than Wokwi, but more faithful to the real robot.

## TL;DR

```sh
webots sim/webots/werkudoro.wbt
# or: just sim-webots
```

Then hit **Play** in Webots.

## Prerequisites

1. Download and install [Webots](https://cyberbotics.com/) (R2023b or later).
2. Build the Rust controller:
   ```sh
   cargo build -p werkudoro-webots-controller --release
   ```

## What's in the world (Phase 0)

- A ground plane with a placeholder checker texture.
- A placeholder green box standing in for the robot. Phase 1 replaces this
  with a real `WerkudoroRobot` proto containing motors and IR sensors.

The Rust controller currently runs in a *headless* mode — it loads the
shared track, writes an SVG preview into `station/static/track.svg`, and
dumps a synthetic telemetry CSV. The integration with the Webots C API
happens in Phase 1 (see [ADR-0003](../adr/0003-webots-rust-controller.md)).

## Layout

```
sim/webots/
├── werkudoro.wbt          World file
├── protos/
│   └── WerkudoroRobot/    Custom proto (Phase 1)
└── controller/            Rust crate (the controller binary)
```

## When to use Webots over Wokwi

| Use Wokwi when…                  | Use Webots when… |
|---|---|
| Iterating on the algorithm        | You need wheel slip / inertia |
| Testing the comms protocol        | You need real-world sensor noise |
| Doing fast CI runs                | You want a visual "robot movie"  |
| Learning the firmware              | Tuning physical PID on a mass   |

## Next

- [Read docs locally](docs.md) for browsing this site offline.