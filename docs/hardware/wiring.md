# Wiring guide

Complete wiring for the Phase 2–3 robot. See [`bom.md`](bom.md) for the parts
list and [`safety.md`](safety.md) before you power anything up.

## Block diagram

```mermaid
flowchart TD
  BAT["LiPo 2S 7.4V<br/>+ XT60"] --> SWITCH["Switch + 5A fuse"]
  SWITCH --> MOTORS_RAW["Motors (Vmotor)"]
  SWITCH --> Buck["Step-down MP1584 -> 5V"]
  Buck --> ESP["ESP32-S3 (VIN/5V)"]
  Bucks --> SENSORS["IR sensors VCC"]
  ESP -- "GPIO + PWM" --> TB["TB6612FNG"]
  TB  -- "MOTOR OUT" --> MOT[Motors ×2]
  SENSORS -- "analog" --> ESP
```

## Power

The ESP32-S3's `5V` pin is fed *after* the step-down (LiPo is 7.4V, too high
for the ESP32's onboard regulator on a long run). The motors run straight
from the LiPo via the TB6612 (which tolerates up to 15V on VMOT).

- :red_circle: **Always fuse the battery rail.** A 5A automotive blade fuse
  is enough.
- :red_circle: **Common ground**: ESP32 GND, TB6612 GND, MP1584 GND, and
  battery negative must all meet.

## Pin map (firmware `board.h`)

| Function | ESP32-S3 pin | Notes |
|---|---|---|
| Sensor IR0  | GPIO1   | ADC1_CH0 — input only on S3 |
| Sensor IR1  | GPIO2   | ADC1_CH1 |
| Sensor IR2  | GPIO3   | ADC1_CH2 |
| Sensor IR3  | GPIO4   | ADC1_CH3 |
| Sensor IR4  | GPIO5   | ADC1_CH4 |
| Left motor PWM  | GPIO6 (LEDC) | |
| Left motor IN1  | GPIO7  | |
| Left motor IN2  | GPIO8  | |
| Right motor PWM | GPIO9 (LEDC) | |
| Right motor IN1 | GPIO10 | |
| Right motor IN2 | GPIO11 | |
| TB6612 STBY    | GPIO12 | HIGH = enabled |
| Battery ADC    | GPIO13 | Voltage divider to detect low SoC |
| Heartbeat LED  | GPIO2 (on DevKit) | matches `main.cpp` |

!!! note "Pin choices are tentative until Phase 2"

    The Phase 1 Wokwi diagram uses `D0`-`D7` aliases. Once we confirm the
    real board's ADC1 channels and PWM-capable pins, this table is finalised
    and a generated `firmware/src/board.h` is committed.

## Schematic conventions

- Red wire = Vmotor (battery +).
- Black wire = GND.
- Yellow = signals (GPIO/PWM/analog).

Use a 26 AWG silicone wire (flexible) for motor leads; 30 AWG Kynar for
jumper wires between ESP32 and sensors.

## First-time-solder tips

- Get a flux pen. Solder won't wet properly without flux on the TCRT5000
  pads.
- Tin the pad first, then heat the pad+lead together, then add solder.
- Don't trust breadboard contacts for motor current — solder to a small
  perfboard.

## Next

- [Bring-up checklist](bring-up.md) — the order to test each module.