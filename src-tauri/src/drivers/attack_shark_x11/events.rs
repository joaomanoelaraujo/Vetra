//! Parser for the Events-interface interrupt reports (usage page `0x000A`).
//!
//! Layout and event codes per HarukaYamamoto0/attack-shark-x11-driver,
//! `docs/messages/*.md` (MIT licensed): `[report_id, device_id, event_code, param1, param2]`.

use crate::device::{BatteryLevel, ChargingState};

use super::protocol::DEVICE_ID_X11;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceEvent {
    Battery {
        charging: ChargingState,
        level: BatteryLevel,
    },
    CommandAck {
        success: bool,
        report_id: u8,
    },
    ProfileChanged {
        profile_index: u8,
    },
    /// Parsed but not one of the documented event codes, or from a device
    /// ID this driver doesn't recognize — surfaced for diagnostics instead
    /// of being silently dropped.
    Unrecognized(Vec<u8>),
}

pub fn parse_event(report: &[u8]) -> Option<DeviceEvent> {
    if report.len() < 5 || report[1] != DEVICE_ID_X11 {
        return Some(DeviceEvent::Unrecognized(report.to_vec()));
    }
    let event_code = report[2];
    let param1 = report[3];
    let param2 = report[4];

    match event_code {
        0x40 | 0x41 => {
            let charging = match param1 {
                0x03 => ChargingState::Charging,
                0x01 | 0x02 => ChargingState::NotCharging,
                _ => ChargingState::Unknown,
            };
            Some(DeviceEvent::Battery {
                charging,
                level: BatteryLevel::Percentage(param2.min(100)),
            })
        }
        0x50 => Some(DeviceEvent::CommandAck {
            success: param1 == 0x00,
            report_id: param2,
        }),
        0x80 => Some(DeviceEvent::ProfileChanged {
            profile_index: param1,
        }),
        _ => Some(DeviceEvent::Unrecognized(report.to_vec())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_battery_percentage() {
        let report = [0x03, 0x55, 0x40, 0x01, 0x45];
        assert_eq!(
            parse_event(&report),
            Some(DeviceEvent::Battery {
                charging: ChargingState::NotCharging,
                level: BatteryLevel::Percentage(0x45),
            })
        );
    }

    #[test]
    fn parses_charging_in_progress() {
        let report = [0x03, 0x55, 0x40, 0x03, 0x32];
        assert_eq!(
            parse_event(&report),
            Some(DeviceEvent::Battery {
                charging: ChargingState::Charging,
                level: BatteryLevel::Percentage(0x32),
            })
        );
    }

    #[test]
    fn parses_command_ack_success() {
        let report = [0x03, 0x55, 0x50, 0x00, 0x06];
        assert_eq!(
            parse_event(&report),
            Some(DeviceEvent::CommandAck {
                success: true,
                report_id: 0x06,
            })
        );
    }

    #[test]
    fn parses_profile_changed() {
        let report = [0x03, 0x55, 0x80, 0x02, 0x00];
        assert_eq!(
            parse_event(&report),
            Some(DeviceEvent::ProfileChanged { profile_index: 0x02 })
        );
    }

    #[test]
    fn unknown_device_id_is_surfaced_not_dropped() {
        let report = [0x03, 0x99, 0x40, 0x03, 0x32];
        assert!(matches!(parse_event(&report), Some(DeviceEvent::Unrecognized(_))));
    }
}
