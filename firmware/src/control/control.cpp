// firmware/src/control/control.cpp
//
// Phase 0 stub. The real PID (with anti-windup + derivative low-pass) is
// implemented in Phase 1, see docs/pid-tuning.md.

#include "control.h"

namespace robot::control {

namespace {
Config g_cfg{};
}

void init() {
  g_cfg.pid = kDefaultGains;
  // g_cfg.base_speed / max_turn / tick_rate_hz initializers above.
}

void tick() {
  // Phase 1 outline:
  //   1. err = sensors::read_line_position(); if !ok -> FSM handles LOST_LINE.
  //   2. integ += err * dt; clamp to anti-windup band.
  //   3. deriv = low-pass(error - prev_error) / dt.
  //   4. turn = Kp*err + Ki*integ + Kd*deriv; clamp to [-max_turn, max_turn].
  //   5. motor::drive(base_speed, -turn);  (left +, right -)
}

void set_config(const Config& cfg) { g_cfg = cfg; }
const Config& get_config() { return g_cfg; }

}  // namespace robot::control