//! Registry of every model this build ships a driver for. Adding support
//! for a new mouse means adding a module here and listing it in
//! `known_devices` — the device manager and UI never need to change.

pub mod attack_shark_x11;

use crate::device::manager::KnownDevice;

pub fn known_devices() -> Vec<KnownDevice> {
    attack_shark_x11::KNOWN_DEVICES.to_vec()
}
