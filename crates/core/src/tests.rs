use super::*;
use xmbuds_fake::FakeBuds;
use xmbuds_proto::{DataType, FrameReader, READS, Table, ack_for, unpack};

/// Run every read against the fake and feed the replies to a device machine,
/// as the daemon does.
fn synced_device(buds: &mut FakeBuds) -> Device {
    let mut dev = Device::new();
    dev.on_link(LinkEvent::Opened);
    let mut seq = 0;
    for r in READS {
        let mut reader = FrameReader::new();
        for out in buds.handle(&r.frame(seq)) {
            reader.push(&out);
        }
        seq = 1 - seq;
        while let Some((_, Ok(f))) = reader.next_frame() {
            if f.data_type == DataType::Ack {
                continue;
            }
            let t = if f.data_type == DataType::DataMdrNo2 {
                Table::Two
            } else {
                Table::One
            };
            dev.on_frame(t, &f.payload);
        }
    }
    dev.on_link(LinkEvent::Synced);
    dev
}

#[test]
fn recorded_buds_give_the_connected_example() {
    let dev = synced_device(&mut FakeBuds::xm6());
    let s = dev.status();
    assert!(s.connected);
    assert_eq!(s.model.as_deref(), Some("WF-1000XM6"));
    assert_eq!(s.firmware.as_deref(), Some("2.0.5"));
    assert_eq!(s.listening_mode, Some(ListeningMode::Ambient));
    assert_eq!(s.ambient_level, Some(AmbientLevel::Auto));
    assert_eq!(s.speak_to_chat, Some(false));
    assert_eq!(s.battery.left.level, 85);
    assert_eq!(s.battery.right.level, 84);
    assert_eq!(s.battery.case.level, 48);
    assert_eq!(s.in_use_by_other, Some(false));
    let c = s.connection.unwrap();
    assert_eq!(
        (c.codec.as_str(), c.mode),
        ("AAC", ConnectionMode::ConnectionQuality)
    );
    assert_eq!(s.capabilities.ambient_level, Some((1, 20)));
    assert_eq!(s.capabilities.connection_modes.len(), 3);
}

/// The JSON lines in `docs/status-json.md` are the contract: the code must
/// produce exactly them.
fn doc_examples() -> Vec<String> {
    let doc = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/status-json.md"
    ))
    .unwrap();
    doc.lines()
        .filter(|l| l.starts_with("{\"ambient_level\""))
        .map(str::to_string)
        .collect()
}

#[test]
fn connected_status_matches_the_documented_example() {
    let line = synced_device(&mut FakeBuds::xm6()).status().to_line();
    assert_eq!(line, doc_examples()[0]);
}

#[test]
fn disconnected_status_matches_the_documented_example() {
    assert_eq!(Device::new().status().to_line(), doc_examples()[1]);
}

#[test]
fn closing_the_link_forgets_every_reading() {
    let mut dev = synced_device(&mut FakeBuds::xm6());
    dev.on_link(LinkEvent::Closed);
    assert_eq!(dev.status(), Device::new().status());
}

#[test]
fn busy_link_is_in_use_by_other_and_not_connected() {
    let mut dev = Device::new();
    dev.on_link(LinkEvent::Busy);
    let s = dev.status();
    assert!(!s.connected);
    assert_eq!(s.in_use_by_other, Some(true));
    assert_eq!(s.model, None);
    let mut expected = Device::new().status();
    expected.in_use_by_other = Some(true);
    assert_eq!(s, expected);
}

#[test]
fn opening_link_is_not_connected_until_synced() {
    let mut dev = Device::new();
    dev.on_link(LinkEvent::Opened);
    assert!(!dev.status().connected);
    assert_eq!(dev.status().in_use_by_other, Some(false));
}

#[test]
fn all_three_listening_modes_decode() {
    for (effect, mode, auto, level, want) in [
        (0u8, 0u8, 0u8, 5u8, ListeningMode::Off),
        (1, 0, 0, 5, ListeningMode::NoiseCanceling),
        (1, 1, 0, 7, ListeningMode::Ambient),
    ] {
        let mut dev = Device::new();
        dev.on_frame(
            Table::One,
            &[0x67, 0x19, 1, effect, mode, 0, level, auto, 0],
        );
        assert_eq!(dev.status().listening_mode, Some(want));
    }
}

#[test]
fn ambient_level_is_auto_or_one_to_twenty() {
    let mut dev = Device::new();
    dev.on_frame(Table::One, &[0x67, 0x19, 1, 1, 1, 0, 7, 0, 0]);
    assert_eq!(dev.status().ambient_level, Some(AmbientLevel::Level(7)));
    dev.on_frame(Table::One, &[0x67, 0x19, 1, 1, 1, 0, 7, 1, 0]);
    assert_eq!(dev.status().ambient_level, Some(AmbientLevel::Auto));
    // Out of range and not auto: unknown, never a made-up level.
    dev.on_frame(Table::One, &[0x67, 0x19, 1, 1, 1, 0, 99, 0, 0]);
    assert_eq!(dev.status().ambient_level, None);
}

#[test]
fn speak_to_chat_zero_is_on() {
    let mut dev = Device::new();
    dev.on_frame(Table::One, &[0xF7, 0x0C, 0, 0]);
    assert_eq!(dev.status().speak_to_chat, Some(true));
    dev.on_frame(Table::One, &[0xF7, 0x0C, 1, 1]);
    assert_eq!(dev.status().speak_to_chat, Some(false));
    // A value outside the enum leaves it as it was.
    dev.on_frame(Table::One, &[0xF7, 0x0C, 9, 9]);
    assert_eq!(dev.status().speak_to_chat, Some(false));
}

#[test]
fn le_audio_codec_reads_lc3() {
    let mut dev = Device::new();
    dev.on_frame(Table::One, &[0x13, 0x02, 0x30]);
    assert_eq!(dev.status().connection.unwrap().codec, "LC3");
}

#[test]
fn a_control_is_listed_only_when_the_buds_answered() {
    let mut buds = FakeBuds::xm6();
    buds.clear_reply(false, [0xF6, 0x0C]);
    buds.clear_reply(false, [0x22, 0x02]);
    let s = synced_device(&mut buds).status();
    assert!(!s.capabilities.speak_to_chat);
    assert_eq!(s.speak_to_chat, None);
    assert!(!s.capabilities.battery_case);
    assert!(!s.battery.case.available);
    assert!(s.capabilities.listening_mode);
}

#[test]
fn truncated_and_unknown_frames_are_ignored() {
    let mut dev = Device::new();
    for p in [
        &[][..],
        &[0x67][..],
        &[0x67, 0x19, 1][..],
        &[0x23, 0x01, 5][..],
        &[0xE1, 0x05, 9, 1][..],
        &[0xEE, 1, 2][..],
    ] {
        dev.on_frame(Table::One, p);
    }
    assert_eq!(dev.status(), Device::new().status());
}

#[test]
fn table_two_frames_do_not_change_the_status() {
    let mut dev = Device::new();
    dev.on_frame(Table::Two, &[0x23, 0x00, 50, 0]);
    assert_eq!(dev.status(), Device::new().status());
}

#[test]
fn unused_helpers_stay_wired() {
    // `ack_for` and `unpack` are what the daemon uses with this crate.
    assert_eq!(unpack(&ack_for(0)).unwrap().seq, 1);
}

#[test]
fn equal_states_compare_equal_so_the_daemon_can_drop_them() {
    let a = synced_device(&mut FakeBuds::xm6()).status();
    let b = synced_device(&mut FakeBuds::xm6()).status();
    assert_eq!(a, b);
    assert_eq!(a.to_line(), b.to_line());
}
