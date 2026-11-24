use std::sync::Mutex;

use tauri::AppHandle;

use crate::battery_history::BatteryHistoryStore;
use crate::device::DeviceManager;
use crate::profiles::ProfilesStore;
use crate::raw_input::RawInputHandle;
use crate::settings::AppSettings;

pub struct AppState {
    pub device_manager: Mutex<DeviceManager>,
    pub settings: Mutex<AppSettings>,
    pub battery_history: Mutex<BatteryHistoryStore>,
    pub profiles: Mutex<ProfilesStore>,
    pub raw_input: Mutex<Option<RawInputHandle>>,
}

impl AppState {
    pub fn new(app_handle: AppHandle) -> Result<Self, String> {
        let settings = crate::settings::load(&app_handle);
        let battery_history = BatteryHistoryStore::load(&app_handle);
        let profiles = ProfilesStore::load(&app_handle);
        let raw_input = if settings.raw_input_enabled { crate::raw_input::start() } else { None };
        Ok(Self {
            device_manager: Mutex::new(DeviceManager::new(app_handle)?),
            settings: Mutex::new(settings),
            battery_history: Mutex::new(battery_history),
            profiles: Mutex::new(profiles),
            raw_input: Mutex::new(raw_input),
        })
    }
}
