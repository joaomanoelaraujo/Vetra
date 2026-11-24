use crate::drivers;
use crate::hid::HidTransport;

use super::driver::DeviceDriver;
use super::info::{ConnectionState, ConnectionType, DeviceInfo};

/// Owns HID enumeration and hands off recognized devices to a model-specific
/// [`DeviceDriver`]. Holds no UI state and no knowledge of any single model's
/// protocol — that lives entirely in `crate::drivers`.
pub struct DeviceManager {
    transport: HidTransport,
    active_driver: Option<Box<dyn DeviceDriver>>,
    active_device_id: Option<String>,
}

impl DeviceManager {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            transport: HidTransport::new().map_err(|e| e.to_string())?,
            active_driver: None,
            active_device_id: None,
        })
    }

    /// Enumerates every HID device currently present on the system and
    /// marks which ones a known driver recognizes. This never filters out
    /// unrecognized devices — the diagnostics page is expected to show the
    /// real, full list for troubleshooting.
    pub fn enumerate(&mut self) -> Result<Vec<DeviceInfo>, String> {
        let raw = self.transport.enumerate().map_err(|e| e.to_string())?;
        let known = drivers::known_devices();

        Ok(raw
            .into_iter()
            .map(|d| {
                let matched = known
                    .iter()
                    .find(|k| k.vendor_id == d.vendor_id && k.product_id == d.product_id);
                DeviceInfo {
                    connection_state: if matched.is_some() {
                        ConnectionState::Connected
                    } else {
                        ConnectionState::Unsupported
                    },
                    connection: matched.map(|k| k.connection).unwrap_or(ConnectionType::Usb),
                    ..d
                }
            })
            .collect())
    }

    pub fn active_device_id(&self) -> Option<&str> {
        self.active_device_id.as_deref()
    }

    pub fn driver_mut(&mut self) -> Option<&mut Box<dyn DeviceDriver>> {
        self.active_driver.as_mut()
    }
}

/// Static description of a model this build ships a driver for, used only
/// to flag recognized devices during enumeration — not an active connection.
#[derive(Debug, Clone, Copy)]
pub struct KnownDevice {
    pub vendor_id: u16,
    pub product_id: u16,
    pub model_name: &'static str,
    pub connection: ConnectionType,
}
