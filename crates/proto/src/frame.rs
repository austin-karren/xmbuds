//! MDR packet framing.
//!
//! Ported from `libmdr/src/Command.cpp` and `libmdr/include/mdr/Command.hpp`
//! (mos9527/SonyHeadphonesClient @ `40f6d29`, MIT): markers, escaping,
//! checksum, `MDRPackCommand` and `MDRUnpackCommand`. The sequence rule (the
//! ACK carries `1 - seq`) is from `libmdr/src/Headphones.cpp`.

const START: u8 = 0x3E; // '>'
const END: u8 = 0x3C; // '<'
const ESCAPE: u8 = 0x3D; // '='

/// The `MDRDataType` byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataType {
    Data,
    Ack,
    /// Table 1 (`DATA_MDR`).
    DataMdr,
    /// Table 2 (`DATA_MDR_NO2`).
    DataMdrNo2,
    Other(u8),
}

impl DataType {
    #[must_use]
    pub fn byte(self) -> u8 {
        match self {
            Self::Data => 0,
            Self::Ack => 1,
            Self::DataMdr => 12,
            Self::DataMdrNo2 => 14,
            Self::Other(b) => b,
        }
    }

    #[must_use]
    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::Data,
            1 => Self::Ack,
            12 => Self::DataMdr,
            14 => Self::DataMdrNo2,
            other => Self::Other(other),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub data_type: DataType,
    pub seq: u8,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    BadMarker,
    BadEscape,
    TooShort,
    BadChecksum,
    BadLength,
}

fn checksum(data: &[u8]) -> u8 {
    data.iter().fold(0u8, |a, b| a.wrapping_add(*b))
}

fn escape(data: &[u8], out: &mut Vec<u8>) {
    for &b in data {
        match b {
            0x3C => out.extend([ESCAPE, 44]),
            0x3D => out.extend([ESCAPE, 45]),
            0x3E => out.extend([ESCAPE, 46]),
            _ => out.push(b),
        }
    }
}

fn unescape(data: &[u8]) -> Result<Vec<u8>, FrameError> {
    let mut out = Vec::with_capacity(data.len());
    let mut it = data.iter();
    while let Some(&b) = it.next() {
        if b == ESCAPE {
            match it.next() {
                Some(44) => out.push(0x3C),
                Some(45) => out.push(0x3D),
                Some(46) => out.push(0x3E),
                _ => return Err(FrameError::BadEscape),
            }
        } else {
            out.push(b);
        }
    }
    Ok(out)
}

/// Pack one frame (crate-private: callers outside this crate can only build
/// frames through [`crate::ReadRequest::frame`] and [`ack_for`]): `>` escape(type, seq, len32be, payload, checksum) `<`.
///
/// # Panics
/// Never in practice: a payload over `u32::MAX` bytes is not a thing the
/// device accepts (libmdr caps a packet at 2048).
#[must_use]
pub(crate) fn pack(data_type: DataType, seq: u8, payload: &[u8]) -> Vec<u8> {
    let len = u32::try_from(payload.len()).expect("payload fits in u32");
    let mut raw = Vec::with_capacity(payload.len() + 7);
    raw.push(data_type.byte());
    raw.push(seq);
    raw.extend(len.to_be_bytes());
    raw.extend(payload);
    raw.push(checksum(&raw));
    let mut out = vec![START];
    escape(&raw, &mut out);
    out.push(END);
    out
}

/// Build a frame as the **device** would send it. For the simulated buds in
/// `xmbuds-fake` only: behind the `device-sim` feature, which the daemon does
/// not enable. The host never builds arbitrary frames.
#[cfg(feature = "device-sim")]
#[must_use]
pub fn device_frame(data_type: DataType, seq: u8, payload: &[u8]) -> Vec<u8> {
    pack(data_type, seq, payload)
}

/// The ACK for a received frame with sequence number `seq`.
#[must_use]
pub fn ack_for(seq: u8) -> Vec<u8> {
    pack(DataType::Ack, 1 - (seq & 1), &[])
}

/// Unpack one complete frame (markers included).
///
/// # Errors
/// A [`FrameError`] when markers, escaping, checksum or length are wrong.
pub fn unpack(frame: &[u8]) -> Result<Frame, FrameError> {
    if frame.len() < 2 {
        return Err(FrameError::TooShort);
    }
    if frame[0] != START || frame[frame.len() - 1] != END {
        return Err(FrameError::BadMarker);
    }
    let raw = unescape(&frame[1..frame.len() - 1])?;
    // type, seq, size(4), ..., checksum
    if raw.len() < 7 {
        return Err(FrameError::TooShort);
    }
    let (body, sum) = raw.split_at(raw.len() - 1);
    if checksum(body) != sum[0] {
        return Err(FrameError::BadChecksum);
    }
    let size = u32::from_be_bytes([body[2], body[3], body[4], body[5]]) as usize;
    let payload = &body[6..];
    if payload.len() != size {
        return Err(FrameError::BadLength);
    }
    Ok(Frame {
        data_type: DataType::from_byte(body[0]),
        seq: body[1],
        payload: payload.to_vec(),
    })
}

/// Splits a byte stream into frames. Markers never appear inside a frame
/// (they are escaped), so the first `<` after a `>` ends it.
#[derive(Debug, Default)]
pub struct FrameReader {
    buf: Vec<u8>,
}

impl FrameReader {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    /// The next complete frame as raw bytes and its decode, if one is buffered.
    pub fn next_frame(&mut self) -> Option<(Vec<u8>, Result<Frame, FrameError>)> {
        let start = self.buf.iter().position(|&b| b == START)?;
        let end = start + self.buf[start..].iter().position(|&b| b == END)?;
        let raw: Vec<u8> = self.buf.drain(..=end).skip(start).collect();
        let decoded = unpack(&raw);
        Some((raw, decoded))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_with_escapes() {
        let payload = [0x3C, 0x3D, 0x3E, 0x00, 0xFF];
        let framed = pack(DataType::DataMdr, 1, &payload);
        assert_eq!(framed[0], START);
        assert_eq!(*framed.last().unwrap(), END);
        assert!(!framed[1..framed.len() - 1].contains(&START));
        let f = unpack(&framed).unwrap();
        assert_eq!(f.data_type, DataType::DataMdr);
        assert_eq!(f.seq, 1);
        assert_eq!(f.payload, payload);
    }

    #[test]
    fn known_vector_protocol_info_request() {
        // type 0x0C, seq 0, len 2, payload 00 00, checksum 0x0E
        assert_eq!(
            pack(DataType::DataMdr, 0, &[0x00, 0x00]),
            [
                0x3E, 0x0C, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x0E, 0x3C
            ]
        );
    }

    #[test]
    fn bad_checksum_is_rejected() {
        let mut f = pack(DataType::Ack, 1, &[]);
        let n = f.len();
        f[n - 2] ^= 1;
        assert_eq!(unpack(&f), Err(FrameError::BadChecksum));
    }

    #[test]
    fn ack_flips_the_sequence() {
        assert_eq!(unpack(&ack_for(0)).unwrap().seq, 1);
        assert_eq!(unpack(&ack_for(1)).unwrap().seq, 0);
    }

    #[test]
    fn reader_splits_a_stream() {
        let a = pack(DataType::DataMdr, 0, &[1, 2]);
        let b = pack(DataType::Ack, 1, &[]);
        let mut r = FrameReader::new();
        r.push(&a[..4]);
        assert!(r.next_frame().is_none());
        r.push(&a[4..]);
        r.push(&b);
        assert_eq!(r.next_frame().unwrap().1.unwrap().payload, [1, 2]);
        assert_eq!(r.next_frame().unwrap().1.unwrap().data_type, DataType::Ack);
        assert!(r.next_frame().is_none());
    }
}
