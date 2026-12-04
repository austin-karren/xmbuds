//! `xmbuds-probe`: read-only MDR probe of a connected Sony earbud (m1 spike).
//!
//! Opens the MDR RFCOMM channel (found by an SDP lookup of the MDR v2 service
//! UUID) and sends only the GET requests in `xmbuds_proto::READS`. Every frame
//! sent and received is printed in hex. The frames come from `ReadRequest::frame` and `ack_for` only; the proto crate's
//! packer is private and a test checks `READS` against a GET-opcode allow-list.
//!
//! Service UUID and request order are from `libmdr` (mos9527/SonyHeadphonesClient
//! @ `40f6d29`, MIT): `libmdr/include/mdr-c/Base.h` (`MDR_SERVICE_UUID_V2`) and
//! `libmdr/src/HeadphonesV2.cpp`. See `NOTICE.md`.
//!
//! Usage: `xmbuds-probe <MAC> [--hold <seconds>]`. `--hold` keeps the channel
//! open and logs notifications, for the Android-app coexistence check.

use std::time::Duration;

use bluer::{
    Address, AddressType,
    l2cap::{SeqPacket, SocketAddr as L2Addr},
    rfcomm::{SocketAddr as RfAddr, Stream},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    time::{Instant, timeout},
};
use xmbuds_proto::{DataType, FrameReader, READS, ack_for, describe};

/// `MDR_SERVICE_UUID_V2`, big-endian bytes.
const MDR_V2_UUID: [u8; 16] = [
    0x95, 0x6C, 0x7B, 0x26, 0xD4, 0x9A, 0x4B, 0xA8, 0xB0, 0x3F, 0xB1, 0x7D, 0x39, 0x3C, 0xB6, 0xE2,
];

fn hex(b: &[u8]) -> String {
    b.iter()
        .map(|x| format!("{x:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// SDP `ServiceSearchAttributeRequest` for the MDR UUID, then the RFCOMM channel
/// from the `ProtocolDescriptorList` (`19 00 03 08 <ch>`). Read-only.
async fn find_channel(addr: Address) -> Result<u8, Box<dyn std::error::Error>> {
    let sock = SeqPacket::connect(L2Addr::new(addr, AddressType::BrEdr, 1)).await?;
    let mut params = vec![0x35, 0x11, 0x1C];
    params.extend(MDR_V2_UUID);
    params.extend([0xFF, 0xFF, 0x35, 0x05, 0x0A, 0x00, 0x00, 0xFF, 0xFF, 0x00]);
    let mut pdu = vec![0x06, 0x00, 0x01];
    pdu.extend(u16::try_from(params.len())?.to_be_bytes());
    pdu.extend(params);
    println!("SDP TX {}", hex(&pdu));
    sock.send(&pdu).await?;
    let mut buf = [0u8; 4096];
    let n = timeout(Duration::from_secs(5), sock.recv(&mut buf)).await??;
    let rsp = &buf[..n];
    println!("SDP RX {}", hex(rsp));
    let pos = rsp
        .windows(4)
        .position(|w| w == [0x19, 0x00, 0x03, 0x08])
        .ok_or("no RFCOMM descriptor in SDP reply")?;
    Ok(rsp[pos + 4])
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mac: Address = args
        .next()
        .ok_or("usage: xmbuds-probe <MAC> [--hold <s>]")?
        .parse()?;
    let mut hold = 0u64;
    while let Some(a) = args.next() {
        if a == "--hold" {
            hold = args.next().ok_or("--hold needs seconds")?.parse()?;
        }
    }

    let channel = find_channel(mac).await?;
    println!("rfcomm channel {channel}");
    let mut stream = Stream::connect(RfAddr::new(mac, channel)).await?;
    println!("connected");

    let mut reader = FrameReader::new();
    let mut seq = 0u8;
    for r in READS {
        let tx = r.frame(seq);
        println!("TX {:<40} {}", r.name, hex(&tx));
        stream.write_all(&tx).await?;
        // The reply to a GET is the same group with opcode + 1; anything
        // else is unsolicited (the buds push state on connect) and is logged
        // as such. Wait up to 1.5 s for both the ACK and the reply.
        let want = r.opcode() + 1;
        let deadline = Instant::now() + Duration::from_millis(1500);
        let mut got_ack = false;
        let mut got_reply = false;
        while Instant::now() < deadline && !(got_ack && got_reply) {
            let mut buf = [0u8; 2048];
            let Ok(Ok(n)) = timeout(deadline - Instant::now(), stream.read(&mut buf)).await else {
                break;
            };
            if n == 0 {
                println!("peer closed");
                return Ok(());
            }
            reader.push(&buf[..n]);
            while let Some((raw, decoded)) = reader.next_frame() {
                match decoded {
                    Ok(f) if f.data_type == DataType::Ack => {
                        println!("RX ack seq={}", f.seq);
                        got_ack = true;
                    }
                    Ok(f) => {
                        // Data frames are ACKed, as the app does.
                        stream.write_all(&ack_for(f.seq)).await?;
                        let table = if f.data_type == DataType::DataMdrNo2 {
                            xmbuds_proto::Table::Two
                        } else {
                            xmbuds_proto::Table::One
                        };
                        let mine = table == r.table && f.payload.first() == Some(&want);
                        let text = describe(table, &f.payload).unwrap_or_default();
                        println!(
                            "RX {} {:?} seq={} payload={} {}",
                            if mine { "reply" } else { "unsolicited" },
                            f.data_type,
                            f.seq,
                            hex(&f.payload),
                            text
                        );
                        got_reply |= mine;
                    }
                    Err(e) => println!("RX bad frame {e:?}: {}", hex(&raw)),
                }
            }
        }
        if got_ack {
            seq = 1 - seq;
        } else {
            println!("  (no ack for {})", r.name);
        }
        if !got_reply {
            println!("  (no reply for {})", r.name);
        }
    }

    if hold > 0 {
        hold_channel(&mut stream, &mut reader, hold).await?;
    }
    Ok(())
}

/// Keep the channel open for `secs`, ACK and log every frame the buds push.
async fn hold_channel(
    stream: &mut Stream,
    reader: &mut FrameReader,
    secs: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("holding the channel for {secs}s, logging frames");
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end {
        let mut buf = [0u8; 2048];
        match timeout(end - Instant::now(), stream.read(&mut buf)).await {
            Ok(Ok(0)) => {
                println!("peer closed");
                break;
            }
            Ok(Ok(n)) => {
                reader.push(&buf[..n]);
                while let Some((raw, decoded)) = reader.next_frame() {
                    if let Ok(f) = &decoded
                        && f.data_type != DataType::Ack
                    {
                        stream.write_all(&ack_for(f.seq)).await?;
                    }
                    println!("RX {}", hex(&raw));
                }
            }
            Ok(Err(e)) => {
                println!("read error: {e}");
                break;
            }
            Err(_) => break,
        }
    }
    Ok(())
}
