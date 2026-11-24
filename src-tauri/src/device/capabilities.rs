//! Capability flags a connected device may support.
//!
//! The UI must never assume a feature exists. Every page that exposes a
//! hardware feature (DPI stages, lighting, macros stored on-device, ...)
//! reads these flags first and hides or disables itself when the flag is
//! `false`. A driver is only allowed to set a flag to `true` once it has
//! confirmed, against real hardware or documented protocol behaviour, that
//! the corresponding HID command exists and works.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceCapabilities {
    pub battery_level: bool,
    pub battery_percentage_continuous: bool,
    pub charging_state: bool,
    pub dpi_stages: bool,
    pub dpi_stage_colors: bool,
    pub polling_rate: bool,
    pub debounce_time: bool,
    pub lift_off_distance: bool,
    pub motion_sync: bool,
    pub angle_snapping: bool,
    pub button_remapping: bool,
    pub onboard_macro_storage: bool,
    pub onboard_profile_storage: bool,
    pub lighting: bool,
    pub lighting_effects: bool,
    pub lighting_zones: u8,
    pub charging_dock_lighting: bool,
    pub sleep_timer: bool,
    pub wireless_receiver: bool,
    pub bluetooth: bool,
}

impl DeviceCapabilities {
    /// No capability confirmed. Used while a device is enumerated but no
    /// driver has validated its protocol yet.
    pub fn none() -> Self {
        Self::default()
    }
}
