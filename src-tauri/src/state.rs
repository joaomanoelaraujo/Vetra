use std::sync::Mutex;

use crate::device::DeviceManager;

pub struct AppState {
    pub device_manager: Mutex<DeviceManager>,
}

impl AppState {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            device_manager: Mutex::new(DeviceManager::new()?),
        })
    }
}
