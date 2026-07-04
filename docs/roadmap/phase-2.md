# Phase 2 — Hardware bring-up

**Goal**: parts have arrived, are assembled, and each module has been tested
individually before they ever have to work together.

**Exit criterion**: every subsystem passes its standalone bring-up test
(see [hardware/bring-up.md](../hardware/bring-up.md)). The robot can be
driven manually from the station (slider-style joystick).

## Tasks

### Order
- [ ] Finalise [BOM](../hardware/bom.md) picked from recommendations.
- [ ] Buy components (Shopee/AliExpress/Tokopedia). Allow ~3 weeks shipping.
- [ ] While waiting, finish Phase 1 in sims.

### Assembly
- [ ] Solder the IR sensor array to a row of header pins.
- [ ] Mount sensor bar 3–5 mm above the ground, angled down a bit.
- [ ] Mount motors + wheels to the chassis; caster ball at the front.
- [ ] Wire [TB6612 -> ESP32](../hardware/wiring.md).
- [ ] Step-down converter (LiPo 7.4V -> 5V) to ESP32's VIN.
- [ ] Battery -> switch -> fuse -> distribution. See [safety](../hardware/safety.md).
- [ ] Cable management — keep motor wires away from IR sensor wires.

### Bring-up
- [ ] Blink an LED with the real board (sanity).
- [ ] Wi-Fi connects to home AP.
- [ ] Each IR sensor reads white/black on a white A4 paper.
- [ ] Each motor spins forward at low PWM with no load.
- [ ] UDP telemetry reaches the station (run `just station`, watch logs).
- [ ] Send a config packet from the station, robot acks.

### Manual drive
- [ ] Add a temporary `DIRECT_DRIVE` mode controlled from the station UI.
- [ ] Confirm turns (one wheel forward, other wheel stop/reverse).
- [ ] Confirm battery voltage reads at least roughly correct.

## Risks to watch for

- LiPo polarity. Always use a smoke stopper / fusible load on first power-up.
- ESP32 ADC non-linearity at the high and low end. Plan to use mid-band only.
- TB6612 standby pin must be pulled high; otherwise the motors never run.

## Next

[Phase 3 — Real-world tuning](phase-3.md).