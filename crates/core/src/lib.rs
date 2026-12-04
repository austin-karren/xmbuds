//! Device state as a pure machine: decoded MDR replies and link events in, a
//! [`Status`] out. No sockets, no clock, no files, so every behaviour is
//! testable against `xmbuds-fake`.
//!
//! Shaped after `crates/core` in superultrainc/pods @ `661ebdd` (`status.rs`,
//! `state.rs`): the status is one value that serialises to one line of JSON,
//! and the daemon drops a new status equal to the last. The schema is
//! `docs/status-json.md`.
//!
//! Reads only. This crate decodes replies; it builds no requests.

mod decode;
mod status;

pub use decode::Readings;
pub use status::{
    AmbientLevel, Battery, BatteryCell, Capabilities, ConnectionInfo, ConnectionMode,
    ListeningMode, Status,
};

use xmbuds_proto::Table;

/// What happened to the control link, as the daemon sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkEvent {
    /// The control link opened; the first reads are in flight.
    Opened,
    /// The first reads finished.
    Synced,
    /// The link closed or could not open for a reason other than busy.
    Closed,
    /// The link could not open because another client holds it (ADR-0005).
    Busy,
}

/// The device machine.
#[derive(Debug, Default)]
pub struct Device {
    link: Link,
    readings: Readings,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Link {
    #[default]
    Down,
    Opening,
    Synced,
    Busy,
}

impl Device {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A link event. Closing or busy forgets every reading, so a status never
    /// shows stale values from a link that is gone.
    pub fn on_link(&mut self, event: LinkEvent) {
        self.link = match event {
            LinkEvent::Opened => Link::Opening,
            LinkEvent::Synced => Link::Synced,
            LinkEvent::Closed => Link::Down,
            LinkEvent::Busy => Link::Busy,
        };
        if matches!(event, LinkEvent::Closed | LinkEvent::Busy) {
            self.readings = Readings::default();
        }
    }

    /// A data frame from the buds: the table it came on and its payload.
    /// Frames this crate does not decode are ignored.
    pub fn on_frame(&mut self, table: Table, payload: &[u8]) {
        self.readings.apply(table, payload);
    }

    /// The status to publish now.
    #[must_use]
    pub fn status(&self) -> Status {
        let in_use_by_other = match self.link {
            Link::Down => None,
            Link::Busy => Some(true),
            Link::Opening | Link::Synced => Some(false),
        };
        Status::from_readings(self.link == Link::Synced, &self.readings, in_use_by_other)
    }
}

#[cfg(test)]
mod tests;
