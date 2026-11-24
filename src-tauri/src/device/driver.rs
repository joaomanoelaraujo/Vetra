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

    /// Returns the last known state. Cheap and non-blocking — real drivers
    /// keep this updated from a background reader thread rather than doing
    /// I/O on this call.
    fn read_state(&self) -> DeviceState;

    /// Whether the background connection this driver depends on (e.g. an
    /// open HID handle being read in a loop) is still alive. The device
    /// manager drops the driver once this goes false so a reconnect can
    /// create a fresh one instead of reusing a dead handle.
    fn is_alive(&self) -> bool;

    fn set_dpi_stage(&mut self, _stage: u8, _dpi: u32) -> Result<(), HidError> {
        Err(HidError::Unsupported("set_dpi_stage"))
    }

    fn set_polling_rate(&mut self, _hz: u16) -> Result<(), HidError> {
        Err(HidError::Unsupported("set_polling_rate"))
    }
}
