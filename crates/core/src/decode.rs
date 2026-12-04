//! Typed readings from MDR reply payloads.
//!
//! Layouts are from `libmdr` (mos9527/SonyHeadphonesClient @ `40f6d29`, MIT),
//! `libmdr/include/mdr/Generated/ProtocolV2T1.hpp` (`*Ret*` structs), as
//! confirmed against the WF-1000XM6 in `knowledge/xm6-mdr-reads.md`. Each
//! reply payload is `[reply opcode, inquired type, ...]`.

use xmbuds_proto::Table;

use crate::status::{AmbientLevel, ConnectionMode, ListeningMode};

/// Everything read from the buds so far. `None` means not read (or not
/// answered, which is how the buds say "not supported").
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Readings {
    pub model: Option<String>,
    pub firmware: Option<String>,
    /// Left, right: (level, charging).
    pub left: Option<(u8, bool)>,
    pub right: Option<(u8, bool)>,
    pub case: Option<(u8, bool)>,
    pub codec: Option<u8>,
    pub listening_mode: Option<ListeningMode>,
    pub ambient_level: Option<AmbientLevel>,
    /// The ambient level range from the NC/ASM capability reply.
    pub ambient_range: Option<(u8, u8)>,
    pub speak_to_chat: Option<bool>,
    pub connection_mode: Option<ConnectionMode>,
    pub connection_modes: Vec<ConnectionMode>,
}

impl Readings {
    /// Fold one reply into the readings.
    pub fn apply(&mut self, table: Table, p: &[u8]) {
        if table != Table::One {
            return;
        }
        let Some((&op, rest)) = p.split_first() else {
            return;
        };
        match (op, rest) {
            // DEVICE_RET_DEVICE_INFO: [type, len, text...]; 1 model, 2 firmware.
            (0x05, [kind @ (1 | 2), len, text @ ..]) => {
                if let Some(t) = text.get(..usize::from(*len)) {
                    let s = String::from_utf8_lossy(t).into_owned();
                    if *kind == 1 {
                        self.model = Some(s);
                    } else {
                        self.firmware = Some(s);
                    }
                }
            }
            // POWER_RET_STATUS: [1, left, left_chg, right, right_chg], [2, case, case_chg].
            (0x23, [0x01, l, lc, r, rc, ..]) => {
                self.left = Some((*l, *lc == 1));
                self.right = Some((*r, *rc == 1));
            }
            (0x23, [0x02, c, cc, ..]) => self.case = Some((*c, *cc == 1)),
            // COMMON_RET_STATUS audio codec: [2, codec].
            (0x13, [0x02, codec, ..]) => self.codec = Some(*codec),
            // NCASM_RET_CAPABILITY type 0x19: [0x19, count, (mode, min, max, step)*].
            // Mode 0 is plain Ambient Sound; mode 1 is the voice variant.
            (0x61, [0x19, n, sets @ ..]) => {
                let sets = sets.get(..4 * usize::from(*n)).unwrap_or_default();
                self.ambient_range = sets
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .find(|c| c[0] == 0)
                    .map(|c| (c[1], c[2]));
            }
            // NCASM_RET_PARAM type 0x19 (the XM6's): [0x19, change, effect, mode,
            // voice, level, auto, sensitivity].
            (0x67, [0x19, _change, effect, mode, _voice, level, auto, ..]) => {
                self.listening_mode = match (effect, mode) {
                    (0, _) => Some(ListeningMode::Off),
                    (_, 0) => Some(ListeningMode::NoiseCanceling),
                    (_, 1) => Some(ListeningMode::Ambient),
                    _ => None,
                };
                self.ambient_level = if *auto == 1 {
                    Some(AmbientLevel::Auto)
                } else if (1..=20).contains(level) {
                    Some(AmbientLevel::Level(*level))
                } else {
                    None
                };
            }
            // AUDIO_RET_PARAM connection mode: [0x05, value].
            (0xE7, [0x05, v, ..]) => self.connection_mode = Some(ConnectionMode::from_byte(*v)),
            // AUDIO_RET_CAPABILITY connection mode: [0x05, count, modes...].
            (0xE1, [0x05, n, modes @ ..]) => {
                if let Some(m) = modes.get(..usize::from(*n)) {
                    self.connection_modes =
                        m.iter().map(|b| ConnectionMode::from_byte(*b)).collect();
                }
            }
            // SYSTEM_RET_PARAM smart talking (Speak-to-Chat) type 0x0C:
            // [0x0C, on_off, preview_on_off]; 0 is on, 1 is off (OnOffSettingValue).
            (0xF7, [0x0C, v, ..]) if *v <= 1 => self.speak_to_chat = Some(*v == 0),
            _ => {}
        }
    }
}
