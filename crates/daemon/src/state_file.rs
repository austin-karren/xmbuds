//! The state file frontends watch: replaced whole on every change, removed at stop.
//!
//! Rules are Pods' (`crates/daemon/src/daemon/state_file.rs` in
//! superultrainc/pods @ `661ebdd`): the path is
//! `$XDG_STATE_HOME/<app>/status.json` with a `$HOME/.local/state` fallback; a
//! write goes to a temporary file and is renamed over the target, so a reader
//! never sees half a file; a state equal to the last one is dropped; a failed
//! write is retried; the file is removed on exit.

use std::ffi::OsStr;
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use xmbuds_core::Status;

const APP_DIR: &str = "xmbuds";
const FILE_NAME: &str = "status.json";
const HOME_STATE_DIR: &str = ".local/state";

/// `$XDG_STATE_HOME/xmbuds/status.json`, else `$HOME/.local/state/xmbuds/status.json`.
/// An unset, empty or relative `XDG_STATE_HOME` falls back to `HOME`.
#[must_use]
pub fn path(xdg_state_home: Option<&OsStr>, home: Option<&OsStr>) -> Option<PathBuf> {
    let base = match xdg_state_home.map(Path::new).filter(|d| d.is_absolute()) {
        Some(d) => d.to_path_buf(),
        None => Path::new(home.filter(|h| !h.is_empty())?).join(HOME_STATE_DIR),
    };
    Some(base.join(APP_DIR).join(FILE_NAME))
}

/// The path from the process environment.
#[must_use]
pub fn default_path() -> Option<PathBuf> {
    path(
        std::env::var_os("XDG_STATE_HOME").as_deref(),
        std::env::var_os("HOME").as_deref(),
    )
}

#[derive(Debug)]
pub struct StateFile {
    path: PathBuf,
    /// The last line written successfully.
    written: Option<String>,
    /// The line we want on disk; differs from `written` while a write is failing.
    wanted: Option<String>,
}

impl StateFile {
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            written: None,
            wanted: None,
        }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Publish a status. A status equal to the last one writes nothing.
    ///
    /// # Errors
    /// If the write fails; the line stays wanted and [`flush`](Self::flush) retries it.
    pub fn publish(&mut self, status: &Status) -> io::Result<()> {
        self.wanted = Some(status.to_line());
        self.flush()
    }

    /// True while a wanted line is not on disk.
    #[must_use]
    pub fn dirty(&self) -> bool {
        self.wanted != self.written
    }

    /// Retry a failed write.
    ///
    /// # Errors
    /// If the write fails again.
    pub fn flush(&mut self) -> io::Result<()> {
        let Some(line) = self.wanted.clone() else {
            return Ok(());
        };
        if self.written.as_ref() == Some(&line) {
            return Ok(());
        }
        write_atomic(&self.path, &line)?;
        self.written = Some(line);
        Ok(())
    }

    /// Remove the file at exit. A file already gone is fine.
    ///
    /// # Errors
    /// If the file exists and cannot be removed.
    pub fn remove(&mut self) -> io::Result<()> {
        self.wanted = None;
        self.written = None;
        match fs::remove_file(&self.path) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

fn write_atomic(path: &Path, line: &str) -> io::Result<()> {
    let dir = path.parent().ok_or(ErrorKind::InvalidInput)?;
    DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    let tmp = dir.join(format!(".{FILE_NAME}.tmp"));
    let mut f = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&tmp)?;
    f.write_all(line.as_bytes())?;
    f.write_all(b"\n")?;
    f.sync_all()?;
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests;
