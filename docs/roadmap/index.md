# Roadmap

The project grows in five phases, MVP → contest-grade. Each phase has a
**goal** (what it delivers), an **exit criterion** (what makes it "done"),
and links to the docs/pages that explain the details.

| Phase | Name | Goal | Time est. |
|---|---|---|---|
| 0 | [Foundations](phase-0.md) | Repo + toolchain + Wokwi smoke test | 1–2 weeks |
| 1 | [Sim MVP](phase-1.md) | Robust algo in Wokwi + Webots + station | 2–3 weeks |
| 2 | [Hardware bring-up](phase-2.md) | Components bought & assembled | 2 weeks |
| 3 | [Real-world tuning](phase-3.md) | Robot follows a real-life track | 2–3 weeks |
| 4 | [Contest-grade](phase-4.md) | Maze, encoders, adaptive PID, vision | 1+ month |

Dates are rough — this is a hobby learning project first.

## Where in the journey are we?

Today we are in **Phase 0**. The plan and the repo skeleton are committed;
firmware builds; the station dashboard works in `--mock`; both simulators
have stub worlds. The next steps are tracked as GitHub issues labelled
`phase-1`.

## How phases interact

- Each phase ends with a working demo (something you can record a video of).
- We don't lock in the hardware until Phase 2, so most algorithm work in
  Phase 0–1 doesn't need any parts.
- Phase 4 work can overlap with earlier phases (e.g. you can experiment with
  Webots vision before the real chassis arrives).

## Reading order

1. [Phase 0 — Foundation](phase-0.md)
2. [Phase 1 — Sim MVP](phase-1.md)
3. [Phase 2 — Hardware bring-up](phase-2.md)
4. [Phase 3 — Real-world tuning](phase-3.md)
5. [Phase 4 — Contest-grade](phase-4.md)