//! The real transport: SDP lookup of the MDR channel, then RFCOMM.
//!
//! Ported from this repo's own `xmbuds-probe` (m1), whose service UUID and SDP
//! request come from `libmdr` (mos9527/SonyHeadphonesClient @ `40f6d29`, MIT):
//! `libmdr/include/mdr-c/Base.h` (`MDR_SERVICE_UUID_V2`) and
//! `libmdr-bt/src/Linux/ConnectionLinux.cpp` (SDP lookup, idea only).
//!
//! Nothing in the tests opens this. No code path here writes `BlueZ` config,
//! pairs, or selects a profile; it asks `BlueZ` which paired device is connected
//! and opens one RFCOMM socket to it.

use std::io;
use std::time::Duration;

use bluer::{
    Address, AddressType,
    l2cap::{SeqPacket, SocketAddr as L2Addr},
    rfcomm::{SocketAddr as RfAddr, Stream},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    time::timeout,
};

use crate::transport::{OpenError, Transport};

/// `MDR_SERVICE_UUID_V2`, big-endian bytes.
pub const MDR_V2_UUID: [u8; 16] = [
    0x95, 0x6C, 0x7B, 0x26, 0xD4, 0x9A, 0x4B, 0xA8, 0xB0, 0x3F, 0xB1, 0x7D, 0x39, 0x3C, 0xB6, 0xE2,
];

/// The MDR service UUID as `BlueZ` prints it.
pub const MDR_V2_UUID_STR: &str = "956c7b26-d49a-4ba8-b03f-b17d393cb6e2";

/// Linux `EBUSY`: a second RFCOMM client on a channel already held.
const EBUSY: i32 = 16;

/// SDP `ServiceSearchAttributeRequest` for the MDR UUID, then the RFCOMM
/// channel from the `ProtocolDescriptorList` (`19 00 03 08 <ch>`). Read-only.
///
/// # Errors
/// If the SDP exchange fails or the reply has no RFCOMM descriptor.
pub async fn find_channel(
    addr: Address,
    log: &mut impl FnMut(&str),
) -> Result<u8, Box<dyn std::error::Error + Send + Sync>> {
    let sock = SeqPacket::connect(L2Addr::new(addr, AddressType::BrEdr, 1)).await?;
    let mut params = vec![0x35, 0x11, 0x1C];
    params.extend(MDR_V2_UUID);
    params.extend([0xFF, 0xFF, 0x35, 0x05, 0x0A, 0x00, 0x00, 0xFF, 0xFF, 0x00]);
    let mut pdu = vec![0x06, 0x00, 0x01];
    pdu.extend(u16::try_from(params.len())?.to_be_bytes());
    pdu.extend(params);
    log(&format!("SDP TX {}", hex(&pdu)));
    sock.send(&pdu).await?;
    let mut buf = [0u8; 4096];
    let n = timeout(Duration::from_secs(5), sock.recv(&mut buf)).await??;
    let rsp = &buf[..n];
    log(&format!("SDP RX {}", hex(rsp)));
    let pos = rsp
        .windows(4)
        .position(|w| w == [0x19, 0x00, 0x03, 0x08])
        .ok_or("no RFCOMM descriptor in SDP reply")?;
    Ok(rsp[pos + 4])
}

#[must_use]
pub fn hex(b: &[u8]) -> String {
    b.iter()
        .map(|x| format!("{x:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// RFCOMM to one device: the given address, or the first paired device that
/// `BlueZ` lists as connected and offering the MDR service.
pub struct RfcommTransport {
    target: Option<Address>,
    stream: Option<Stream>,
}

impl RfcommTransport {
    #[must_use]
    pub fn new(target: Option<Address>) -> Self {
        Self {
            target,
            stream: None,
        }
    }

    async fn discover() -> Result<Address, io::Error> {
        let other = |e: bluer::Error| io::Error::other(e.to_string());
        let session = bluer::Session::new().await.map_err(other)?;
        let adapter = session.default_adapter().await.map_err(other)?;
        for addr in adapter.device_addresses().await.map_err(other)? {
            let dev = adapter.device(addr).map_err(other)?;
            if !dev.is_connected().await.map_err(other)? {
                continue;
            }
            let uuids = dev.uuids().await.map_err(other)?.unwrap_or_default();
            if uuids.iter().any(|u| u.to_string() == MDR_V2_UUID_STR) {
                return Ok(addr);
            }
        }
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            "no connected device offers the MDR service",
        ))
    }
}

impl Transport for RfcommTransport {
    async fn open(&mut self) -> Result<(), OpenError> {
        let addr = match self.target {
            Some(a) => a,
            None => Self::discover().await.map_err(OpenError::Other)?,
        };
        let channel = find_channel(addr, &mut |_| {})
            .await
            .map_err(|e| OpenError::Other(io::Error::other(e.to_string())))?;
        match Stream::connect(RfAddr::new(addr, channel)).await {
            Ok(s) => {
                self.stream = Some(s);
                Ok(())
            }
            Err(e) if e.raw_os_error() == Some(EBUSY) => Err(OpenError::Busy),
            Err(e) => Err(OpenError::Other(e)),
        }
    }

    async fn send(&mut self, bytes: &[u8]) -> io::Result<()> {
        let s = self.stream.as_mut().ok_or(io::ErrorKind::NotConnected)?;
        s.write_all(bytes).await
    }

    async fn recv(&mut self) -> io::Result<Vec<u8>> {
        let s = self.stream.as_mut().ok_or(io::ErrorKind::NotConnected)?;
        let mut buf = [0u8; 2048];
        let n = s.read(&mut buf).await?;
        Ok(buf[..n].to_vec())
    }

    async fn close(&mut self) {
        self.stream = None;
    }
}
