// firmware/src/state/state.h — Robot finite-state machine.
//
// Kept deliberately tiny: one enum + one Fsm class. Transitions are guarded
// by sensor availability & the station's run/halt commands.
//
//   IDLE  --(start cmd)-->     CALIBRATING
//   CALIBRATING --(ok)-->      LINE_FOLLOW
//   LINE_FOLLOW --(lost)-->    LOST_LINE
//   LOST_LINE   --(found)-->  LINE_FOLLOW
//   *           --(stop cmd)--> IDLE
//   LINE_FOLLOW --(finish)-->  FINISH  (auto -- after lap counter)

#pragma once

#include <cstdint>

namespace robot::state {

enum class State : uint8_t {
  Idle        = 0,
  Calibrating = 1,
  LineFollow  = 2,
  LostLine    = 3,
  Finish      = 4,
};

class Fsm {
 public:
  void begin();
  void tick();

  State current() const { return state_; }

 private:
  State state_ = State::Idle;
};

}  // namespace robot::state