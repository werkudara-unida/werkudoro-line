//! CSV logging of every telemetry frame received/published this session.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use anyhow::Result;
use protocol::TelemetryFrame;

/// One CSV row per telemetry frame. Cheap to clone (Arc-shared file).
#[derive(Clone)]
pub struct Logger {
    file: Arc<Mutex<File>>,
}

impl Logger {
    pub fn start(custom: Option<PathBuf>) -> Result<Self> {
        std::fs::create_dir_all("station/logs").ok();
        let path = match custom {
            Some(p) => p,
            None => PathBuf::from(format!("station/logs/telemetry_{}.csv", local_timestamp())),
        };
        tracing::info!(?path, "telemetry log file");
        let mut f = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&path)?;
        writeln!(
            f,
            "tick_ms,error,turn_cmd,base_speed,battery_mv,state,pid_p,pid_i,pid_d"
        )?;
        Ok(Self {
            file: Arc::new(Mutex::new(f)),
        })
    }

    pub fn record(&self, frame: &TelemetryFrame) {
        if let Ok(mut f) = self.file.lock() {
            let _ = writeln!(
                f,
                "{},{},{},{},{},{},{},{},{}",
                frame.tick_ms,
                frame.error,
                frame.turn_cmd,
                frame.base_speed,
                frame.battery_mv,
                frame.state,
                frame.pid_p,
                frame.pid_i,
                frame.pid_d
            );
            let _ = f.flush();
        }
    }
}

/// Filesystem-safe timestamp. Uses only std so we avoid adding `chrono` as a
/// dependency for this one use. Format: `YYYYmmdd_HHMMSS` in *local* time
/// (kept simple: uses chrono-style components derived from Unix epoch).
fn local_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Cracked-down civil date algebra (Howard Hinnant, public domain).
    let (y, m, d, hh, mm, ss) = civil(secs);
    format!("{y:04}{m:02}{d:02}_{hh:02}{mm:02}{ss:02}")
}

/// Convert seconds-since-epoch (UTC) to local civil components. We ignore
/// timezone for the *filename* — accuracy to the second is plenty here.
fn civil(secs: u64) -> (i32, u32, u32, u32, u32, u32) {
    let z = (secs / 86400) as i64 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let y = (y + if m <= 2 { 1 } else { 0 }) as i32;
    let s = secs % 86400;
    (
        y,
        m,
        d,
        (s / 3600) as u32,
        ((s / 60) % 60) as u32,
        (s % 60) as u32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_at_epoch_is_1970_01_01() {
        let (y, m, d, hh, mm, ss) = civil(0);
        assert_eq!((y, m, d, hh, mm, ss), (1970, 1, 1, 0, 0, 0));
    }

    #[test]
    fn civil_rounds_up_correctly() {
        // 86400 seconds later, should be 1970-01-02.
        let (y, m, d, _, _, _) = civil(86400);
        assert_eq!((y, m, d), (1970, 1, 2));
    }
}
