// firmware/src/control/control.h — Line-following PID controller.
//
// Single-input single-output:
//   input  = sensor error in [-1000, +1000]   (from sensors::read_line_position)
//   output = turn command in [-1.0, +1.0]     (positive = turn right)
//
// The base speed is fixed; turn command is applied as a differential to the
// left/right wheels. See docs/pid-tuning.md for the math and tuning procedure.
//
// Implementation lands in Phase 1. This header establishes the interface the
// station will adjust over the wire.

#pragma once

#include <cstdint>

namespace robot::control {

struct PidGains {
  float kp;
  float ki;
  float kd;
};

// Default conservative gains. Tune live from the station.
inline constexpr PidGains kDefaultGains{ 0.40f, 0.0005f, 4.0f };

// Whole-controller config block, mirrored on the wire by ../comms.
struct Config {
  PidGains pid{};
  float    base_speed   = 0.45f;  // 0..1 of max PWM
  float    max_turn     = 0.6f;   // clamp for |turn|
  uint32_t tick_rate_hz = 100;
};

void init();
void tick();

// Live tuning setters, called from comms when a config packet arrives.
void set_config(const Config& cfg);
const Config& get_config();

}  // namespace robot::control