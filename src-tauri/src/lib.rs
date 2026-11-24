mod automation;
mod battery_history;
mod commands;
mod device;
mod drivers;
mod hid;
mod persist;
mod profiles;
#[cfg(windows)]
mod raw_input;
#[cfg(not(windows))]
mod raw_input {
    //! Stub for non-Windows builds — this project only targets Windows in
    //! practice (see ARCHITECTURE.md), but keeping these symbols around
    //! avoids spreading `#[cfg(windows)]` into state.rs/commands.rs too.
    #[derive(Debug, Clone, Copy, Default, serde::Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct RawInputSnapshot {
        pub clicks_by_button: [u64; 5],
        pub scroll_ticks: u64,
        pub distance_px: f64,
        pub observed_hz: Option<f64>,
        pub running: bool,
    }
    pub struct RawInputHandle;
    impl RawInputHandle {
        pub fn stop(self) {}
    }
    pub fn start() -> Option<RawInputHandle> {
        None
    }
    pub fn snapshot(running: bool) -> RawInputSnapshot {
        RawInputSnapshot { running, ..Default::default() }
    }
    pub fn reset() {}
}
mod settings;
mod state;
mod tray;
mod widget;

use std::time::Duration;

use device::{BatteryLevel, ChargingState, DeviceIdentity};
use tauri::Manager;
use tauri_plugin_notification::NotificationExt;

/// How often the background monitor re-scans HID devices, maintains the
/// active connection, refreshes the tray icon, and checks battery
/// thresholds. Independent of the webview — runs even if no window is
/// focused or visible, per the "monitoring must not depend on rendering"
/// requirement.
const SCAN_INTERVAL: Duration = Duration::from_secs(2);

/// Tracks which battery notifications have already fired so each threshold
/// crossing notifies exactly once, not on every scan tick while still low.
#[derive(Default)]
struct BatteryNotifyState {
    notified_low: bool,
    notified_critical: bool,
    was_charging: bool,
}

fn check_battery_notifications(
    app: &tauri::AppHandle,
    state: &device::DeviceState,
    tracker: &mut BatteryNotifyState,
    thresholds: settings::AppSettings,
) {
    if state.identity != DeviceIdentity::Confirmed {
        return;
    }
    let BatteryLevel::Percentage(pct) = state.battery else {
        return;
    };
    let charging = matches!(state.charging, ChargingState::Charging);
    let low_threshold = thresholds.battery_low_threshold;
    let critical_threshold = thresholds.battery_critical_threshold;

    if pct <= critical_threshold {
        if !tracker.notified_critical {
            let _ = app
                .notification()
                .builder()
                .title("Bateria crítica")
                .body(format!("{} está com {pct}% de bateria.", state.info.display_name))
                .show();
            tracker.notified_critical = true;
            tracker.notified_low = true;
        }
    } else if pct <= low_threshold {
        if !tracker.notified_low {
            let _ = app
                .notification()
                .builder()
                .title("Bateria fraca")
                .body(format!("{} está com {pct}% de bateria.", state.info.display_name))
                .show();
            tracker.notified_low = true;
        }
    } else {
        tracker.notified_low = false;
        tracker.notified_critical = false;
    }

    if charging && !tracker.was_charging && pct >= 95 {
        let _ = app
            .notification()
            .builder()
            .title("Bateria carregada")
            .body(format!("{} está com a bateria cheia.", state.info.display_name))
            .show();
    }
    tracker.was_charging = charging;
}

/// Applies the profile linked to the current foreground executable, if any,
/// and if it isn't already the last one applied — so this is safe to call
/// every scan tick without hammering the device with redundant writes. Only
/// ever called when automation is enabled and a confirmed device is
/// present; see `profiles.rs` and `automation.rs` for the rest of the
/// design.
fn apply_automation_if_matched(app_state: &tauri::State<state::AppState>, last_applied_profile_id: &mut Option<String>) {
    let Some(exe) = automation::foreground_executable() else { return };
    let matched = app_state.profiles.lock().ok().and_then(|p| p.find_by_executable(&exe));
    let Some(profile) = matched else { return };
    if last_applied_profile_id.as_deref() == Some(profile.id.as_str()) {
        return;
    }
    match commands::apply_profile_internal(app_state, &profile) {
        Ok(()) => {
            println!("[automation] perfil '{}' aplicado para {exe}", profile.name);
            *last_applied_profile_id = Some(profile.id.clone());
        }
        Err(e) => println!("[automation] falha ao aplicar perfil '{}': {e}", profile.name),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .on_window_event(|window, event| {
            // The main window is a view onto background state that must keep
            // running (HID monitoring, automation, raw input) — closing it
            // (via the custom title bar's "X", which calls `window.close()`)
            // must hide it, not tear down the whole process. Quitting is
            // only ever "Sair" in the tray menu (`app.exit(0)`). Other
            // windows (flyout, widget) already manage their own visibility
            // via `.hide()`/`.show()` and never receive a user-triggered
            // close request, so they're left to their default behavior.
            if window.label() == "main" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .setup(|app| {
            let handle = app.handle().clone();
            let state = state::AppState::new(handle.clone()).map_err(|e| {
                log::error!("failed to initialize device manager: {e}");
                e
            })?;
            app.manage(state);

            tray::setup_tray(&handle)?;

            let start_minimized = {
                let settings = crate::settings::load(&handle);
                if settings.widget_enabled {
                    widget::show(&handle, settings.widget_offset_x, settings.widget_offset_y);
                }
                settings.start_minimized
            };

            std::thread::Builder::new()
                .name("device-monitor".to_string())
                .spawn(move || {
                    let mut battery_tracker = BatteryNotifyState::default();
                    let mut last_applied_profile_id: Option<String> = None;
                    loop {
                        if let Some(app_state) = handle.try_state::<state::AppState>() {
                            if let Ok(mut manager) = app_state.device_manager.lock() {
                                manager.scan_and_maintain();
                                let live_state = manager.read_active_state();
                                drop(manager);

                                let thresholds = app_state.settings.lock().map(|s| *s).unwrap_or_default();
                                let visual = match &live_state {
                                    Some(s) => tray::TrayVisual {
                                        connected: true,
                                        percentage: if s.identity == DeviceIdentity::Confirmed {
                                            match s.battery {
                                                BatteryLevel::Percentage(p) => Some(p),
                                                _ => None,
                                            }
                                        } else {
                                            None
                                        },
                                        charging: matches!(s.charging, ChargingState::Charging),
                                        low_threshold: thresholds.battery_low_threshold,
                                        critical_threshold: thresholds.battery_critical_threshold,
                                    },
                                    None => tray::TrayVisual::default(),
                                };
                                if let Some(tray_icon) = handle.tray_by_id("main-tray") {
                                    // Hide the icon's own updates while a fullscreen-exclusive
                                    // app (typically a game) owns the screen — this never stops
                                    // monitoring/automation, it only avoids disturbing the
                                    // fullscreen surface with a tray repaint.
                                    let _ = tray_icon.set_visible(!automation::is_fullscreen_app_active());
                                    let _ = tray_icon.set_icon(Some(tray::render_tray_icon(visual)));
                                    let tooltip = match &live_state {
                                        Some(s) => format!(
                                            "Vetra — {} — {}",
                                            s.info.display_name,
                                            match s.battery {
                                                BatteryLevel::Percentage(p) => format!("{p}%"),
                                                _ => "bateria desconhecida".to_string(),
                                            }
                                        ),
                                        None => "Vetra — nenhum dispositivo conectado".to_string(),
                                    };
                                    let _ = tray_icon.set_tooltip(Some(tooltip));
                                }

                                if let Some(s) = &live_state {
                                    if s.identity == DeviceIdentity::Confirmed {
                                        if let BatteryLevel::Percentage(pct) = s.battery {
                                            if let Ok(mut history) = app_state.battery_history.lock() {
                                                history.record(
                                                    battery_history::now_unix(),
                                                    pct,
                                                    matches!(s.charging, ChargingState::Charging),
                                                );
                                            }
                                        }
                                    }
                                    check_battery_notifications(&handle, s, &mut battery_tracker, thresholds);

                                    if thresholds.automation_enabled && s.identity == DeviceIdentity::Confirmed {
                                        apply_automation_if_matched(&app_state, &mut last_applied_profile_id);
                                    }
                                }
                            }
                        }
                        std::thread::sleep(SCAN_INTERVAL);
                    }
                })
                .expect("failed to spawn device monitor thread");

            if !start_minimized {
                if let Some(window) = app.get_webview_window("main") {
                    window.show()?;
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_hid_devices,
            commands::get_device_state,
            commands::set_polling_rate,
            commands::set_dpi_stage,
            commands::app_version,
            commands::show_main_window,
            commands::get_settings,
            commands::update_battery_thresholds,
            commands::get_battery_history,
            commands::list_profiles,
            commands::create_profile,
            commands::update_profile,
            commands::delete_profile,
            commands::apply_profile,
            commands::get_automation_enabled,
            commands::set_automation_enabled,
            commands::get_foreground_executable,
            commands::set_widget_enabled,
            commands::get_raw_input_snapshot,
            commands::set_raw_input_enabled,
            commands::reset_raw_input_stats,
            commands::set_start_minimized,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
