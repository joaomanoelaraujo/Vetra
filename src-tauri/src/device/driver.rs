use super::capabilities::DeviceCapabilities;
use super::info::DeviceState;
use crate::hid::HidError;

/// Implemented once per supported device model/family. The rest of the
/// application only ever talks to this trait — adding a new mouse means
/// writing a new driver, not touching the UI or the device manager.
pub trait DeviceDriver: Send {
    /// Capabilities this driver has *confirmed* for the connected unit.
    /// Must never report `true` for something the protocol implementation
    /// does not actually send/parse yet.
    fn capabilities(&self) -> DeviceCapabilities;

    fn read_state(&mut self) -> Result<DeviceState, HidError>;

    fn set_dpi_stage(&mut self, _stage: u8, _dpi: u32) -> Result<(), HidError> {
        Err(HidError::Unsupported("set_dpi_stage"))
    }

    fn set_polling_rate(&mut self, _hz: u16) -> Result<(), HidError> {
        Err(HidError::Unsupported("set_polling_rate"))
    }
}
