//! The MDR v2 read-only request set, plus a decoder for the replies the
//! probe cares about.
//!
//! Opcodes, inquiry types and reply layouts are ported from `libmdr`
//! (mos9527/SonyHeadphonesClient @ `40f6d29`, MIT):
//! `libmdr/include/mdr/Generated/ProtocolV2T1.hpp` and `ProtocolV2T2.hpp`
//! (`Command`, `*InquiredType`, `*Ret*` structs) and the request order in
//! `libmdr/src/HeadphonesV2.cpp` (`RequestInitV2`, `RequestSyncV2`).
//!
//! Every entry in [`READS`] is a GET; a test checks its opcodes against an
//! allow-list of GET opcodes. No SET opcode is defined in this crate.

use crate::frame::{DataType, pack};

/// MDR table: 1 is `DATA_MDR`, 2 is `DATA_MDR_NO2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Table {
    One,
    Two,
}

impl Table {
    #[must_use]
    pub fn data_type(self) -> DataType {
        match self {
            Self::One => DataType::DataMdr,
            Self::Two => DataType::DataMdrNo2,
        }
    }
}

/// One read request: a name for the log, the table and the payload bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadRequest {
    pub name: &'static str,
    pub table: Table,
    payload: [u8; 2],
}

impl ReadRequest {
    /// The request opcode (the first payload byte).
    #[must_use]
    pub fn opcode(&self) -> u8 {
        self.payload[0]
    }

    /// The wire frame for this request with sequence number `seq` (0 or 1).
    #[must_use]
    pub fn frame(&self, seq: u8) -> Vec<u8> {
        pack(self.table.data_type(), seq, &self.payload)
    }
}

const fn req(name: &'static str, table: Table, op: u8, arg: u8) -> ReadRequest {
    ReadRequest {
        name,
        table,
        payload: [op, arg],
    }
}

use Table::{One, Two};

/// The whole read list, in the order the probe sends it.
///
/// Opcodes: `0x00` `CONNECT_GET_PROTOCOL_INFO`, `0x02` `GET_CAPABILITY_INFO`,
/// `0x04` `GET_DEVICE_INFO`, `0x06` `GET_SUPPORT_FUNCTION`, `0x12` `COMMON_GET_STATUS`,
/// `0x22` `POWER_GET_STATUS`, `0x60` `NCASM_GET_CAPABILITY`, `0x66` `NCASM_GET_PARAM`, `0xE6` `AUDIO_GET_PARAM`,
/// `0xE0` `AUDIO_GET_CAPABILITY`, `0x42` `LEA_GET_STATUS`, `0xF6` `SYSTEM_GET_PARAM`, `0xFA`
/// `SYSTEM_GET_EXT_PARAM`; table 2: `0x32` `PERI_GET_STATUS`, `0x36` `PERI_GET_PARAM`,
/// `0x06` `GET_SUPPORT_FUNCTION`.
pub const READS: &[ReadRequest] = &[
    req("protocol_info", One, 0x00, 0x00),
    req("capability_info", One, 0x02, 0x00),
    req("device_info.fw_version", One, 0x04, 0x02),
    req("device_info.model_name", One, 0x04, 0x01),
    req("device_info.series_and_color", One, 0x04, 0x03),
    req("support_function.t1", One, 0x06, 0x00),
    req("support_function.t2", Two, 0x06, 0x00),
    req("power.battery", One, 0x22, 0x00),
    req("power.left_right_battery", One, 0x22, 0x01),
    req("power.cradle_battery", One, 0x22, 0x02),
    req("power.battery_with_threshold", One, 0x22, 0x08),
    req("power.lr_battery_with_threshold", One, 0x22, 0x09),
    req("power.cradle_battery_with_threshold", One, 0x22, 0x0A),
    req("common.audio_codec", One, 0x12, 0x02),
    req("ncasm.capability.mode_nc_asm_dual_na", One, 0x60, 0x19),
    req("ncasm.mode_nc_asm_dual", One, 0x66, 0x17),
    req("ncasm.mode_nc_asm_dual_na", One, 0x66, 0x19),
    req("ncasm.asm_seamless", One, 0x66, 0x22),
    req("ncasm.nc_amb_toggle", One, 0x66, 0x30),
    req("audio.connection_mode_classic_le", One, 0xE6, 0x05),
    req("audio.connection_mode_ldac", One, 0xE6, 0x02),
    req("audio.connection_mode", One, 0xE6, 0x00),
    req(
        "audio.capability.connection_mode_classic_le",
        One,
        0xE0,
        0x05,
    ),
    req("audio.upscaling", One, 0xE6, 0x01),
    req("audio.bgm_mode", One, 0xE6, 0x03),
    req("system.smart_talking_type2", One, 0xF6, 0x0C),
    req("system.smart_talking_type2.ext", One, 0xFA, 0x0C),
    req("system.playback_control_by_wearing", One, 0xF6, 0x01),
    req("lea.status.0x00", One, 0x42, 0x00),
    req("lea.status.0x02", One, 0x42, 0x02),
    req("lea.status.0x0c_classic_only_le_classic", One, 0x42, 0x0C),
    req("peripheral.status.pairing_cod", Two, 0x32, 0x02),
    req("peripheral.param.pairing_cod", Two, 0x36, 0x02),
    req("peripheral.status.pairing_classic", Two, 0x32, 0x00),
    req("peripheral.param.pairing_classic", Two, 0x36, 0x00),
    req("peripheral.param.source_switch", Two, 0x36, 0x01),
    req("peripheral.param.music_hand_over", Two, 0x36, 0x03),
];

/// Decode the replies we know into one line; `None` for anything else (the
/// probe then logs the raw bytes).
#[must_use]
pub fn describe(table: Table, p: &[u8]) -> Option<String> {
    let (&op, rest) = p.split_first()?;
    match (table, op) {
        (One, 0x01) if rest.len() >= 7 => Some(format!(
            "protocol_version={} table1_enable_disable={} table2_enable_disable={}",
            u32::from_be_bytes([rest[1], rest[2], rest[3], rest[4]]),
            rest[5],
            rest[6]
        )),
        (One, 0x05) if rest.len() >= 2 => match rest[0] {
            0x01 | 0x02 => Some(format!(
                "{}={:?}",
                if rest[0] == 1 {
                    "model_name"
                } else {
                    "fw_version"
                },
                String::from_utf8_lossy(rest.get(2..2 + usize::from(*rest.get(1)?))?)
            )),
            0x03 => Some(format!(
                "series={:#04x} color={:#04x}",
                rest[1],
                rest.get(2)?
            )),
            _ => None,
        },
        (One | Two, 0x07) => support_functions(rest),
        (Two, 0x37) if rest.first() == Some(&0x00) || rest.first() == Some(&0x02) => {
            Some(pairing_list(rest[0] == 0x02, &rest[1..]))
        }
        (One, 0x43) if rest.len() >= 2 => Some(format!(
            "lea_status type={:#04x} values={:02x?}",
            rest[0],
            &rest[1..]
        )),
        (One, 0x23) => Some(match rest {
            [0x00, lvl, chg, ..] => format!("battery={lvl}% charging={chg}"),
            [0x01, l, lc, r, rc, ..] => format!("left={l}% (chg {lc}) right={r}% (chg {rc})"),
            [0x02, lvl, chg, ..] => format!("case={lvl}% (chg {chg})"),
            _ => return None,
        }),
        (One, 0x13) => match rest {
            [0x02, codec, ..] => Some(format!("codec={}", codec_name(*codec))),
            _ => None,
        },
        (One, 0x61) if rest.len() >= 2 => {
            // NcAsmRetCapability*AsmSeamless: [type, count, (mode, min, max, step)*]
            let n = usize::from(rest[1]);
            let sets: Vec<String> = rest
                .get(2..2 + 4 * n)?
                .chunks(4)
                .map(|c| {
                    format!(
                        "ambient_mode={} level {}..={} step {}",
                        c[0], c[1], c[2], c[3]
                    )
                })
                .collect();
            Some(format!(
                "ncasm_capability type={:#04x} {}",
                rest[0],
                sets.join("; ")
            ))
        }
        (One, 0x67) if rest.first() == Some(&0x19) && rest.len() >= 8 => Some(listening_mode(rest)),
        (One, 0x67) if rest.len() >= 3 => Some(format!(
            "ncasm type={:#04x} change_status={} effect={} fields={:02x?}",
            rest[0],
            rest[1],
            rest[2],
            &rest[3..]
        )),
        (One, 0xE1) if rest.first() == Some(&0x05) => connection_mode_capability(rest),
        (One, 0xE7) if rest.len() >= 2 => Some(format!(
            "audio_param type={:#04x} value={:02x?} (0=sound quality, 1=connection quality)",
            rest[0],
            &rest[1..]
        )),
        (One, 0xF7) if rest.first() == Some(&0x0C) && rest.len() >= 3 => Some(format!(
            "speak_to_chat={} preview={} (OnOffSettingValue: 0=on, 1=off)",
            on_off(rest[1]),
            on_off(rest[2])
        )),
        (One, 0xF7) if rest.len() >= 2 => Some(format!(
            "system_param type={:#04x} values={:02x?}",
            rest[0],
            &rest[1..]
        )),
        _ => None,
    }
}

/// `NcAsmRetParamModeNcDualModeSwitchAsmSeamlessNa` (type 0x19): change
/// status, total effect (on/off), mode (0 NC, 1 ambient), ambient sound mode
/// (0 normal, 1 voice), ambient level, auto ambient (on/off), noise-adaptive
/// sensitivity.
fn listening_mode(r: &[u8]) -> String {
    let mode = match (r[2], r[3]) {
        (0, _) => "Off".to_string(),
        (_, 0) => "Noise Canceling".to_string(),
        (_, 1) if r[6] == 1 => "Ambient Sound (Auto)".to_string(),
        (_, 1) => format!("Ambient Sound (level {})", r[5]),
        (_, m) => format!("unknown mode {m}"),
    };
    format!(
        "listening_mode={mode} [change_status={} effect={} nc_asm_mode={} voice={} level={} auto={} sensitivity={}]",
        r[1], r[2], r[3], r[4], r[5], r[6], r[7]
    )
}

/// Paired-device list (`PeripheralRetParamPairingDeviceManagement*`): count,
/// then per device a 17-char MAC, a connected-status byte, a 3-byte class of
/// device (only for the `with class of device` form), and a length-prefixed
/// name; the last byte is the playback device's status value.
fn pairing_list(with_cod: bool, b: &[u8]) -> String {
    let Some((&count, mut rest)) = b.split_first() else {
        return "pairing_list: empty".into();
    };
    let mut out = Vec::new();
    for _ in 0..count {
        let need = 17 + 1 + if with_cod { 3 } else { 0 } + 1;
        if rest.len() < need {
            return format!("pairing_list: truncated after {} entries", out.len());
        }
        let mac = String::from_utf8_lossy(&rest[..17]).into_owned();
        let status = rest[17];
        let skip = 18 + if with_cod { 3 } else { 0 };
        let len = usize::from(rest[skip]);
        let Some(name) = rest.get(skip + 1..skip + 1 + len) else {
            return format!("pairing_list: truncated after {} entries", out.len());
        };
        out.push(format!(
            "{mac} status={status} {:?}",
            String::from_utf8_lossy(name)
        ));
        rest = &rest[skip + 1 + len..];
    }
    format!(
        "pairing_list({count}) playback_status={:?}: {}",
        rest.first(),
        out.join("; ")
    )
}

/// `ConnectRetSupportFunction`: [type, count, (function, priority)*].
fn support_functions(rest: &[u8]) -> Option<String> {
    let n = usize::from(*rest.get(1)?);
    let pairs: Vec<String> = rest
        .get(2..2 + 2 * n)?
        .chunks(2)
        .map(|c| format!("{:02X}:{}", c[0], c[1]))
        .collect();
    Some(format!(
        "support_functions({n}) fn:priority = {}",
        pairs.join(" ")
    ))
}

/// `AudioRetCapabilityConnectionModeClassicAudioLeAudio`: [type, count,
/// `PriorMode`*, ...].
fn connection_mode_capability(rest: &[u8]) -> Option<String> {
    let n = usize::from(*rest.get(1)?);
    let modes: Vec<&str> = rest
        .get(2..2 + n)?
        .iter()
        .map(|m| match m {
            0 => "sound_quality",
            1 => "connection_quality",
            2 => "low_latency_beta",
            _ => "unknown",
        })
        .collect();
    Some(format!("connection_mode_capability prior_modes={modes:?}"))
}

fn on_off(b: u8) -> &'static str {
    match b {
        0 => "on",
        1 => "off",
        _ => "unknown",
    }
}

fn codec_name(b: u8) -> String {
    match b {
        0x00 => "unsettled".into(),
        0x01 => "SBC".into(),
        0x02 => "AAC".into(),
        0x10 => "LDAC".into(),
        0x20 => "aptX".into(),
        0x21 => "aptX HD".into(),
        0x30 => "LC3".into(),
        0xFF => "other".into(),
        n => format!("unknown({n:#04x})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every read list entry must use an opcode from this allow-list of GETs
    /// (libmdr names them `*_GET_*`), so a typo cannot slip a SET in.
    #[test]
    fn no_set_opcode_in_reads() {
        const ALLOWED: &[u8] = &[
            0x00, 0x02, 0x04, 0x06, 0x12, 0x22, 0x32, 0x36, 0x42, 0x60, 0x66, 0xE0, 0xE6, 0xF6,
            0xFA,
        ];
        for r in READS {
            assert!(
                ALLOWED.contains(&r.payload[0]),
                "{} uses {:#04x}",
                r.name,
                r.payload[0]
            );
        }
    }

    #[test]
    fn frame_matches_known_vector() {
        assert_eq!(
            READS[0].frame(0),
            [
                0x3E, 0x0C, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x0E, 0x3C
            ]
        );
    }

    #[test]
    fn decodes_battery_and_codec() {
        assert_eq!(
            describe(One, &[0x23, 0x01, 80, 0, 81, 1]).unwrap(),
            "left=80% (chg 0) right=81% (chg 1)"
        );
        assert_eq!(describe(One, &[0x13, 0x02, 0x30]).unwrap(), "codec=LC3");
        assert!(
            describe(One, &[0x67, 0x19, 0x01, 0x01, 0x01, 0x00, 0x14, 0x00, 0x00])
                .unwrap()
                .starts_with("listening_mode=Ambient Sound (level 20)")
        );
        assert!(
            describe(One, &[0x67, 0x19, 0x01, 0x00, 0x00, 0x00, 0x14, 0x01, 0x00])
                .unwrap()
                .starts_with("listening_mode=Off")
        );
        assert_eq!(
            describe(One, &[0x61, 0x19, 0x01, 0x00, 0x01, 0x14, 0x01]).unwrap(),
            "ncasm_capability type=0x19 ambient_mode=0 level 1..=20 step 1"
        );
    }
}
