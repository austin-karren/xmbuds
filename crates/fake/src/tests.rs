use super::*;
use xmbuds_proto::{READS, Table, unpack};

#[test]
fn embedded_log_is_the_knowledge_log() {
    let knowledge = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../knowledge/xm6-mdr-reads.log"
    ))
    .unwrap();
    assert_eq!(RECORDED_LOG, knowledge);
}

/// Parse a frame list into `(is_ack, table_two, payload)`.
fn decode(frames: &[Vec<u8>]) -> Vec<(bool, bool, Vec<u8>)> {
    frames
        .iter()
        .map(|b| {
            let f = unpack(b).unwrap();
            (
                f.data_type == DataType::Ack,
                f.data_type == DataType::DataMdrNo2,
                f.payload,
            )
        })
        .collect()
}

#[test]
fn every_read_is_acked_and_the_known_ones_answer() {
    let mut buds = FakeBuds::xm6();
    let mut seq = 0;
    let mut answered = Vec::new();
    for r in READS {
        let out = decode(&buds.handle(&r.frame(seq)));
        seq = 1 - seq;
        assert!(out[0].0, "{}: first frame is an ACK", r.name);
        if let Some((_, _, p)) = out.get(1) {
            assert_eq!(p[0], r.opcode() + 1, "{}: reply opcode", r.name);
            answered.push(r.name);
        }
    }
    // The buds ACKed these without a reply in the recorded run.
    for silent in [
        "power.battery_with_threshold",
        "ncasm.asm_seamless",
        "audio.bgm_mode",
    ] {
        assert!(!answered.contains(&silent), "{silent} must stay silent");
    }
    for known in [
        "device_info.model_name",
        "power.left_right_battery",
        "power.cradle_battery",
        "common.audio_codec",
        "ncasm.mode_nc_asm_dual_na",
        "audio.connection_mode_classic_le",
        "system.smart_talking_type2",
    ] {
        assert!(answered.contains(&known), "{known} must answer");
    }
}

#[test]
fn replies_match_the_recorded_bytes() {
    let mut buds = FakeBuds::xm6();
    let req = READS
        .iter()
        .find(|r| r.name == "common.audio_codec")
        .unwrap();
    let out = decode(&buds.handle(&req.frame(0)));
    assert_eq!(out[1].2, [0x13, 0x02, 0x02]);
    let req = READS
        .iter()
        .find(|r| r.name == "ncasm.mode_nc_asm_dual_na")
        .unwrap();
    let out = decode(&buds.handle(&req.frame(1)));
    assert_eq!(
        out[1].2,
        [0x67, 0x19, 0x01, 0x01, 0x01, 0x00, 0x14, 0x01, 0x00]
    );
    assert_eq!(req.table, Table::One);
}

#[test]
fn set_reply_changes_what_the_buds_say() {
    let mut buds = FakeBuds::xm6();
    buds.set_reply(false, [0x12, 0x02], &[0x13, 0x02, 0x30]);
    let req = READS
        .iter()
        .find(|r| r.name == "common.audio_codec")
        .unwrap();
    assert_eq!(decode(&buds.handle(&req.frame(0)))[1].2, [0x13, 0x02, 0x30]);
    buds.clear_reply(false, [0x12, 0x02]);
    assert_eq!(buds.handle(&req.frame(1)).len(), 1);
}

#[test]
fn host_acks_get_no_answer() {
    let mut buds = FakeBuds::xm6();
    assert_eq!(buds.handle(&ack_for(0)), Vec::<Vec<u8>>::new());
}

#[test]
fn unsolicited_frames_decode() {
    let mut buds = FakeBuds::xm6();
    let f = buds.unsolicited(false, &[0x67, 0x19, 1, 1, 0, 0, 0, 0, 0]);
    assert_eq!(unpack(&f).unwrap().payload[0], 0x67);
}
