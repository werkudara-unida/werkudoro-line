// firmware/src/comms/comms.cpp — Phase 0 stub.
// Phase 1: Wi-Fi (WiFiSTA) -> UDP bind -> parse incoming config -> publish
// telemetry at the configured rate. Uses ArduinoWiFi + AsyncUDP on ESP32.

#include "comms.h"

namespace robot::comms {

void init() {}
void tick() {}
void publish_telemetry(const control::Config& /*cfg*/,
                       int /*err*/, float /*turn*/,
                       float /*vbat*/, uint8_t /*state*/) {}

}  // namespace robot::comms