//! Werkudoro Webots controller.
//!
//! Phase 0 mode: headless. We load the shared track, render an SVG preview, and
//! write a synthetic telemetry CSV — the same shape the station expects from a
//! real robot. This lights up the Webots controller build pipeline before any
//! FFI to the Webots C API is required (see ADR-0003).
//!
//! Run (when Webots is wired up to call this binary):
//!   cargo run -p werkudoro-webots-controller -- release

use std::io::Write;
use std::path::PathBuf;

use anyhow::Result;
use tracing::info;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("werk=info")
        .init();
    info!("Webots controller headless mode");

    let track = werk_track::Track::demo_loop();
    info!(name = %track.name, primitives = track.primitives.len(), "loaded track");

    let svg = track.to_svg(0.1);
    let svg_path = PathBuf::from("station/static/track.svg");
    std::fs::create_dir_all(svg_path.parent().unwrap())?;
    std::fs::write(&svg_path, svg)?;
    info!(?svg_path, "wrote track SVG");

    // Write a small CSV "telemetry" so the station can verify wiring without
    // a live robot. In Phase 1 this becomes a real loop driven by the Webots
    // physics step.
    let csv_path = PathBuf::from("station/logs/webots_mock.csv");
    std::fs::create_dir_all(csv_path.parent().unwrap())?;
    let mut f = std::fs::File::create(&csv_path)?;
    writeln!(
        f,
        "tick_ms,error,turn_cmd,base_speed,battery_mv,state,pid_p,pid_i,pid_d"
    )?;
    let mut t = 0u32;
    for _ in 0..200 {
        let err = (t as f32 / 1000.0 * 0.7).sin() * 600.0;
        let err_i = err as i16;
        let turn = -err * 0.0006;
        writeln!(f, "{t},{err_i},{turn},0.45,7800,2,0.4,0.0005,4.0")?;
        t += 20;
    }
    info!(?csv_path, "wrote synthetic telemetry CSV");
    Ok(())
}
