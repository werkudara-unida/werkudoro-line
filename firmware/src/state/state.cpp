// firmware/src/state/state.cpp — Phase 0 stub.

#include "state.h"

namespace robot::state {

void Fsm::begin() { state_ = State::Idle; }

void Fsm::tick() {
  // Phase 1: consult sensors::read_line_position() and comms for run/halt
  // commands and update state_ accordingly. For now just stay Idle.
}

}  // namespace robot::state