# Simulation

Two sims, shared track model. Use the one that fits the question you're
asking.

## Which sim for which job?

| I want to… | Use |
|---|---|
| Iterate fast on the algorithm  | [Wokwi](wokwi.md) |
| Develop the comms protocol     | [Wokwi + station](wokwi.md) |
| Run in CI / GitHub Actions     | [Wokwi](wokwi.md) (no GUI needed) |
| Test wheel slip / mass         | [Webots](webots.md) |
| Tune for the physical robot    | [Webots](webots.md) + onboard test |
| Show a nice "robot driving" video | [Webots](webots.md) |

## Shared foundation

Both sims cooperate with the rest of the project via two Rust crates:

- [`werk-track`](https://github.com/<owner>/werkudoro-line/tree/main/werk-track)
  — defines the track. The same JSON file renders into a Wokwi floor
  texture *and* a Webots wall/floor set. See [Sharing tracks](shared-tracks.md).
- [`protocol`](https://github.com/<owner>/werkudoro-line/tree/main/protocol)
  — wire format. Sim controllers and the real robot all speak the same
  language, so the station works with either.

## Where each lives

```
sim/
├── wokwi/        diagram.json + sketch (browser sim)
└── webots/       .wbt world + Rust controller
```