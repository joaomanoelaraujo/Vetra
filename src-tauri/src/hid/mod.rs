mod error;

use hidapi::HidApi;

pub use error::HidError;

use crate::device::{ConnectionType, DeviceCapabilities, DeviceInfo, ConnectionState};

/// Thin wrapper around `hidapi`. Knows nothing about any specific device
/// protocol — it only enumerates and opens raw HID paths. Protocol logic
/// lives in `crate::drivers`.
pub struct HidTransport {
    api: HidApi,
}

impl HidTransport {
    pub fn new() -> Result<Self, HidError> {
        Ok(Self {
            api: HidApi::new()?,
        })
    }

    /// Real enumeration of every HID top-level collection currently present.
    /// Multiple entries can share the same VID/PID when a device exposes
    /// several HID collections (as the Attack Shark family does on
    /// Interface 2) — each collection is a distinct hidapi device path.
    pub fn enumerate(&mut self) -> Result<Vec<DeviceInfo>, HidError> {
        self.api.refresh_devices()?;
        Ok(self
            .api
            .device_list()
            .map(|d| {
                let name = d
                    .product_string()
                    .filter(|s| !s.is_empty())
                    .unwrap_or("Dispositivo HID desconhecido")
                    .to_string();
                DeviceInfo {
                    id: d.path().to_string_lossy().to_string(),
                    display_name: name,
                    vendor_id: d.vendor_id(),
                    product_id: d.product_id(),
                    connection: ConnectionType::Usb,
                    connection_state: ConnectionState::Unsupported,
                    capabilities: DeviceCapabilities::none(),
                }
            })
            .collect())
    }
}
