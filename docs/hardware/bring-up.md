# Bring-up checklist

Order matters. Wire one block, test it, then add the next. Never wire
everything first and switch on — you'll spend an hour debugging and risk
letting the magic smoke out.

## Pre-flight (no power)

- [ ] Battery measured with multimeter: 7.4V nominal (6.0V empty, 8.4V full).
- [ ] Polarity marked on battery leads (red = +, black = -).
- [ ] Step-down set to 5.0V output *before* connecting the ESP32.
- [ ] Switch + fuse installed in series with the battery's positive lead.
- [ ] No metal debris under the chassis near the ESP32.

## Step 1: ESP32 alone

- [ ] Flash the Phase 0 firmware (`pio run -e esp32s3 -t upload`).
- [ ] LED2 blinks at 1 Hz (the heartbeat).
- [ ] Serial monitor shows `[werkudoro] firmware 0.1.0-dev booting`.

## Step 2: Wi-Fi

- [ ] Configure SSID/password in `firmware/src/secrets.h` (gitignored).
- [ ] Boot; robot prints its IP. Ping it from the Pi4.
- [ ] `just station` on the Pi4 sees the robot connect but no frames yet
      (comms stub doesn't send in Phase 0).

## Step 3: Motors

- [ ] With **battery unplugged**, manually drive the wheels by hand — they
      should turn freely with no motor current flowing.
- [ ] Plug in the battery. Switch on.
- [ ] From a test sketch (`pio run --target upload -e esp32s3 -- --upload-target
      motor_test.cpp`), drive each motor at 20% PWM, then 50%, then 100%.
      Both wheels spin freely. No smoke. No excessive heat from TB6612.

## Step 4: IR sensors

- [ ] Place a white A4 sheet on the ground; put a 18 mm black tape line on it.
- [ ] Run the `sensor_test.cpp` sketch; print every sensor value to serial.
- [ ] Drag the robot across the line: each sensor should swing from "white"
      reading to "black" reading as it crosses.

## Step 5: Calibration

- [ ] Run calibration: hold the robot and move it side-to-side over the
      line for ~3 seconds.
- [ ] The serial log reports `calibration: min/max per channel`.
- [ ] `sensors::is_calibrated()` returns true.

## Step 6: First lap

- [ ] Place the robot on a straight line on a flat surface.
- [ ] From the station dashboard, set `Kp = 0.3, Ki = 0, Kd = 1.0`, base_speed 0.3.
- [ ] Press **RUN**.
- [ ] Robot drives off; you can see the live error chart respond.
- [ ] Kill with **HALT**.

If step 6 fails, open the CSV log and look at the error stream: does it
respond to your hand moving a black tape past the sensor? If not — go back
to Step 4.