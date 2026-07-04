// firmware/src/motor/motor.h — TB6612FNG H-bridge abstraction.
//
// We drive two brushed DC motors (left & right) through a TB6612FNG. Each side
// needs 2 logic pins (IN1 / IN2) plus 1 PWM pin. Plus standby (STBY) to
// enable/disable both channels at once. See docs/wiring.md.
//
// Single drive entry point:
//   drive(base_speed, turn)  -> base_speed in [0,1], turn in [-1,+1]
//   Positive turn -> robot yaws to the right (left wheel faster).

#pragma once

#include <cstdint>

namespace robot::motor {

void init();

// base_speed: 0..1 fraction of max PWM (1023 @ 10-bit).
// turn:      -1..+1 differential. Left wheel = base + turn, right = base - turn.
//            Each side is clamped to [0, 1]; reverse currently NOT used.
void drive(float base_speed, float turn);

// Hard stop (coast) and brake (short the windings).
void coast();
void brake();

// Set PWM duty directly (for bring-up tests). 0..1023.
void set_pwm_raw(uint16_t left, uint16_t right);

void tick();

}  // namespace robot::motor