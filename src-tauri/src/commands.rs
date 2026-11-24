use tauri::State;

use crate::device::DeviceInfo;
use crate::state::AppState;

/// Real enumeration of every HID device currently present on the system.
/// Intentionally includes unrecognized devices — the Diagnostics page is
/// meant to show the true list for troubleshooting, not a filtered one.
#[tauri::command]
pub fn list_hid_devices(state: State<AppState>) -> Result<Vec<DeviceInfo>, String> {
    let mut manager = state.device_manager.lock().map_err(|e| e.to_string())?;
    manager.enumerate()
}

#[tauri::command]
pub fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
