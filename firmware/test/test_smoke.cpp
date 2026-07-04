// firmware/test/test_smoke.cpp — Native unit test, run with `pio test -e native`.
// Smoke test only: makes sure the workspace compiles and the FSM ticks in
// its initial state. Real tests land with each subsystem in Phase 1+.

#include <unity.h>

#include "../src/state/state.h"

void setUp() {}
void tearDown() {}

void test_fsm_starts_idle() {
  robot::state::Fsm fsm;
  fsm.begin();
  TEST_ASSERT_EQUAL(static_cast<int>(robot::state::State::Idle),
                    static_cast<int>(fsm.current()));
}

void test_fsm_tick_is_safe() {
  robot::state::Fsm fsm;
  fsm.begin();
  fsm.tick();  // should not crash and should remain in Idle.
  TEST_ASSERT_EQUAL(static_cast<int>(robot::state::State::Idle),
                    static_cast<int>(fsm.current()));
}

int main() {
  UNITY_BEGIN();
  RUN_TEST(test_fsm_starts_idle);
  RUN_TEST(test_fsm_tick_is_safe);
  return UNITY_END();
}