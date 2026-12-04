//! The `xmbuds` daemon and CLI, as a library so the parts are testable.
//!
//! Layout follows `crates/daemon` in superultrainc/pods @ `661ebdd`: a state
//! file writer (`state_file`, after `daemon/state_file.rs`), a run loop over a
//! transport (`session`), and thin binaries. Reads only: the daemon sends the
//! GET list in `xmbuds_proto::READS` and ACKs, nothing else.

pub mod cli;
#[cfg(feature = "fake")]
pub mod fake_transport;
pub mod rfcomm;
pub mod session;
pub mod state_file;
pub mod transport;
