// firmware/src/main.cpp — Firmware entry point for the Werkudoro line tracer.
//
// Architecture overview (see docs/architecture.md):
//   main() wires together five subsystems:
//     1. sensors  — IR array driver + calibration
//     2. control  — PID + line detection (FSM)
//     3. motor    — TB6612FNG abstraction
//     4. comms    — UDP telemetry/config protocol (talks to the Pi4 station)
//     5. state    — robot FSM (IDLE -> CALIBRATING -> LINE_FOLLOW -> LOST_LINE
//                   -> FINISH -> IDLE)
//
// For Phase 0 this file just bootstraps the subsystems and blinks the LED so we
// know the build is alive. Real control code lands in Phase 1 (see roadmap.md).

#include <Arduino.h>

#include "comms/comms.h"
#include "control/control.h"
#include "motor/motor.h"
#include "state/state.h"
#include "sensors/sensors.h"

// Built-in LED on most ESP32-S3 dev boards. The Sense variant exposes it on
// GPIO48 (RGB WS2812). Keep a boring GPIO0 blink for the MVP shell.
static constexpr uint8_t kLedPin = 2;

static robot::state::Fsm g_fsm;

void setup() {
  Serial.begin(115200);
  delay(150);
  Serial.println();
  Serial.printf("[werkudoro] firmware %s booting\n", FW_VERSION);

  pinMode(kLedPin, OUTPUT);

  // Subsystem init order matters: sensors first (so control has data), then
  // motor (so the FSM can actuate), then comms (so the station can override).
  robot::sensors::init();
  robot::motor::init();
  robot::control::init();
  robot::comms::init();
  g_fsm.begin();
}

void loop() {
  // Each subsystem exposes a `tick()` that should be called once per main
  // loop iteration. Keep the loop tight — no blocking waits inside ticks.
  robot::sensors::tick();
  robot::control::tick();
  robot::comms::tick();
  g_fsm.tick();

  // Heartbeat so we can tell the firmware is alive even with no station.
  static uint32_t last_blink = 0;
  const uint32_t now = millis();
  if (now - last_blink > 500) {
    digitalWrite(kLedPin, !digitalRead(kLedPin));
    last_blink = now;
  }
}