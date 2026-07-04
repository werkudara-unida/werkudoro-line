# Bill of materials (BOM)

What to buy, why, and rough IDR estimates. Recommended for a "hobbyist MVP
with a clear path to contests". Total: **~Rp 250–400k** if you don't already
have the Pi 4 + ESP32-S3 Sense.

> Always price-check on Shopee/AliExpress/Tokopedia before ordering.

## You already have

- :white_check_mark: **ESP32-S3 Sense** (brain, with built-in camera for the
  optional Phase 4 vision fusion).
- :white_check_mark: **Raspberry Pi 4** (base station).

## Shopping list

| Part | Recommended | Est. price (IDR) | Notes |
|---|---|---|---|
| IR sensor array | 5× TCRT5000 modules **or** 1× Pololu QTR-8A clone | 30k–80k | QTR-8A is easier to mount & calibrate. |
| Motor driver | TB6612FNG breakout | 15k–25k | Smaller & more efficient than L298N. |
| Motors ×2   | N20 micro metal gearbox, 1:30 or 1:100 | 30k–60k | Match the gear ratio to top speed goal. |
| Wheels ×2   | 42mm, matching the N20 shaft | 10k–20k | Common "white rubber" type. |
| Caster ball | Single omnidirectional caster | 5k | For the robot's "third wheel". |
| Chassis     | 2WD acrylic mini kit | 30k–60k | Or 3D-print your own. |
| Battery     | LiPo 2S 7.4V 600–1000mAh | 50k–80k | Don't skimp; cheap LiPo = puff / fire. |
| Battery connector | XT60 or JST-XH matching the battery | 5k | |
| Step-down  | MP1584 (or similar) to 5V | 5k–10k | Powers the ESP32 + sensors. |
| Switch     | Slide switch + 5A automotive fuse | 5k | Cuts battery power. |
| Wire       | 22–28 AWG, jumper, header pins | 10k | |
| Soldering  | Solder + flux + helping hands | (one-time) | If you've never soldered, practice on perfboard first. |

## What you should *not* buy yet (deferred)

- Motor encoders + encoder discs — Phase 4 only.
- OLED display (SSD1306) — optional in Phase 3.
- WS2812 RGB LED — optional in Phase 1.
- Different chassis / wheels — only if Phase 4 speed runs need it.

## Why these choices?

See the ADRs:

- [ADR-0001: Hybrid ESP32 robot + Pi4 station](../adr/0001-hybrid-esp32-pi4.md)
- [ADR-0005: TB6612FNG over L298N](../adr/0005-motor-driver-tb6612.md)
- [ADR-0006: IR sensor over camera for MVP](../adr/0006-ir-over-camera-mvp.md)

## Where to buy

- **Shopee/AliExpress/Tokopedia** for most parts.
- **Pololu official** for the QTR-8A if you want known quality.
- **Local Indonesian robot shops** (e.g. Tokopedia: "IRC Robotics",
  "Indobot") for same-week shipping.

## Tips for newcomers

- Always check the ** polarity** of the battery *before* plugging it in.
- Buy a 5A fuse. It has saved many ESP32s.
- A "smoke stoper" (automotive fuse bulb adapter) is worth the ~10k if this
  is your first time powering custom electronics. See [safety notes](safety.md).