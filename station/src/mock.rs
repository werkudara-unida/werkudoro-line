//! Mock telemetry generator — used when no robot is online (`station --mock`).
//!
//! Pretends to oscillate around a line: error is a slow sine wave, turn
//! command follows a PD controller against it. Random noise on the
//! measurement keeps the dashboard honest.

use anyhow::Result;
use std::time::Duration;

use crate::logs::Logger;
use crate::ws::TelemetryBus;

pub async fn run(bus: TelemetryBus, logger: Logger) -> Result<()> {
    let mut t_ms = 0u32;
    loop {
        t_ms = t_ms.wrapping_add(20);
        let phase = (t_ms as f32) / 1000.0 * 0.7; // 0.7 rad/s
        let err_raw = (phase.sin() * 600.0) as i16;
        let err_raw = err_raw + (((t_ms / 17) as f32).sin() * 25.0) as i16;
        let turn = -(err_raw as f32) * 0.0006;
        let frame = protocol::TelemetryFrame {
            tick_ms: t_ms,
            error: err_raw,
            turn_cmd: turn,
            base_speed: 0.45,
            battery_mv: 7900,
            state: 2, // LineFollow
            pid_p: 0.4,
            pid_i: 0.0005,
            pid_d: 4.0,
        };
        logger.record(&frame);
        bus.publish(&frame);
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}
