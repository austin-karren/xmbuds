//! The daemon's run loop: open the link, read the state, keep it current,
//! publish every change, give up the file at exit.
//!
//! Sends only `ReadRequest::frame` (the fixed GET list) and `ack_for`.
//! ADR-0005: the daemon holds the link while the buds are connected, reports
//! "in use by another app" when the open gets busy, never fights for the link
//! and backs off between attempts instead of retrying in a tight loop.

use std::future::Future;
use std::time::Duration;

use tokio::time::{sleep, timeout};
use xmbuds_core::{Device, LinkEvent};
use xmbuds_proto::{DataType, FrameReader, READS, Table, ack_for};

use crate::state_file::StateFile;
use crate::transport::{OpenError, Transport};

/// Timing, so tests run on a paused clock.
#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// Wait for the ACK of one request before moving on.
    pub ack_timeout: Duration,
    /// After the last request, how long to wait for stragglers before
    /// calling the first sync finished.
    pub settle: Duration,
    /// First wait after a failed open; doubles up to `retry_max`.
    pub retry_min: Duration,
    pub retry_max: Duration,
    /// Retry interval for a failed state file write.
    pub write_retry: Duration,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            ack_timeout: Duration::from_millis(1500),
            settle: Duration::from_millis(300),
            retry_min: Duration::from_secs(2),
            retry_max: Duration::from_secs(30),
            write_retry: Duration::from_secs(1),
        }
    }
}

struct Session<'a, T> {
    transport: T,
    file: &'a mut StateFile,
    device: Device,
    reader: FrameReader,
    opts: Options,
}

/// Run until `shutdown` resolves, then close the link and remove the state
/// file. Returns the transport so a test can inspect it.
pub async fn run<T: Transport>(
    transport: T,
    file: &mut StateFile,
    opts: Options,
    shutdown: impl Future<Output = ()>,
) -> T {
    let mut s = Session {
        transport,
        file,
        device: Device::new(),
        reader: FrameReader::new(),
        opts,
    };
    tokio::pin!(shutdown);
    // Initial snapshot: not connected.
    s.publish();
    let mut backoff = s.opts.retry_min;
    loop {
        let step = tokio::select! {
            () = &mut shutdown => break,
            r = s.connect_and_serve() => r,
        };
        match step {
            Ended::Closed => backoff = s.opts.retry_min,
            Ended::OpenFailed => {}
        }
        tokio::select! {
            () = &mut shutdown => break,
            () = s.wait(backoff) => {}
        }
        backoff = (backoff * 2).min(s.opts.retry_max);
    }
    s.transport.close().await;
    if let Err(e) = s.file.remove() {
        eprintln!("xmbudsd: cannot remove {}: {e}", s.file.path().display());
    }
    s.transport
}

enum Ended {
    /// The link was up and then closed.
    Closed,
    /// The open failed (busy or away).
    OpenFailed,
}

impl<T: Transport> Session<'_, T> {
    fn publish(&mut self) {
        if let Err(e) = self.file.publish(&self.device.status()) {
            eprintln!("xmbudsd: cannot write {}: {e}", self.file.path().display());
        }
    }

    /// Sleep `d`, retrying a failed state file write every `write_retry`.
    async fn wait(&mut self, d: Duration) {
        let end = tokio::time::Instant::now() + d;
        loop {
            let left = end.saturating_duration_since(tokio::time::Instant::now());
            if left.is_zero() {
                return;
            }
            if self.file.dirty() {
                sleep(left.min(self.opts.write_retry)).await;
                if let Err(e) = self.file.flush() {
                    eprintln!("xmbudsd: cannot write {}: {e}", self.file.path().display());
                }
            } else {
                sleep(left).await;
                return;
            }
        }
    }

    async fn connect_and_serve(&mut self) -> Ended {
        match self.transport.open().await {
            Ok(()) => {}
            Err(OpenError::Busy) => {
                eprintln!("xmbudsd: the control link is in use by another app");
                self.device.on_link(LinkEvent::Busy);
                self.publish();
                return Ended::OpenFailed;
            }
            Err(OpenError::Other(e)) => {
                eprintln!("xmbudsd: cannot open the control link: {e}");
                self.device.on_link(LinkEvent::Closed);
                self.publish();
                return Ended::OpenFailed;
            }
        }
        self.reader = FrameReader::new();
        self.device.on_link(LinkEvent::Opened);
        self.publish();
        if self.sync().await {
            self.device.on_link(LinkEvent::Synced);
            self.publish();
            self.serve().await;
        }
        self.transport.close().await;
        self.device.on_link(LinkEvent::Closed);
        self.publish();
        Ended::Closed
    }

    /// Send the GET list. False if the link closed.
    async fn sync(&mut self) -> bool {
        let mut seq = 0u8;
        for r in READS {
            if self.transport.send(&r.frame(seq)).await.is_err() {
                return false;
            }
            match timeout(self.opts.ack_timeout, self.read_until_ack()).await {
                Ok(Some(())) => seq = 1 - seq,
                Ok(None) => return false,
                // No ACK: keep the same sequence number for the next request.
                Err(_) => eprintln!("xmbudsd: no ack for {}", r.name),
            }
        }
        // Stragglers: replies that trail their ACK.
        let mut open = true;
        let _ = timeout(self.opts.settle, async {
            while open {
                open = self.pump().await.is_some();
            }
        })
        .await;
        open
    }

    /// Read until an ACK frame is seen. `None` if the link closed.
    async fn read_until_ack(&mut self) -> Option<()> {
        loop {
            if self.pump().await? {
                return Some(());
            }
        }
    }

    /// Read once from the link, feed every frame to the device and ACK data
    /// frames. `Some(true)` if an ACK frame was among them, `None` if the
    /// link closed or failed.
    async fn pump(&mut self) -> Option<bool> {
        let bytes = self.transport.recv().await.ok()?;
        if bytes.is_empty() {
            return None;
        }
        self.reader.push(&bytes);
        let mut acked = false;
        while let Some((_, decoded)) = self.reader.next_frame() {
            let Ok(f) = decoded else { continue };
            if f.data_type == DataType::Ack {
                acked = true;
                continue;
            }
            if self.transport.send(&ack_for(f.seq)).await.is_err() {
                return None;
            }
            let table = if f.data_type == DataType::DataMdrNo2 {
                Table::Two
            } else {
                Table::One
            };
            self.device.on_frame(table, &f.payload);
        }
        Some(acked)
    }

    /// Hold the link and publish each change the buds push, until it closes.
    async fn serve(&mut self) {
        while self.pump().await.is_some() {
            self.publish();
        }
    }
}
