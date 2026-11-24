use tauri::AppHandle;

use crate::drivers;
use crate::hid::HidTransport;

use super::capabilities::DeviceCapabilities;
use super::driver::DeviceDriver;
use super::info::{ConnectionState, ConnectionType, DeviceInfo, DeviceState};

/// Owns HID enumeration and hands off recognized devices to a model-specific
/// [`DeviceDriver`]. Holds no protocol knowledge itself — that lives
/// entirely in `crate::drivers`; this just matches VID/PID against
/// `known_devices()` and opens the collections each entry asks for.
pub struct DeviceManager {
    transport: HidTransport,
    active_driver: Option<Box<dyn DeviceDriver>>,
    active_key: Option<(u16, u16)>,
    app_handle: AppHandle,
}

impl DeviceManager {
    pub fn new(app_handle: AppHandle) -> Result<Self, String> {
        Ok(Self {
            transport: HidTransport::new().map_err(|e| e.to_string())?,
            active_driver: None,
            active_key: None,
            app_handle,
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

    /// Called periodically by the background monitor (see `lib.rs`), never
    /// by the UI directly. Drops a driver whose connection died, and tries
    /// to open a fresh one for any recognized device not already connected.
    /// Never sends anything to the device — opening the Events/Commands
    /// handles and reading is enough to populate state; writes only ever
    /// happen in response to an explicit user action via a Tauri command.
    pub fn scan_and_maintain(&mut self) {
        if let Some(driver) = &self.active_driver {
            if driver.is_alive() {
                return;
            }
            self.active_driver = None;
            self.active_key = None;
        }

        let Ok(raw) = self.transport.enumerate() else {
            return;
        };

        for known in drivers::known_devices() {
            let present = raw
                .iter()
                .any(|d| d.vendor_id == known.vendor_id && d.product_id == known.product_id);
            if !present {
                continue;
            }

            println!(
                "[device-manager] dispositivo conhecido presente: {} ({:04x}:{:04x}), abrindo interfaces HID...",
                known.model_name, known.vendor_id, known.product_id
            );

            let events_path = match self
                .transport
                .find_collection_path(known.vendor_id, known.product_id, known.events_usage_page)
            {
                Ok(Some(p)) => p,
                Ok(None) => {
                    println!(
                        "[device-manager] coleção Events (usage_page=0x{:04x}) não encontrada para {:04x}:{:04x}",
                        known.events_usage_page, known.vendor_id, known.product_id
                    );
                    continue;
                }
                Err(e) => {
                    println!("[device-manager] falha ao enumerar coleção Events: {e}");
                    continue;
                }
            };
            let events_device = match self.transport.open_path(&events_path) {
                Ok(d) => d,
                Err(e) => {
                    println!("[device-manager] falha ao abrir a coleção Events: {e}");
                    continue;
                }
            };
            let commands_device = self
                .transport
                .find_collection_path(known.vendor_id, known.product_id, known.commands_usage_page)
                .ok()
                .flatten()
                .and_then(|p| self.transport.open_path(&p).ok());
            if commands_device.is_none() {
                println!(
                    "[device-manager] aviso: coleção Commands (usage_page=0x{:04x}) não pôde ser aberta — escrita ficará indisponível",
                    known.commands_usage_page
                );
            }

            let display_name = raw
                .iter()
                .find(|d| d.vendor_id == known.vendor_id && d.product_id == known.product_id)
                .map(|d| d.display_name.clone())
                .unwrap_or_else(|| known.model_name.to_string());

            let info = DeviceInfo {
                id: format!("{:04x}:{:04x}", known.vendor_id, known.product_id),
                display_name,
                vendor_id: known.vendor_id,
                product_id: known.product_id,
                connection: known.connection,
                connection_state: ConnectionState::Connected,
                capabilities: DeviceCapabilities::none(),
            };

            self.active_driver = Some((known.connect)(info, events_device, commands_device, self.app_handle.clone()));
            self.active_key = Some((known.vendor_id, known.product_id));
            return;
        }
    }

    pub fn read_active_state(&self) -> Option<DeviceState> {
        self.active_driver.as_ref().map(|d| d.read_state())
    }

    pub fn driver_mut(&mut self) -> Option<&mut Box<dyn DeviceDriver>> {
        self.active_driver.as_mut()
    }
}

/// Static description of a model this build ships a driver for. `connect`
/// is a zero-capture constructor pointer so the manager never needs to
/// know which concrete driver type it just instantiated.
#[derive(Clone, Copy)]
pub struct KnownDevice {
    pub vendor_id: u16,
    pub product_id: u16,
    pub model_name: &'static str,
    pub connection: ConnectionType,
    pub events_usage_page: u16,
    pub commands_usage_page: u16,
    pub connect: fn(DeviceInfo, hidapi::HidDevice, Option<hidapi::HidDevice>, AppHandle) -> Box<dyn DeviceDriver>,
}
