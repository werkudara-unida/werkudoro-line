# ADR-0005: Motor driver — TB6612FNG over L298N

## Status

Accepted

## Context

We need a dual-channel brushed DC motor driver that can:

- Power two N20 micro metal motors at up to ~250 mA each, 7.4 V.
- Take 3.3 V logic from the ESP32 (the L298N's EN pin sometimes needs
  5 V; workaround exists but is annoying).
- Fit on a small chassis.
- Be cheap and easy to solder (beginner-friendly).

Two common options:

- **L298N** — the classic red PCB the entire Arduino community uses.
  Old bipolar Darlington design.
- **TB6612FNG** — a modern MOSFET driver. Same Arduino ecosystem
  footprint but more efficient.

## Decision

Pick the **TB6612FNG** breakout.

## Consequences

Good:

- 1.2 A continuous per channel (vs L298N's 2 A but with huge voltage
  drop and heat).
- 0.5 Ω on-resistance (vs L298N's ~1.8 V drop), so we waste less
  battery and produce less heat.
- 3.3 V logic-compatible (the L298N's EN pin often wants 5 V).
- Smaller PCB; fits on a small robot chassis.
- Same wiring mental model (IN1, IN2, PWM) — the firmware is
  interchangeable if we ever do swap.

Bad:

- Slightly harder to find in local Indonesian shops than the L298N.
  Mitigated by order-from-Shopee / AliExpress.
- Smaller pads; for a beginner who's never soldered SMD, this is more
  intimidating. Available as a pre-assembled breakout board from Pololu
  clones that's through-hole-friendly.

## Alternatives considered

- **L298N**: easier to source locally; but the heat dissipation drops
  useful battery voltage and complicates step-down design.

## References

- [Wiring guide](../hardware/wiring.md)