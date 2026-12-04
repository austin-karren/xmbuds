//! A [`Transport`] over `xmbuds-fake`. Used by the tests and by
//! `xmbudsd --fake`, which lets a frontend run with no Bluetooth at all.

use std::io;
use std::time::Duration;

use tokio::sync::mpsc;
use xmbuds_fake::FakeBuds;

use crate::transport::{OpenError, Transport};

/// What the fake buds do when the daemon opens the link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario {
    /// The recorded XM6 on Classic (AAC).
    Connected,
    /// The recorded XM6 with LE Audio carrying the stream (codec LC3).
    Lc3,
    /// Another client holds the link: the open gets busy.
    Busy,
    /// The buds are away: the open fails.
    Away,
}

impl Scenario {
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "connected" => Self::Connected,
            "lc3" => Self::Lc3,
            "busy" => Self::Busy,
            "away" => Self::Away,
            _ => return None,
        })
    }
}

pub struct FakeTransport {
    scenario: Scenario,
    buds: FakeBuds,
    tx: mpsc::UnboundedSender<Vec<u8>>,
    rx: mpsc::UnboundedReceiver<Vec<u8>>,
    open: bool,
    /// Frames to deliver `after` the link opens: `(after, frame)`; an empty
    /// frame is a closed link.
    scheduled: Vec<(Duration, Vec<u8>)>,
    /// How many times `open` was called (tests read it).
    pub opens: u32,
}

impl FakeTransport {
    #[must_use]
    pub fn new(scenario: Scenario) -> Self {
        let mut buds = FakeBuds::xm6();
        if scenario == Scenario::Lc3 {
            buds.set_reply(false, [0x12, 0x02], &[0x13, 0x02, 0x30]);
        }
        let (tx, rx) = mpsc::unbounded_channel();
        Self {
            scenario,
            buds,
            tx,
            rx,
            open: false,
            scheduled: Vec::new(),
            opens: 0,
        }
    }

    /// The simulated buds, for a test to change what they say.
    pub fn buds(&mut self) -> &mut FakeBuds {
        &mut self.buds
    }

    /// Push a frame on their own, `after` the link opens, on every open.
    pub fn schedule_push(&mut self, after: Duration, table_two: bool, payload: &[u8]) {
        let f = self.buds.unsolicited(table_two, payload);
        self.scheduled.push((after, f));
    }

    /// Close the link `after` it opens, on every open.
    pub fn schedule_drop(&mut self, after: Duration) {
        self.scheduled.push((after, Vec::new()));
    }

    /// Change what the next `open` does.
    pub fn set_scenario(&mut self, s: Scenario) {
        self.scenario = s;
    }
}

impl Transport for FakeTransport {
    #[allow(clippy::unused_async_trait_impl)] // the trait is async; this part never waits
    async fn open(&mut self) -> Result<(), OpenError> {
        self.opens += 1;
        match self.scenario {
            Scenario::Busy => Err(OpenError::Busy),
            Scenario::Away => Err(OpenError::Other(io::Error::new(
                io::ErrorKind::NotFound,
                "buds away (fake)",
            ))),
            Scenario::Connected | Scenario::Lc3 => {
                while self.rx.try_recv().is_ok() {}
                self.open = true;
                for (after, frame) in self.scheduled.clone() {
                    let tx = self.tx.clone();
                    tokio::spawn(async move {
                        tokio::time::sleep(after).await;
                        let _ = tx.send(frame);
                    });
                }
                Ok(())
            }
        }
    }

    #[allow(clippy::unused_async_trait_impl)] // the trait is async; this part never waits
    async fn send(&mut self, bytes: &[u8]) -> io::Result<()> {
        if !self.open {
            return Err(io::ErrorKind::NotConnected.into());
        }
        for f in self.buds.handle(bytes) {
            let _ = self.tx.send(f);
        }
        Ok(())
    }

    async fn recv(&mut self) -> io::Result<Vec<u8>> {
        if !self.open {
            return Err(io::ErrorKind::NotConnected.into());
        }
        let v = self.rx.recv().await.unwrap_or_default();
        if v.is_empty() {
            self.open = false;
        }
        Ok(v)
    }

    async fn close(&mut self) {
        self.open = false;
    }
}
