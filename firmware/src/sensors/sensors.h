// firmware/src/sensors/sensors.h — IR reflective sensor array driver.
//
// The robot uses a row of N reflective IR sensors (TCRT5000 or a Pololu QTR
// clone) looking down at the track. Each sensor returns an analog reading:
// low = reflective surface (white), high = absorptive surface (black line).
//
// We aggregate them into a single "line position" error in the range
// [-1000, +1000] using a weighted average (a.k.a. the "Kermadec" /
// "continuous error" trick). See docs/pid-tuning.md.
//
// Phase 0: this is a stub. Phase 1 fills in the real ADC reads + calibration.

#pragma once

#include <cstdint>

namespace robot::sensors {

// Number of sensors in the array. 5 is the classic beginner count; 8 is the
// contest-grade count. We pick at compile time via -DSENSOR_COUNT=N.
#ifndef SENSOR_COUNT
#define SENSOR_COUNT 5
#endif

static constexpr int kSensorCount = SENSOR_COUNT;

// Line position error: -1000 = line fully under the leftmost sensor,
//                       +1000 = line fully under the rightmost sensor,
//                          0  = line centered.
// Returns false if NO sensor sees a line (lost-line condition).
bool read_line_position(int& out_error);

// Raw per-sensor reading for diagnostics / calibration. 0..4095 (12-bit ADC).
void read_raw(uint16_t out_values[kSensorCount]);

// Calibration: drive the robot side-to-side over the line boundary (manual
// or scripted). We track min/max per sensor, then map raw -> [0,1000].
void calibrate_begin();
void calibrate_step();   // call ~50 Hz while dragging across the line
void calibrate_end();

// True once calibrate_end() has succeeded.
bool is_calibrated();

// One-shot init.
void init();

// Per-loop tick.
void tick();

}  // namespace robot::sensors