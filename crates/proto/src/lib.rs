//! Sony MDR v2 wire format: frames, commands and replies, with no I/O.
//!
//! Ported from `libmdr` (mos9527/SonyHeadphonesClient @ `40f6d29`, MIT). See
//! `NOTICE.md` for the file list and GitHub issue #2 for the probe task.
//!
//! This crate holds the read half of the protocol only. There is no builder
//! for a SET command, on purpose (m1 spike: reads only). A write is added in
//! m3 together with its read-back.

pub mod frame;
pub mod read;

pub use frame::{DataType, Frame, FrameError, FrameReader, ack_for, pack, unpack};
pub use read::{READS, ReadRequest, Table, describe};
