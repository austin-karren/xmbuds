//! `xmbuds status` and `xmbuds watch`: read `status.json`, never the buds.
//!
//! Shaped after `pods status` / `pods watch` in superultrainc/pods @ `661ebdd`.
//! `watch` prints one compact line each time the file's content changes, and
//! an empty-state line when the file is removed (the daemon stopped).

use std::io;
use std::path::Path;
use std::time::Duration;

/// The line printed by `watch` when the file is absent.
pub const ABSENT: &str = "{\"daemon\":\"stopped\"}";

/// Read the file. `Ok(None)` if it does not exist.
///
/// # Errors
/// On any read error other than not-found.
pub fn read(path: &Path) -> io::Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(s) => Ok(Some(s.trim_end().to_string())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Re-indent one compact JSON line.
///
/// # Errors
/// If the text is not JSON.
pub fn pretty(line: &str) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(&serde_json::from_str::<serde_json::Value>(line)?)
}

/// Poll the file and call `emit` with each new line (and `ABSENT` when it
/// goes away), starting with the current one. Stops when `emit` returns false.
pub fn watch(path: &Path, every: Duration, mut emit: impl FnMut(&str) -> bool) {
    let mut last: Option<String> = None;
    loop {
        let now = read(path)
            .ok()
            .flatten()
            .unwrap_or_else(|| ABSENT.to_string());
        if last.as_deref() != Some(&now) {
            if !emit(&now) {
                return;
            }
            last = Some(now);
        }
        std::thread::sleep(every);
    }
}

#[cfg(test)]
mod tests;
