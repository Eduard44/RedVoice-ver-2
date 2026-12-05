//! A tiny log file writer. The log lives in `<data folder>/logs/redvoice.log`
//! so the owner can send it when something goes wrong.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();
static LOCK: Mutex<()> = Mutex::new(());

/// Keep the log small: when it passes this size it is moved to `redvoice.old.log`.
const MAX_BYTES: u64 = 2 * 1024 * 1024;

pub fn init(logs_dir: &Path) {
    let _ = fs::create_dir_all(logs_dir);
    let path = logs_dir.join("redvoice.log");
    if fs::metadata(&path).map(|m| m.len() > MAX_BYTES).unwrap_or(false) {
        let _ = fs::rename(&path, logs_dir.join("redvoice.old.log"));
    }
    let _ = LOG_PATH.set(path);
}

pub fn path() -> Option<PathBuf> {
    LOG_PATH.get().cloned()
}

pub fn write(level: &str, msg: &str) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let line = format!("{} [{}] {}\n", format_utc(secs), level, msg);
    if cfg!(debug_assertions) {
        eprint!("{line}");
    }
    let Some(path) = LOG_PATH.get() else { return };
    let _guard = LOCK.lock();
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(line.as_bytes());
    }
}

pub fn info(msg: impl AsRef<str>) {
    write("INFO", msg.as_ref());
}

pub fn error(msg: impl AsRef<str>) {
    write("ERROR", msg.as_ref());
}

/// Format seconds since 1970 as `YYYY-MM-DD HH:MM:SS UTC` without extra crates.
fn format_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // Civil-from-days algorithm (Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(mo <= 2);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{m:02}:{s:02} UTC")
}

#[cfg(test)]
mod tests {
    #[test]
    fn formats_dates() {
        assert_eq!(super::format_utc(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(super::format_utc(1_796_484_979), "2026-12-05 15:36:19 UTC");
    }
}
