//! The byte pipe to the buds. RFCOMM for real (`rfcomm`), a fake in tests and
//! for `xmbudsd --fake` (`fake_transport`, feature `fake`).

use std::future::Future;
use std::io;

/// Why a link could not open.
#[derive(Debug)]
pub enum OpenError {
    /// Another client holds the control link (ADR-0005).
    Busy,
    /// Anything else: buds away, no `BlueZ`, SDP failed.
    Other(io::Error),
}

pub trait Transport: Send {
    /// Open the control link.
    fn open(&mut self) -> impl Future<Output = Result<(), OpenError>> + Send;
    /// Send bytes on the open link.
    fn send(&mut self, bytes: &[u8]) -> impl Future<Output = io::Result<()>> + Send;
    /// The next bytes from the buds; an empty vector means the link closed.
    fn recv(&mut self) -> impl Future<Output = io::Result<Vec<u8>>> + Send;
    /// Close the link. Closing a closed link is fine.
    fn close(&mut self) -> impl Future<Output = ()> + Send;
}
