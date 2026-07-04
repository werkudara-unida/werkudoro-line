// firmware/src/sensors/sensors.cpp
//
// Phase 0 stub: everything returns plausible defaults so control/comms can be
// developed against this interface before any real ADC reads happen.

#include "sensors.h"

#include <Arduino.h>

namespace robot::sensors {

namespace {
constexpr int kAdcMaxBits = 12;            // ESP32 ADC1 default width
constexpr uint32_t kAdcMax = (1u << kAdcMaxBits) - 1u;

uint16_t g_raw[kSensorCount] = {};
uint16_t g_min[kSensorCount];
uint16_t g_max[kSensorCount];
bool     g_calibrated = false;
}  // namespace

void init() {
  // ESP32-S3 ADC1 GPIOs vary per board. Real pin assignment lives in
  // firmware/src/board.h once the wiring is finalized (docs/wiring.md).
  for (int i = 0; i < kSensorCount; ++i) {
    g_min[i] = kAdcMax;
    g_max[i] = 0;
  }
}

void tick() {
  // Phase 1 will: analogRead(...) each sensor's pin into g_raw[].
  // For now we leave them at 0 — `read_line_position()` will report "lost".
  for (int i = 0; i < kSensorCount; ++i) {
    g_raw[i] = 0;
  }
}

void read_raw(uint16_t out_values[kSensorCount]) {
  for (int i = 0; i < kSensorCount; ++i) out_values[i] = g_raw[i];
}

bool read_line_position(int& out_error) {
  // Weighted average: weights span [-N/2 .. +N/2] in 1000ths of half-width.
  // Map each sensor's normalized value (black -> high) into the formula.
  // Stub: no sensor sees a line.
  out_error = 0;
  return false;
}

void calibrate_begin() {
  g_calibrated = false;
  for (int i = 0; i < kSensorCount; ++i) {
    g_min[i] = kAdcMax;
    g_max[i] = 0;
  }
}

void calibrate_step() {
  // Update g_min/g_max using current g_raw[]. Real impl in Phase 1.
}

void calibrate_end() {
  g_calibrated = true;
  // Could persist to NVS (preferences lib) here so we survive power cycle.
}

bool is_calibrated() { return g_calibrated; }

}  // namespace robot::sensors