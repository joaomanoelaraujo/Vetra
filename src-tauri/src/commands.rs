use tauri::{AppHandle, Manager, State};

use crate::battery_history::BatteryHistorySummary;
use crate::device::{BatteryLevel, ChargingState, DeviceInfo, DeviceState};
use crate::profiles::Profile;
use crate::settings::AppSettings;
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

/// Writes a new DPI value to the active device's given stage slot. This
/// build only ever drives a single active stage (`stage` is always `0` from
/// the current UI) — see `AttackSharkX11Driver::set_dpi_stage`.
#[tauri::command]
pub fn set_dpi_stage(state: State<AppState>, stage: u8, dpi: u32) -> Result<(), String> {
    println!("[commands] set_dpi_stage invocado pelo frontend com stage={stage} dpi={dpi}");
    if stage as usize >= crate::drivers::attack_shark_x11::NUM_DPI_STAGES {
        return Err(format!(
            "estágio de DPI inválido: {stage} (máximo suportado: {})",
            crate::drivers::attack_shark_x11::NUM_DPI_STAGES - 1
        ));
    }
    let mut manager = state.device_manager.lock().map_err(|e| e.to_string())?;
    let driver = manager.driver_mut().ok_or("nenhum dispositivo conectado")?;
    driver.set_dpi_stage(stage, dpi).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Result<AppSettings, String> {
    state.settings.lock().map(|s| *s).map_err(|e| e.to_string())
}

/// Validates and persists new battery notification thresholds, and applies
/// them immediately to the running background monitor.
#[tauri::command]
pub fn update_battery_thresholds(app: AppHandle, state: State<AppState>, low: u8, critical: u8) -> Result<AppSettings, String> {
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?;
    let updated = settings.with_thresholds(low, critical).map_err(|e| e.to_string())?;
    crate::settings::save(&app, &updated)?;
    *settings = updated;
    Ok(updated)
}

/// Battery history summary: recent samples plus the derived average
/// discharge rate, estimated remaining autonomy and last full-charge time.
/// See `battery_history.rs` for why several of these can legitimately be
/// `null` (e.g. right after a fresh install, or while charging).
#[tauri::command]
pub fn get_battery_history(state: State<AppState>) -> Result<BatteryHistorySummary, String> {
    let manager = state.device_manager.lock().map_err(|e| e.to_string())?;
    let live = manager.read_active_state();
    drop(manager);

    let (current_percentage, currently_charging) = match &live {
        Some(s) if s.identity == crate::device::DeviceIdentity::Confirmed => {
            let pct = match s.battery {
                BatteryLevel::Percentage(p) => Some(p),
                _ => None,
            };
            (pct, matches!(s.charging, ChargingState::Charging))
        }
        _ => (None, false),
    };

    let history = state.battery_history.lock().map_err(|e| e.to_string())?;
    Ok(history.summary(crate::battery_history::now_unix(), current_percentage, currently_charging))
}

#[tauri::command]
pub fn list_profiles(state: State<AppState>) -> Result<Vec<Profile>, String> {
    Ok(state.profiles.lock().map_err(|e| e.to_string())?.list())
}

#[tauri::command]
pub fn create_profile(
    state: State<AppState>,
    name: String,
    dpi: Option<u32>,
    polling_rate_hz: Option<u16>,
    linked_executable: Option<String>,
) -> Result<Profile, String> {
    state
        .profiles
        .lock()
        .map_err(|e| e.to_string())?
        .create(name, dpi, polling_rate_hz, linked_executable)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_profile(
    state: State<AppState>,
    id: String,
    name: String,
    dpi: Option<u32>,
    polling_rate_hz: Option<u16>,
    linked_executable: Option<String>,
) -> Result<Profile, String> {
    state
        .profiles
        .lock()
        .map_err(|e| e.to_string())?
        .update(&id, name, dpi, polling_rate_hz, linked_executable)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_profile(state: State<AppState>, id: String) -> Result<(), String> {
    state.profiles.lock().map_err(|e| e.to_string())?.delete(&id);
    Ok(())
}

/// Applies a profile's stored DPI/polling rate to the currently connected
/// device by replaying the same write commands Desempenho uses — see
/// `profiles.rs` module docs for why this is the only thing "applying a
/// profile" means in this build.
#[tauri::command]
pub fn apply_profile(state: State<AppState>, id: String) -> Result<(), String> {
    let profile = state.profiles.lock().map_err(|e| e.to_string())?.find(&id).ok_or("perfil não encontrado")?;
    apply_profile_internal(&state, &profile)
}

pub(crate) fn apply_profile_internal(state: &State<AppState>, profile: &Profile) -> Result<(), String> {
    let mut manager = state.device_manager.lock().map_err(|e| e.to_string())?;
    let driver = manager.driver_mut().ok_or("nenhum dispositivo conectado")?;
    if let Some(hz) = profile.polling_rate_hz {
        driver.set_polling_rate(hz).map_err(|e| e.to_string())?;
    }
    if let Some(dpi) = profile.dpi {
        driver.set_dpi_stage(0, dpi).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn get_automation_enabled(state: State<AppState>) -> Result<bool, String> {
    Ok(state.settings.lock().map_err(|e| e.to_string())?.automation_enabled)
}

#[tauri::command]
pub fn set_automation_enabled(app: AppHandle, state: State<AppState>, enabled: bool) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?;
    settings.automation_enabled = enabled;
    crate::settings::save(&app, &settings)?;
    Ok(())
}

/// The executable name of the window currently in the foreground (Windows
/// only — see `automation.rs`), for the Automações page to show what would
/// match, without needing a running automation loop of its own.
#[tauri::command]
pub fn get_foreground_executable() -> Option<String> {
    crate::automation::foreground_executable()
}

/// Current Raw Input counters — see `raw_input.rs`. Always returns a
/// (possibly all-zero) snapshot; `running` tells the UI whether the
/// listener is actually registered right now.
#[tauri::command]
pub fn get_raw_input_snapshot(state: State<AppState>) -> Result<crate::raw_input::RawInputSnapshot, String> {
    let running = state.raw_input.lock().map_err(|e| e.to_string())?.is_some();
    Ok(crate::raw_input::snapshot(running))
}

#[tauri::command]
pub fn set_raw_input_enabled(app: AppHandle, state: State<AppState>, enabled: bool) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?;
    settings.raw_input_enabled = enabled;
    crate::settings::save(&app, &settings)?;
    drop(settings);

    let mut handle = state.raw_input.lock().map_err(|e| e.to_string())?;
    if enabled && handle.is_none() {
        *handle = crate::raw_input::start();
        if handle.is_none() {
            return Err("não foi possível registrar o listener de Raw Input (ver logs)".into());
        }
    } else if !enabled {
        if let Some(h) = handle.take() {
            h.stop();
        }
    }
    Ok(())
}

#[tauri::command]
pub fn reset_raw_input_stats() {
    crate::raw_input::reset();
}

#[tauri::command]
pub fn set_start_minimized(app: AppHandle, state: State<AppState>, enabled: bool) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?;
    settings.start_minimized = enabled;
    crate::settings::save(&app, &settings)
}

#[tauri::command]
pub fn set_widget_enabled(app: AppHandle, state: State<AppState>, enabled: bool) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?;
    settings.widget_enabled = enabled;
    crate::settings::save(&app, &settings)?;
    if enabled {
        crate::widget::show(&app, settings.widget_offset_x, settings.widget_offset_y);
    } else {
        crate::widget::hide(&app);
    }
    Ok(())
}

/// Brings the main window to front — used by the tray flyout's "Abrir
/// Vetra" button, since that's a separate webview from the main window.
#[tauri::command]
pub fn show_main_window(app: AppHandle) -> Result<(), String> {
    let window = app.get_webview_window("main").ok_or("janela principal não encontrada")?;
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())
}
