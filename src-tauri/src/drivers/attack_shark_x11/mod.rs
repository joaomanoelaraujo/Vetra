//! Driver for the Attack Shark X11 (wired `0x1d57:0xfa55`, 2.4GHz dongle
//! `0x1d57:0xfa60`), built entirely from published third-party reverse
//! engineering — see `protocol.rs` for sources.
//!
//! `PROTOCOL_VERIFIED_ON_HARDWARE` is `false`: no X11 unit was connected
//! during this development session, so nothing below has been exercised
//! against a real device. Every capability this driver reports is a claim
//! about the *documented* protocol, not a tested one. Treat command paths
//! (`build_*_report`) as reviewed-but-unverified; treat parsing paths
//! (`events::parse_event`, `protocol::encode_dpi`/checksums) as unit-tested
//! against the documented examples, which is a different and weaker
//! guarantee than hardware validation.

mod events;
mod protocol;

use crate::device::driver::DeviceDriver;
use crate::device::manager::KnownDevice;
use crate::device::{BatteryLevel, ChargingState, ConnectionState, ConnectionType, DeviceCapabilities, DeviceInfo, DeviceState};
use crate::hid::HidError;

pub use events::DeviceEvent;

pub const PROTOCOL_VERIFIED_ON_HARDWARE: bool = false;

pub const KNOWN_DEVICES: &[KnownDevice] = &[
    KnownDevice {
        vendor_id: protocol::VENDOR_ID,
        product_id: protocol::PRODUCT_ID_WIRED,
        model_name: "Attack Shark X11 (com fio)",
        connection: ConnectionType::Usb,
    },
    KnownDevice {
        vendor_id: protocol::VENDOR_ID,
        product_id: protocol::PRODUCT_ID_WIRELESS_DONGLE,
        model_name: "Attack Shark X11 (receptor 2.4GHz)",
        connection: ConnectionType::Wireless24Ghz,
    },
];

pub fn capabilities() -> DeviceCapabilities {
    DeviceCapabilities {
        battery_level: true,
        battery_percentage_continuous: true,
        charging_state: true,
        dpi_stages: true,
        dpi_stage_colors: true,
        polling_rate: true,
        debounce_time: false,
        lift_off_distance: false, // PAW3311 sensor does not support configurable LOD.
        motion_sync: false,       // PAW3311 sensor does not support Motion Sync.
        angle_snapping: true,
        button_remapping: false,  // documented but not implemented in this build
        onboard_macro_storage: false,
        onboard_profile_storage: false,
        lighting: false,
        lighting_effects: false,
        lighting_zones: 1,
        charging_dock_lighting: false,
        sleep_timer: false,
        wireless_receiver: true,
        bluetooth: false,
    }
}

pub struct AttackSharkX11Driver {
    info: DeviceInfo,
    last_battery: Option<(ChargingState, BatteryLevel)>,
    last_polling_rate: Option<u16>,
    active_profile: Option<u8>,
}

impl AttackSharkX11Driver {
    pub fn new(info: DeviceInfo) -> Self {
        Self {
            info,
            last_battery: None,
            last_polling_rate: None,
            active_profile: None,
        }
    }

    /// Feeds one Events-interface interrupt report into the driver's cached
    /// state. Call this from whatever background reader owns the open HID
    /// handle; the driver itself does not own I/O.
    pub fn handle_event(&mut self, report: &[u8]) -> Option<DeviceEvent> {
        let event = events::parse_event(report)?;
        match &event {
            DeviceEvent::Battery { charging, level } => {
                self.last_battery = Some((*charging, *level));
            }
            DeviceEvent::ProfileChanged { profile_index } => {
                self.active_profile = Some(*profile_index);
            }
            _ => {}
        }
        Some(event)
    }

    /// Builds the 9-byte `SET_REPORT` feature payload for the polling-rate
    /// command. Returns `Unsupported` for any rate this family doesn't
    /// document (anything but 125/250/500/1000 Hz).
    pub fn build_polling_rate_report(hz: u16, profile_id: u8) -> Result<[u8; protocol::POLLING_RATE_REPORT_LEN], HidError> {
        let rate_byte = protocol::polling_rate_to_byte(hz).ok_or(HidError::Unsupported("polling_rate_hz"))?;
        let mut buf = [0u8; protocol::POLLING_RATE_REPORT_LEN];
        buf[0] = protocol::REPORT_ID_POLLING_RATE;
        buf[1] = protocol::POLLING_RATE_REPORT_LEN as u8;
        buf[2] = profile_id;
        buf[3] = rate_byte;
        buf[4] = protocol::polling_rate_checksum(rate_byte);
        Ok(buf)
    }

    /// Builds the DPI/sensor-config feature report for up to
    /// [`protocol::NUM_DPI_STAGES`] stages, each within
    /// `[MIN_DPI, MAX_DPI]`. `wireless` selects the 56-byte padded layout
    /// used over the 2.4GHz dongle instead of the 52-byte wired one.
    pub fn build_dpi_report(
        stage_dpis: &[u32],
        active_stage: u8,
        stage_colors: &[(u8, u8, u8)],
        angle_snap: bool,
        wireless: bool,
    ) -> Result<Vec<u8>, HidError> {
        if stage_dpis.len() > protocol::NUM_DPI_STAGES || stage_colors.len() != stage_dpis.len() {
            return Err(HidError::Unsupported("dpi stage count"));
        }
        let len = if wireless {
            protocol::DPI_REPORT_LEN_WIRELESS
        } else {
            protocol::DPI_REPORT_LEN_WIRED
        };
        let mut buf = vec![0u8; len];
        buf[0] = protocol::REPORT_ID_DPI;
        buf[1] = 0x38; // documented constant report-length field, independent of transport padding
        buf[2] = 0x01; // profile id (single-profile only in this build)
        buf[3] = if angle_snap { 0x01 } else { 0x00 }; // LOD nibble left at 0 (unsupported)
        buf[4] = 0x00; // motion sync / ripple control: left disabled (unsupported / not configured)

        let mut active_mask: u8 = 0;
        for (i, &dpi) in stage_dpis.iter().enumerate() {
            let encoded = protocol::encode_dpi(dpi).ok_or(HidError::Unsupported("dpi value"))?;
            buf[8 + i] = encoded;
            active_mask |= 1 << i;
        }
        buf[5] = active_mask;
        buf[6] = 0x00; // double-multiplier bitmask: unused, all stages are within the base table
        buf[7] = 0x00; // triple-multiplier bitmask: unused, all stages are within the base table
        buf[24] = active_stage;

        for (i, (r, g, b)) in stage_colors.iter().enumerate() {
            buf[25 + i * 3] = *r;
            buf[26 + i * 3] = *g;
            buf[27 + i * 3] = *b;
        }
        buf[49] = 0x02; // DPI indicator mode: static (documented default)

        let (hi, lo) = protocol::dpi_checksum(&buf[3..50]);
        buf[50] = hi;
        buf[51] = lo;
        Ok(buf)
    }
}

impl DeviceDriver for AttackSharkX11Driver {
    fn capabilities(&self) -> DeviceCapabilities {
        capabilities()
    }

    fn read_state(&mut self) -> Result<DeviceState, HidError> {
        let (charging, battery) = self
            .last_battery
            .unwrap_or((ChargingState::Unknown, BatteryLevel::Unknown));
        Ok(DeviceState {
            info: DeviceInfo {
                connection_state: ConnectionState::Connected,
                connection: self.info.connection,
                ..self.info.clone()
            },
            battery,
            charging,
            active_dpi: None,
            active_profile: self.active_profile.map(|p| format!("Perfil {}", p + 1)),
            polling_rate_hz: self.last_polling_rate,
        })
    }

    fn set_polling_rate(&mut self, hz: u16) -> Result<(), HidError> {
        Self::build_polling_rate_report(hz, 0x01)?;
        Err(HidError::Unsupported(
            "write path not wired to a transport yet (no hardware available to validate against)",
        ))
    }
}
