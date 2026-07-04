# Werkudoro-Line docs

These docs are written for a beginner. If a word looks unfamiliar, check the
[glossary](reference/glossary.md) — every term is explained there.

## TL;DR

- **Werkudoro-Line** is a small line-following robot ("line tracer"). It sees
  a black line on the floor with a row of IR sensors, decides how to steer
  using a PID controller, and drives two DC motors to follow the line.
- The robot's **brain** is an ESP32-S3 running C++ firmware. A separate
  **station** (Rust running on a Raspberry Pi 4 or laptop) lets you tune the
  robot live, watching graph plots in a browser.
- Two **simulations**: [Wokwi](https://wokwi.com) for fast algorithm testing
  in the browser, [Webots](https://cyberbotics.com) for physics-realistic
  runs.

## Where to go next

| You want to | Go to |
|---|---|
| Set up your computer | [Install toolchain](getting-started/install.md) |
| Build the project | [First build](getting-started/build.md) |
| See the dashboard | [Run the station](getting-started/station.md) |
| See the firmware sim | [Run Wokwi sim](getting-started/wokwi.md) |
| See the physics sim | [Run Webots sim](getting-started/webots.md) |
| Understand the big picture | [Architecture overview](architecture/index.md) |
| See what's planned | [Roadmap phases](roadmap/index.md) |
| Buy components | [Bill of materials](hardware/bom.md) |
| Wire it up | [Wiring guide](hardware/wiring.md) |
| Tune PID | [PID tuning guide](control/pid-tuning.md) |
| Understand wire bytes | [Wire protocol](reference/protocol.md) |
| Decisions and "why" | [ADRs](adr/index.md) |