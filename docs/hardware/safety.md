# Safety notes

This is a low-voltage project (max ~8.4V) but a LiPo battery can dump
dozens of amps into a short, which is enough to melt wire, burn a PCB trace,
or ignite the battery. A few habits keep you safe.

## LiPo handling

- **Never short the battery leads.** Even a momentary short can weld a wire
  to a pad.
- **Never charge unattended.** Use a balance charger and stay in the same
  room.
- **Never puncture or**, if you see the battery puff up, stop using it.
  Puffed LiPos are degraded and can ignite later. Dispose at a battery
  recycling point.
- **Storage voltage** if you don't use the robot for > 2 weeks: 3.8V/cell.
  Your balance charger has a "storage" mode.

## Fuses and switches

- Always wire a 5A automotive blade fuse in series with the battery's
  positive. It's the cheapest insurance you'll ever buy.
- A switch right after the fuse lets you kill power instantly without
  unplugging.
- If you smell burning and can't see why, flip the switch *first*, then
  unplug.

## First power-up

- **Smoke stopper**: a 12V car bulb in series with the battery will limit
  current to ~2 A. If the bulb glows brightly when you switch on, something
  is shorted.
- After first power-up, feel each chip with the back of your finger. Warm
  is fine; hot is not. If anything is too hot to touch, switch off
  immediately and re-check the wiring.

## Wiring discipline

- Use **one common ground point**. Daisy-chaining ground through a sensor
  wire is a classic cause of mysterious reboots.
- Keep **motor leads away from IR sensor leads**; PWM can couple into the
  ADC and trash line detection. Twisted pair for each motor, separate bundle
  for the sensors.
- Strain-relieve every wire. A wire that breaks off mid-race is hard to
  diagnose.

## Handling the ESP32-S3 Sense

- The Sense variant has a camera on a flex cable. Don't flex it more than
  ~5 mm or the ribbon will crack.
- The metal shield around thecamera is grounded; if you mount the board near
  a metal standoff, check for a short.
- The ESP32-S3 is **3.3V logic**, *not* 5V. If you wire a 5V signal into a
  GPIO, you'll eventually cook the pin.

## Static

- Touch a grounded metal object (radiator, the metal case of a desktop PC)
  before handling the ESP32-S3 in winter.

## Eye safety

- The IR LEDs on the TCRT5000 are usually low power. Don't stare at a
  powered sensor from 5 cm away. General practice: don't put your eye near
  IR LEDs, period.

## What to do if a LiPo starts smoking

1. Switch off power if safe.
2. Move the battery to a non-flammable surface (metal tray, concrete
   floor) outdoors.
3. Do **not** pour water on it. Cover with sand or use a fire blanket if
   available.
4. Ventilate the room. Leave. Call emergency services if it doesn't stop
   within a minute.