mod commands;
mod device;
mod drivers;
mod hid;
mod state;

use std::time::Duration;

use tauri::Manager;

/// How often the background monitor re-scans HID devices and maintains the
/// active connection. Independent of the webview — runs even if no window
/// is focused or visible, per the "monitoring must not depend on rendering"
/// requirement.
const SCAN_INTERVAL: Duration = Duration::from_secs(2);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle().clone();
            let state = state::AppState::new(handle.clone()).map_err(|e| {
                log::error!("failed to initialize device manager: {e}");
                e
            })?;
            app.manage(state);

            std::thread::Builder::new()
                .name("device-monitor".to_string())
                .spawn(move || loop {
                    if let Some(app_state) = handle.try_state::<state::AppState>() {
                        if let Ok(mut manager) = app_state.device_manager.lock() {
                            manager.scan_and_maintain();
                        }
                    }
                    std::thread::sleep(SCAN_INTERVAL);
                })
                .expect("failed to spawn device monitor thread");

            if let Some(window) = app.get_webview_window("main") {
                window.show()?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_hid_devices,
            commands::get_device_state,
            commands::set_polling_rate,
            commands::app_version,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
