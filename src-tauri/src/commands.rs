use tauri::State;

use crate::device::{DeviceInfo, DeviceState};
use crate::state::AppState;

/// Real enumeration of every HID device currently present on the system.
/// Intentionally includes unrecognized devices — the Diagnostics page is
/// meant to show the true list for troubleshooting, not a filtered one.
#[tauri::command]
pub fn list_hid_devices(state: State<AppState>) -> Result<Vec<DeviceInfo>, String> {
    let mut manager = state.device_manager.lock().map_err(|e| e.to_string())?;
    manager.enumerate()
}

/// The live state of the currently connected/recognized device, if any.
/// `None` means no recognized device is connected right now — the frontend
/// must render that as "no device", never fall back to placeholder data.
#[tauri::command]
pub fn get_device_state(state: State<AppState>) -> Result<Option<DeviceState>, String> {
    let manager = state.device_manager.lock().map_err(|e| e.to_string())?;
    Ok(manager.read_active_state())
}

/// Writes a new polling rate to the active device. Refuses if no device is
/// connected, if its identity hasn't been confirmed yet (see
/// `DeviceIdentity`), or if the rate isn't one the protocol documents.
#[tauri::command]
pub fn set_polling_rate(state: State<AppState>, hz: u16) -> Result<(), String> {
    println!("[commands] set_polling_rate invocado pelo frontend com hz={hz}");
    let mut manager = state.device_manager.lock().map_err(|e| e.to_string())?;
    let driver = manager.driver_mut().ok_or("nenhum dispositivo conectado")?;
    driver.set_polling_rate(hz).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
