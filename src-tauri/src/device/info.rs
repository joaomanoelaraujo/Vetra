use serde::{Deserialize, Serialize};

use super::capabilities::DeviceCapabilities;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ConnectionType {
    Usb,
    Wireless24Ghz,
    Bluetooth,
    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ConnectionState {
    Connected,
    Disconnected,
    /// Enumerated over USB/HID but no driver recognizes the VID/PID yet.
    Unsupported,
}

/// Battery level as actually reported by the hardware. Cheap wireless
/// peripherals frequently expose only a handful of discrete steps rather
/// than a continuous percentage — this type keeps that distinction instead
/// of inventing precision the device does not have.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", tag = "kind", content = "value")]
pub enum BatteryLevel {
    Percentage(u8),
    Discrete { step: u8, of_steps: u8 },
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ChargingState {
    Charging,
    NotCharging,
    /// The device cannot distinguish "plugged in for wired play" from
    /// "plugged in to charge" — reported instead of guessing.
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    pub id: String,
    pub display_name: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub connection: ConnectionType,
    pub connection_state: ConnectionState,
    pub capabilities: DeviceCapabilities,
}

/// Whether the physical unit behind a recognized VID/PID has actually
/// identified itself as the specific model a driver was built for. Several
/// Attack Shark-family mice share the same 2.4GHz dongle PID (`0xFA60`) and
/// are only told apart by a "Device ID" byte inside the protocol itself —
/// matching on VID/PID alone is not enough to safely send write commands.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", tag = "kind", content = "deviceId")]
pub enum DeviceIdentity {
    /// No event received from the device yet to confirm or deny identity.
    #[default]
    Unconfirmed,
    /// The expected Device ID byte was observed — safe to write.
    Confirmed,
    /// A *different* Device ID was observed — this physical unit is not the
    /// model this driver was built for. Writes must be refused.
    Mismatch(u8),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceState {
    pub info: DeviceInfo,
    pub identity: DeviceIdentity,
    pub battery: BatteryLevel,
    pub charging: ChargingState,
    pub active_dpi: Option<u32>,
    pub active_profile: Option<String>,
    pub polling_rate_hz: Option<u16>,
}
