use std::sync::Mutex;

use tauri::AppHandle;

use crate::device::DeviceManager;

pub struct AppState {
    pub device_manager: Mutex<DeviceManager>,
}

impl AppState {
    pub fn new(app_handle: AppHandle) -> Result<Self, String> {
        Ok(Self {
            device_manager: Mutex::new(DeviceManager::new(app_handle)?),
        })
    }
}
