//! User-configurable application settings, persisted as a single small JSON
//! file in the platform app-data directory. Deliberately not a database or a
//! plugin dependency — this is a handful of scalar fields.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

const FILE_NAME: &str = "settings.json";

/// Default "low battery" notification threshold, matching the value this
/// app shipped with before thresholds were configurable.
const DEFAULT_LOW_THRESHOLD: u8 = 20;
/// Default "critical battery" notification threshold.
const DEFAULT_CRITICAL_THRESHOLD: u8 = 10;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    pub battery_low_threshold: u8,
    pub battery_critical_threshold: u8,
    /// Off by default (see `automation.rs`/`profiles.rs`) — nothing switches
    /// the device's settings on its own until the user both turns this on
    /// *and* links a profile to an executable.
    pub automation_enabled: bool,
    /// Experimental always-visible battery widget, independent of the tray
    /// icon — off by default. See `widget.rs`.
    pub widget_enabled: bool,
    /// Manual position override for the widget, in physical pixels from the
    /// top-left of its monitor. `None` means "use the automatic corner
    /// placement" — see `widget.rs::default_position`.
    pub widget_offset_x: Option<i32>,
    pub widget_offset_y: Option<i32>,
    /// Opt-in Windows Raw Input mouse counter (see `raw_input.rs`) — off by
    /// default, never registers the keyboard usage page.
    pub raw_input_enabled: bool,
    /// When true, the main window starts hidden (useful paired with
    /// autostart — launch at login without a window popping up); open it
    /// from the tray menu's "Abrir Vetra" as usual.
    pub start_minimized: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            battery_low_threshold: DEFAULT_LOW_THRESHOLD,
            battery_critical_threshold: DEFAULT_CRITICAL_THRESHOLD,
            automation_enabled: false,
            widget_enabled: false,
            widget_offset_x: None,
            widget_offset_y: None,
            raw_input_enabled: false,
            start_minimized: false,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("limite crítico ({critical}%) deve ser menor que o limite de bateria fraca ({low}%)")]
    CriticalNotBelowLow { low: u8, critical: u8 },
    #[error("limites de bateria devem estar entre 1% e 99%")]
    OutOfRange,
}

impl AppSettings {
    fn validate(low: u8, critical: u8) -> Result<(), SettingsError> {
        if low == 0 || low > 99 || critical == 0 || critical > 99 {
            return Err(SettingsError::OutOfRange);
        }
        if critical >= low {
            return Err(SettingsError::CriticalNotBelowLow { low, critical });
        }
        Ok(())
    }

    pub fn with_thresholds(mut self, low: u8, critical: u8) -> Result<Self, SettingsError> {
        Self::validate(low, critical)?;
        self.battery_low_threshold = low;
        self.battery_critical_threshold = critical;
        Ok(self)
    }
}

fn settings_path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|dir| dir.join(FILE_NAME))
}

pub fn load(app: &AppHandle) -> AppSettings {
    let Some(path) = settings_path(app) else {
        return AppSettings::default();
    };
    crate::persist::load_or_default(&path)
}

pub fn save(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let path = settings_path(app).ok_or("diretório de dados do aplicativo indisponível")?;
    let raw = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    crate::persist::atomic_write(&path, &raw).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_thresholds_match_previous_hardcoded_values() {
        let s = AppSettings::default();
        assert_eq!(s.battery_low_threshold, 20);
        assert_eq!(s.battery_critical_threshold, 10);
    }

    #[test]
    fn rejects_critical_at_or_above_low() {
        let s = AppSettings::default();
        assert!(matches!(s.with_thresholds(20, 20), Err(SettingsError::CriticalNotBelowLow { .. })));
        assert!(matches!(s.with_thresholds(10, 20), Err(SettingsError::CriticalNotBelowLow { .. })));
    }

    #[test]
    fn rejects_out_of_range_thresholds() {
        let s = AppSettings::default();
        assert!(matches!(s.with_thresholds(0, 0), Err(SettingsError::OutOfRange)));
        assert!(matches!(s.with_thresholds(100, 5), Err(SettingsError::OutOfRange)));
    }

    #[test]
    fn accepts_valid_thresholds() {
        let s = AppSettings::default().with_thresholds(30, 15).unwrap();
        assert_eq!(s.battery_low_threshold, 30);
        assert_eq!(s.battery_critical_threshold, 15);
    }
}
