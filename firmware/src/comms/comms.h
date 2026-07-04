// firmware/src/comms/comms.h — UDP telemetry & config (talks to the Pi4 station).
//
// Two logical channels over the same UDP socket:
//   - Telemetry  (robot -> station)  20-50 Hz, struct via CBOR or JSON.
//   - Config     (station -> robot)   pushed live; robot acks.
//
// Wire format spec lives in docs/protocol.md. The Rust-side decoder is the
// `protocol` crate, so firmware and station share a single source of truth.

#pragma once

#include <cstdint>

#include "control/control.h"

namespace robot::comms {

void init();
void tick();

// Called by control/state when they want to publish a telemetry frame.
void publish_telemetry(const control::Config& cfg_snapshot,
                       int                     sensor_error,
                       float                   turn_cmd,
                       float                   battery_voltage,
                       uint8_t                 state_id);

}  // namespace robot::comms