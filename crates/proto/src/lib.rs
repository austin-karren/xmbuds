//! Sony MDR v2 wire format: frames, commands and replies, with no I/O.
//!
//! Ported from `libmdr` (mos9527/SonyHeadphonesClient @ `40f6d29`, MIT). See
//! `NOTICE.md` for the file list and GitHub issue #2 for the probe task.
//!
//! This crate holds the read half of the protocol only (m1 spike: reads only).
//! The only public ways to build a frame to send are [`ReadRequest::frame`],
//! whose payloads come from the fixed [`READS`] list, and [`ack_for`], an empty
//! ACK. The generic packer is crate-private. A test checks that every opcode in
//! [`READS`] is on an allow-list of GET opcodes. That covers this list; it does
//! not stop a later change from adding a SET. A write is added in m3 together
//! with its read-back, by a reviewed change.

pub mod frame;
pub mod read;

pub use frame::{DataType, Frame, FrameError, FrameReader, ack_for, unpack};
pub use read::{READS, ReadRequest, Table, describe};
