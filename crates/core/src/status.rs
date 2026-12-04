//! The status object published to `status.json` (`docs/status-json.md`).
//!
//! Shape after `crates/core/src/status.rs` in superultrainc/pods @ `661ebdd`
//! (MIT): one value renders to one line of sorted-key JSON, `schema_version`
//! first-class. The fields are ours.

use serde_json::{Value, json};

use crate::decode::Readings;

/// ADR-0003's three listening modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListeningMode {
    NoiseCanceling,
    Ambient,
    Off,
}

impl ListeningMode {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoiseCanceling => "noise_canceling",
            Self::Ambient => "ambient",
            Self::Off => "off",
        }
    }
}

/// The Ambient Sound setting: Auto, or a level 1 to 20.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmbientLevel {
    Auto,
    Level(u8),
}

/// The buds' Bluetooth connection priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionMode {
    SoundQuality,
    ConnectionQuality,
    LowLatencyBeta,
    Unknown,
}

impl ConnectionMode {
    #[must_use]
    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::SoundQuality,
            1 => Self::ConnectionQuality,
            2 => Self::LowLatencyBeta,
            _ => Self::Unknown,
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SoundQuality => "sound_quality",
            Self::ConnectionQuality => "connection_quality",
            Self::LowLatencyBeta => "low_latency_beta",
            Self::Unknown => "unknown",
        }
    }
}

/// One battery member. `available: false` means unknown, not empty.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BatteryCell {
    pub available: bool,
    pub charging: bool,
    pub level: u8,
}

impl BatteryCell {
    fn from_reading(r: Option<(u8, bool)>) -> Self {
        r.map_or_else(Self::default, |(level, charging)| Self {
            available: true,
            charging,
            level: level.min(100),
        })
    }

    fn json(self) -> Value {
        json!({"available": self.available, "charging": self.charging, "level": self.level})
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Battery {
    pub left: BatteryCell,
    pub right: BatteryCell,
    pub case: BatteryCell,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionInfo {
    pub mode: ConnectionMode,
    /// The codec as the buds report it (`"AAC"`, `"LC3"`, ...).
    pub codec: String,
}

/// A control appears only when its capability is true or listed. One flag per
/// control is the schema (`docs/status-json.md`), so the bools stay.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Capabilities {
    pub battery_left_right: bool,
    pub battery_case: bool,
    pub listening_mode: bool,
    pub ambient_level: Option<(u8, u8)>,
    pub speak_to_chat: bool,
    pub connection_mode: bool,
    pub connection_modes: Vec<ConnectionMode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub connected: bool,
    pub model: Option<String>,
    pub firmware: Option<String>,
    pub battery: Battery,
    pub listening_mode: Option<ListeningMode>,
    pub ambient_level: Option<AmbientLevel>,
    pub speak_to_chat: Option<bool>,
    pub connection: Option<ConnectionInfo>,
    pub capabilities: Capabilities,
    pub in_use_by_other: Option<bool>,
}

fn codec_name(b: u8) -> String {
    match b {
        0x00 => "unsettled",
        0x01 => "SBC",
        0x02 => "AAC",
        0x10 => "LDAC",
        0x20 => "aptX",
        0x21 => "aptX HD",
        0x30 => "LC3",
        0xFF => "other",
        _ => "unknown",
    }
    .to_string()
}

impl Status {
    pub(crate) fn from_readings(synced: bool, r: &Readings, in_use_by_other: Option<bool>) -> Self {
        let connection = if r.codec.is_some() || r.connection_mode.is_some() {
            Some(ConnectionInfo {
                mode: r.connection_mode.unwrap_or(ConnectionMode::Unknown),
                codec: r.codec.map_or_else(|| "unknown".to_string(), codec_name),
            })
        } else {
            None
        };
        Self {
            connected: synced,
            model: r.model.clone(),
            firmware: r.firmware.clone(),
            battery: Battery {
                left: BatteryCell::from_reading(r.left),
                right: BatteryCell::from_reading(r.right),
                case: BatteryCell::from_reading(r.case),
            },
            listening_mode: r.listening_mode,
            ambient_level: r.ambient_level,
            speak_to_chat: r.speak_to_chat,
            connection,
            capabilities: Capabilities {
                battery_left_right: r.left.is_some() && r.right.is_some(),
                battery_case: r.case.is_some(),
                listening_mode: r.listening_mode.is_some(),
                ambient_level: r.ambient_range.filter(|_| r.ambient_level.is_some()),
                speak_to_chat: r.speak_to_chat.is_some(),
                connection_mode: r.connection_mode.is_some(),
                connection_modes: r.connection_modes.clone(),
            },
            in_use_by_other,
        }
    }

    /// The status as a JSON value. Keys come out sorted, as in Pods.
    #[must_use]
    pub fn to_value(&self) -> Value {
        let ambient_level = match self.ambient_level {
            Some(AmbientLevel::Auto) => json!("auto"),
            Some(AmbientLevel::Level(n)) => json!(n),
            None => Value::Null,
        };
        let c = &self.capabilities;
        json!({
            "schema_version": 1,
            "connected": self.connected,
            "model": self.model,
            "firmware": self.firmware,
            "battery": {
                "case": self.battery.case.json(),
                "left": self.battery.left.json(),
                "right": self.battery.right.json(),
            },
            "listening_mode": self.listening_mode.map(ListeningMode::as_str),
            "ambient_level": ambient_level,
            "speak_to_chat": self.speak_to_chat,
            "connection": self.connection.as_ref().map(|x| json!({
                "codec": x.codec,
                "mode": x.mode.as_str(),
            })),
            "capabilities": {
                "ambient_level": c.ambient_level.map(|(min, max)| json!({"max": max, "min": min})),
                "battery_case": c.battery_case,
                "battery_left_right": c.battery_left_right,
                "connection_mode": c.connection_mode,
                "connection_modes": c.connection_modes.iter().map(|m| m.as_str()).collect::<Vec<_>>(),
                "listening_mode": c.listening_mode,
                "speak_to_chat": c.speak_to_chat,
            },
            "in_use_by_other": self.in_use_by_other,
        })
    }

    /// One line of compact JSON, no trailing newline.
    #[must_use]
    pub fn to_line(&self) -> String {
        self.to_value().to_string()
    }
}
