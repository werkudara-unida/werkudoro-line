// firmware/src/motor/motor.cpp — Phase 0 stub.
// Phase 1 wires up LEDC PWM channels and the TB6612 pins from board.h.

#include "motor.h"

namespace robot::motor {

void init() {}
void tick() {}
void drive(float base_speed, float turn) { (void)base_speed; (void)turn; }
void coast() {}
void brake() {}
void set_pwm_raw(uint16_t left, uint16_t right) { (void)left; (void)right; }

}  // namespace robot::motor