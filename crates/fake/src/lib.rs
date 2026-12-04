//! A simulated WF-1000XM6 that speaks `xmbuds-proto`, so CI runs without hardware.
//!
//! It answers the GET reads in `xmbuds_proto::READS`. The replies are the ones
//! the owner's buds gave in `knowledge/xm6-mdr-reads.log` (run 5, 2026-12-04),
//! loaded from a copy of that log at build time, so the fake cannot drift from
//! what was observed. A request the real buds `ACK`ed without a reply (not
//! supported) gets the same here: an ACK and nothing else.
//!
//! The fake only reads requests and never writes state of its own; tests change
//! what it reports with [`FakeBuds::set_reply`] and push frames with
//! [`FakeBuds::unsolicited`].

use std::collections::HashMap;

use xmbuds_proto::{DataType, FrameReader, ack_for};

/// The recorded run, a copy of `knowledge/xm6-mdr-reads.log`. A test checks the
/// two are identical.
pub const RECORDED_LOG: &str = include_str!("xm6-run5.log");

/// `(is_table_two, request opcode, inquired type)`.
type Key = (bool, u8, u8);

#[derive(Debug)]
pub struct FakeBuds {
    replies: HashMap<Key, Vec<u8>>,
    reader: FrameReader,
    /// Sequence number of the next data frame the fake sends.
    seq: u8,
}

impl Default for FakeBuds {
    fn default() -> Self {
        Self::xm6()
    }
}

/// Hex bytes at the start of `s`: space-separated two-digit uppercase tokens.
fn leading_hex(s: &str) -> Vec<u8> {
    s.split(' ')
        .map_while(|t| {
            (t.len() == 2
                && t.bytes()
                    .all(|b| b.is_ascii_digit() || (b'A'..=b'F').contains(&b)))
            .then(|| u8::from_str_radix(t, 16).ok())
            .flatten()
        })
        .collect()
}

impl FakeBuds {
    /// The buds as recorded: Ambient Sound (Auto), 85/84/48 percent, AAC.
    ///
    /// # Panics
    /// If the embedded log is malformed (a test covers it).
    #[must_use]
    pub fn xm6() -> Self {
        let mut replies = HashMap::new();
        // The log can print a late reply under the next request's TX line, so
        // a reply is keyed by itself: the request opcode is the reply's minus
        // one, and the inquired type is the reply's second byte.
        for line in RECORDED_LOG
            .lines()
            .take_while(|l| !l.starts_with("# Two-client"))
        {
            if let Some(rest) = line.strip_prefix("RX reply ")
                && let Some((head, after)) = rest.split_once("payload=")
            {
                let payload = leading_hex(after);
                if payload.len() >= 2 {
                    let key = (head.starts_with("DataMdrNo2"), payload[0] - 1, payload[1]);
                    replies.entry(key).or_insert(payload);
                }
            }
        }
        Self {
            replies,
            reader: FrameReader::new(),
            seq: 0,
        }
    }

    /// Replace (or add) the reply for a request. `payload` is the full reply
    /// payload, opcode first.
    pub fn set_reply(&mut self, table_two: bool, request: [u8; 2], payload: &[u8]) {
        self.replies
            .insert((table_two, request[0], request[1]), payload.to_vec());
    }

    /// Make the buds stop answering a request (the "not supported" case).
    pub fn clear_reply(&mut self, table_two: bool, request: [u8; 2]) {
        self.replies.remove(&(table_two, request[0], request[1]));
    }

    /// The frames the buds send in answer to bytes from the host: an ACK per
    /// data frame, then the recorded reply if there is one. ACK frames from
    /// the host get no answer.
    pub fn handle(&mut self, bytes: &[u8]) -> Vec<Vec<u8>> {
        self.reader.push(bytes);
        let mut out = Vec::new();
        while let Some((_, decoded)) = self.reader.next_frame() {
            let Ok(f) = decoded else { continue };
            if f.data_type == DataType::Ack {
                continue;
            }
            out.push(ack_for(f.seq));
            let table_two = f.data_type == DataType::DataMdrNo2;
            let reply = (f.payload.len() >= 2)
                .then(|| {
                    self.replies
                        .get(&(table_two, f.payload[0], f.payload[1]))
                        .cloned()
                })
                .flatten();
            if let Some(reply) = reply {
                out.push(self.data_frame(f.data_type, &reply));
            }
        }
        out
    }

    /// A frame the buds push without being asked (a mode changed on the buds).
    pub fn unsolicited(&mut self, table_two: bool, payload: &[u8]) -> Vec<u8> {
        let t = if table_two {
            DataType::DataMdrNo2
        } else {
            DataType::DataMdr
        };
        self.data_frame(t, payload)
    }

    fn data_frame(&mut self, t: DataType, payload: &[u8]) -> Vec<u8> {
        let frame = xmbuds_proto::frame::device_frame(t, self.seq, payload);
        self.seq = 1 - self.seq;
        frame
    }
}

#[cfg(test)]
mod tests;
