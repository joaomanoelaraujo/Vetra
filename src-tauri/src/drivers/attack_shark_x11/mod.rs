//! Driver for the Attack Shark X11 (wired `0x1d57:0xfa55`, 2.4GHz dongle
//! `0x1d57:0xfa60`), built entirely from published third-party reverse
//! engineering — see `protocol.rs` for sources.
//!
//! `PROTOCOL_VERIFIED_ON_HARDWARE` is `false`: the exact model behind a
//! connected `0x1d57:0xfa60` dongle is only confirmed once an Events report
//! carrying Device ID `0x55` is actually observed (see [`DeviceIdentity`]).
//! Until that happens for a given connection, all write methods refuse to
//! send anything — the dongle PID alone is shared across several sibling
//! models (see HARDWARE.md) and is not sufficient proof of identity.

mod events;
mod protocol;

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use hidapi::HidDevice;
use tauri::{AppHandle, Emitter};

use crate::device::driver::DeviceDriver;
use crate::device::manager::KnownDevice;
use crate::device::{
    BatteryLevel, ChargingState, ConnectionState, ConnectionType, DeviceCapabilities, DeviceIdentity, DeviceInfo,
    DeviceState,
};
use crate::hid::HidError;

pub use events::DeviceEvent;
pub use protocol::{encode_dpi, polling_rate_to_byte, NUM_DPI_STAGES};

/// HID usage pages of the two Interface-2 collections this driver talks to
/// (see `docs/interfaces.md` of the source listed in `protocol.rs`). Cross-
/// checked against this exact dongle on the development machine with the
/// `hid_probe` example — see HARDWARE.md.
pub const EVENTS_USAGE_PAGE: u16 = 0x000a;
pub const COMMANDS_USAGE_PAGE: u16 = 0x000b;

fn connect(info: DeviceInfo, events: hidapi::HidDevice, commands: Option<hidapi::HidDevice>, app: tauri::AppHandle) -> Box<dyn DeviceDriver> {
    Box::new(AttackSharkX11Driver::connect(info, events, commands, app))
}

pub const KNOWN_DEVICES: &[KnownDevice] = &[
    KnownDevice {
        vendor_id: protocol::VENDOR_ID,
        product_id: protocol::PRODUCT_ID_WIRED,
        model_name: "Attack Shark X11 (com fio)",
        connection: ConnectionType::Usb,
        events_usage_page: EVENTS_USAGE_PAGE,
        commands_usage_page: COMMANDS_USAGE_PAGE,
        connect,
    },
    KnownDevice {
        vendor_id: protocol::VENDOR_ID,
        product_id: protocol::PRODUCT_ID_WIRELESS_DONGLE,
        model_name: "Attack Shark X11 (receptor 2.4GHz)",
        connection: ConnectionType::Wireless24Ghz,
        events_usage_page: EVENTS_USAGE_PAGE,
        commands_usage_page: COMMANDS_USAGE_PAGE,
        connect,
    },
];

pub fn capabilities_unconfirmed() -> DeviceCapabilities {
    DeviceCapabilities::none()
}

/// Capabilities this driver supports *once the physical unit is confirmed*
/// to be an X11 (see [`DeviceIdentity::Confirmed`]). Never report any of
/// these as usable before that confirmation.
pub fn capabilities_confirmed() -> DeviceCapabilities {
    DeviceCapabilities {
        battery_level: true,
        battery_percentage_continuous: true,
        charging_state: true,
        dpi_stages: true,
        dpi_stage_colors: true,
        polling_rate: true,
        debounce_time: false,
        lift_off_distance: false, // PAW3311 sensor does not support configurable LOD.
        motion_sync: false,       // PAW3311 sensor does not support Motion Sync.
        angle_snapping: true,
        button_remapping: false, // documented but not implemented in this build
        onboard_macro_storage: false,
        onboard_profile_storage: false,
        lighting: false,
        lighting_effects: false,
        lighting_zones: 1,
        charging_dock_lighting: false,
        sleep_timer: false,
        wireless_receiver: true,
        bluetooth: false,
    }
}

#[derive(Default)]
struct SharedState {
    identity: DeviceIdentity,
    battery: BatteryLevel,
    charging: ChargingState,
    active_profile: Option<u8>,
    /// Only ever set by a successful `set_dpi_stage` call in *this* running
    /// session — the X11's read-authorization protocol (`0xA0`) isn't
    /// implemented, so a freshly connected device reports `None` here even
    /// if its last-written DPI is actually something else.
    active_dpi: Option<u32>,
    polling_rate_hz: Option<u16>,
    last_ack: Option<(bool, u8)>,
}

/// Live driver for one connected Attack Shark X11 (or X11-dongle-sharing)
/// unit. Owns a background thread reading the Events interface for as long
/// as the connection lives; `commands_device`, when present, is used
/// synchronously by `set_*` methods to write to the Commands interface.
pub struct AttackSharkX11Driver {
    info: DeviceInfo,
    shared: Arc<Mutex<SharedState>>,
    stop_flag: Arc<AtomicBool>,
    alive: Arc<AtomicBool>,
    ack_seq_counter: Arc<AtomicU32>,
    commands_device: Option<HidDevice>,
}

impl AttackSharkX11Driver {
    /// Takes ownership of an already-open Events handle and spawns the
    /// background reader thread. `commands_device` is optional — if the
    /// Commands collection couldn't be opened, the driver still works for
    /// reading (battery/profile), it just refuses every write.
    pub fn connect(info: DeviceInfo, events_device: HidDevice, commands_device: Option<HidDevice>, app: AppHandle) -> Self {
        let shared = Arc::new(Mutex::new(SharedState::default()));
        let stop_flag = Arc::new(AtomicBool::new(false));
        let alive = Arc::new(AtomicBool::new(true));
        let ack_seq_counter = Arc::new(AtomicU32::new(0));

        let thread_shared = shared.clone();
        let thread_stop = stop_flag.clone();
        let thread_alive = alive.clone();
        let thread_ack_seq = ack_seq_counter.clone();
        let thread_info = info.clone();

        let spawn_result = std::thread::Builder::new()
            .name("attack-shark-x11-events".to_string())
            .spawn(move || {
                println!("[attack-shark-x11] thread de eventos iniciada, aguardando relatórios...");
                let mut buf = [0u8; 64];
                loop {
                    if thread_stop.load(Ordering::Relaxed) {
                        break;
                    }
                    match events_device.read_timeout(&mut buf, 500) {
                        Ok(0) => continue,
                        Ok(n) => {
                            println!("[attack-shark-x11] relatório bruto ({n} bytes): {:02x?}", &buf[..n]);
                            let Some(event) = events::parse_event(&buf[..n]) else {
                                continue;
                            };
                            println!("[attack-shark-x11] evento interpretado: {event:?}");
                            let mut state = thread_shared.lock().expect("state mutex poisoned");
                            apply_event(&mut state, &event);
                            if matches!(event, DeviceEvent::CommandAck { .. }) {
                                thread_ack_seq.fetch_add(1, Ordering::Relaxed);
                            }
                            let snapshot = snapshot_state(&thread_info, &state);
                            drop(state);
                            let _ = app.emit("device-state-changed", snapshot);
                        }
                        Err(e) => {
                            println!("[attack-shark-x11] erro de leitura, encerrando thread de eventos: {e}");
                            thread_alive.store(false, Ordering::Relaxed);
                            let mut disconnected_info = thread_info.clone();
                            disconnected_info.connection_state = ConnectionState::Disconnected;
                            let _ = app.emit(
                                "device-state-changed",
                                DeviceState {
                                    info: disconnected_info,
                                    identity: DeviceIdentity::Unconfirmed,
                                    battery: BatteryLevel::Unknown,
                                    charging: ChargingState::Unknown,
                                    active_dpi: None,
                                    active_profile: None,
                                    polling_rate_hz: None,
                                },
                            );
                            break;
                        }
                    }
                }
            });

        if spawn_result.is_err() {
            alive.store(false, Ordering::Relaxed);
        }

        Self {
            info,
            shared,
            stop_flag,
            alive,
            ack_seq_counter,
            commands_device,
        }
    }

    fn require_confirmed_and_writable(&self) -> Result<&HidDevice, HidError> {
        let identity = self.shared.lock().expect("state mutex poisoned").identity;
        match identity {
            DeviceIdentity::Confirmed => {}
            DeviceIdentity::Unconfirmed => {
                return Err(HidError::Protocol(
                    "identidade do dispositivo ainda não confirmada — aguardando o primeiro evento do mouse antes de permitir escrita".into(),
                ))
            }
            DeviceIdentity::Mismatch(id) => {
                return Err(HidError::Protocol(format!(
                    "dispositivo conectado não é um Attack Shark X11 (Device ID 0x{id:02x} observado) — escrita recusada"
                )))
            }
        }
        self.commands_device
            .as_ref()
            .ok_or(HidError::Unsupported("Commands HID collection not available"))
    }

    /// Sends `report` and waits (up to `timeout`) for a `CommandAck` event
    /// for `expected_report_id` to arrive on the Events thread.
    ///
    /// Correlation note (security/stability review): `last_ack` is read
    /// fresh from the shared state on *every* tick once any new ack has
    /// arrived, and only a report-id match ever returns — a stray ack for a
    /// different command (the official driver's own traffic, or a delayed
    /// ack for a previous write) is never mistaken for this one's. Only one
    /// `send_and_await_ack` call can be in flight at a time regardless,
    /// since callers always hold `DeviceManager`'s mutex for the whole
    /// write+wait (see `commands::set_dpi_stage`/`set_polling_rate`), so
    /// there's no concurrent-write race to correlate against in the first
    /// place — this loop only has to survive *unrelated* acks, not
    /// concurrent *ours*.
    fn send_and_await_ack(&self, device: &HidDevice, report: &[u8], expected_report_id: u8, timeout: Duration) -> Result<(), HidError> {
        let mut seq_before = self.ack_seq_counter.load(Ordering::Relaxed);
        device.send_feature_report(report)?;

        let deadline = std::time::Instant::now() + timeout;
        loop {
            std::thread::sleep(Duration::from_millis(40));
            let seq_now = self.ack_seq_counter.load(Ordering::Relaxed);
            if seq_now != seq_before {
                seq_before = seq_now;
                let state = self.shared.lock().expect("state mutex poisoned");
                if let Some((success, report_id)) = state.last_ack {
                    if report_id == expected_report_id {
                        return if success {
                            Ok(())
                        } else {
                            Err(HidError::Protocol(format!(
                                "o dispositivo rejeitou o comando para o relatório 0x{expected_report_id:02x}"
                            )))
                        };
                    }
                }
            }
            if std::time::Instant::now() >= deadline {
                return Err(HidError::Timeout);
            }
        }
    }
}

fn apply_event(state: &mut SharedState, event: &DeviceEvent) {
    match event {
        DeviceEvent::Battery { charging, level } => {
            state.identity = DeviceIdentity::Confirmed;
            state.charging = *charging;
            state.battery = *level;
        }
        DeviceEvent::ProfileChanged { profile_index } => {
            state.identity = DeviceIdentity::Confirmed;
            state.active_profile = Some(*profile_index);
        }
        DeviceEvent::CommandAck { success, report_id } => {
            state.identity = DeviceIdentity::Confirmed;
            state.last_ack = Some((*success, *report_id));
        }
        DeviceEvent::Unrecognized(bytes) => {
            // A parsed-but-unrecognized report with a Device ID byte that
            // does not match 0x55 means this physical unit is a sibling
            // model sharing the same dongle PID, not an X11 — see
            // HARDWARE.md. Only downgrade to Mismatch; never let an
            // unrelated malformed report flip a Confirmed identity back.
            if bytes.len() >= 2 && state.identity == DeviceIdentity::Unconfirmed {
                state.identity = DeviceIdentity::Mismatch(bytes[1]);
            }
        }
    }
}

fn snapshot_state(info: &DeviceInfo, state: &SharedState) -> DeviceState {
    DeviceState {
        info: DeviceInfo {
            connection_state: ConnectionState::Connected,
            ..info.clone()
        },
        identity: state.identity,
        battery: state.battery,
        charging: state.charging,
        active_dpi: state.active_dpi,
        active_profile: state.active_profile.map(|p| format!("Perfil {}", p + 1)),
        polling_rate_hz: state.polling_rate_hz,
    }
}

impl DeviceDriver for AttackSharkX11Driver {
    fn capabilities(&self) -> DeviceCapabilities {
        let identity = self.shared.lock().expect("state mutex poisoned").identity;
        if identity == DeviceIdentity::Confirmed {
            capabilities_confirmed()
        } else {
            capabilities_unconfirmed()
        }
    }

    fn read_state(&self) -> DeviceState {
        let state = self.shared.lock().expect("state mutex poisoned");
        snapshot_state(&self.info, &state)
    }

    fn is_alive(&self) -> bool {
        self.alive.load(Ordering::Relaxed)
    }

    fn set_polling_rate(&mut self, hz: u16) -> Result<(), HidError> {
        println!("[attack-shark-x11] set_polling_rate({hz}) chamado");
        let report = build_polling_rate_report(hz, 0x01)?;
        let device = self.require_confirmed_and_writable()?;
        println!("[attack-shark-x11] enviando relatório de polling rate: {report:02x?}");
        self.send_and_await_ack(device, &report, protocol::REPORT_ID_POLLING_RATE, Duration::from_millis(1500))?;
        println!("[attack-shark-x11] polling rate confirmado pelo dispositivo: {hz}Hz");
        self.shared.lock().expect("state mutex poisoned").polling_rate_hz = Some(hz);
        Ok(())
    }

    /// Writes a single active DPI stage. This build only ever configures one
    /// stage at a time (a full 8-stage profile editor is future work — see
    /// ROADMAP.md Fase 9), with a fixed white indicator color and angle
    /// snapping left off, matching the simplest valid report the firmware
    /// accepts per `build_dpi_report`'s documented defaults.
    fn set_dpi_stage(&mut self, stage: u8, dpi: u32) -> Result<(), HidError> {
        println!("[attack-shark-x11] set_dpi_stage({stage}, {dpi}) chamado");
        let wireless = matches!(self.info.connection, ConnectionType::Wireless24Ghz);
        let report = build_dpi_report(&[dpi], stage, &[(255, 255, 255)], false, wireless)?;
        let device = self.require_confirmed_and_writable()?;
        println!("[attack-shark-x11] enviando relatório de DPI: {report:02x?}");
        self.send_and_await_ack(device, &report, protocol::REPORT_ID_DPI, Duration::from_millis(1500))?;
        println!("[attack-shark-x11] DPI confirmado pelo dispositivo: {dpi}");
        self.shared.lock().expect("state mutex poisoned").active_dpi = Some(dpi);
        Ok(())
    }
}

impl Drop for AttackSharkX11Driver {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }
}

/// Builds the 9-byte `SET_REPORT` feature payload for the polling-rate
/// command. Returns `Unsupported` for any rate this family doesn't
/// document (anything but 125/250/500/1000 Hz).
pub fn build_polling_rate_report(hz: u16, profile_id: u8) -> Result<[u8; protocol::POLLING_RATE_REPORT_LEN], HidError> {
    let rate_byte = protocol::polling_rate_to_byte(hz).ok_or(HidError::Unsupported("polling_rate_hz"))?;
    let mut buf = [0u8; protocol::POLLING_RATE_REPORT_LEN];
    buf[0] = protocol::REPORT_ID_POLLING_RATE;
    buf[1] = protocol::POLLING_RATE_REPORT_LEN as u8;
    buf[2] = profile_id;
    buf[3] = rate_byte;
    buf[4] = protocol::polling_rate_checksum(rate_byte);
    Ok(buf)
}

/// Builds the DPI/sensor-config feature report for up to
/// [`protocol::NUM_DPI_STAGES`] stages, each within `[MIN_DPI, MAX_DPI]`.
/// `wireless` selects the 56-byte padded layout used over the 2.4GHz
/// dongle instead of the 52-byte wired one.
pub fn build_dpi_report(
    stage_dpis: &[u32],
    active_stage: u8,
    stage_colors: &[(u8, u8, u8)],
    angle_snap: bool,
    wireless: bool,
) -> Result<Vec<u8>, HidError> {
    if stage_dpis.len() > protocol::NUM_DPI_STAGES || stage_colors.len() != stage_dpis.len() {
        return Err(HidError::Unsupported("dpi stage count"));
    }
    let len = if wireless {
        protocol::DPI_REPORT_LEN_WIRELESS
    } else {
        protocol::DPI_REPORT_LEN_WIRED
    };
    let mut buf = vec![0u8; len];
    buf[0] = protocol::REPORT_ID_DPI;
    buf[1] = 0x38; // documented constant report-length field, independent of transport padding
    buf[2] = 0x01; // profile id (single-profile only in this build)
    buf[3] = if angle_snap { 0x01 } else { 0x00 }; // LOD nibble left at 0 (unsupported)
    // Bug fix (reported: sensor feels uniformly sluggish at *any* configured
    // DPI after a write from this app): this byte was hardcoded to 0x00
    // ("left disabled") on the theory that it's an unsupported
    // motion-sync/ripple-control flag. The documented default-report
    // example this driver's own tests are built from
    // (`protocol::tests::dpi_checksum_matches_documented_default_report`,
    // offset 4 of the full report) has this byte at `0x01`, not `0x00` — a
    // known-working configuration disagreeing with our guessed default.
    // Matching the documented value (not inventing a new one) until a real
    // capture confirms exactly what the bit means.
    buf[4] = 0x01;

    let mut active_mask: u8 = 0;
    for (i, &dpi) in stage_dpis.iter().enumerate() {
        let encoded = protocol::encode_dpi(dpi).ok_or(HidError::Unsupported("dpi value"))?;
        buf[8 + i] = encoded;
        active_mask |= 1 << i;
    }
    buf[5] = active_mask;
    buf[6] = 0x00; // double-multiplier bitmask: unused, all stages are within the base table
    buf[7] = 0x00; // triple-multiplier bitmask: unused, all stages are within the base table
    buf[24] = active_stage;

    for (i, (r, g, b)) in stage_colors.iter().enumerate() {
        buf[25 + i * 3] = *r;
        buf[26 + i * 3] = *g;
        buf[27 + i * 3] = *b;
    }
    buf[49] = 0x02; // DPI indicator mode: static (documented default)

    let (hi, lo) = protocol::dpi_checksum(&buf[3..50]);
    buf[50] = hi;
    buf[51] = lo;
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_ack_confirms_identity_and_records_itself() {
        let mut state = SharedState::default();
        apply_event(&mut state, &DeviceEvent::CommandAck { success: true, report_id: 0x06 });
        assert_eq!(state.identity, DeviceIdentity::Confirmed);
        assert_eq!(state.last_ack, Some((true, 0x06)));
    }

    #[test]
    fn a_stray_ack_for_a_different_report_id_overwrites_last_ack_with_itself() {
        // send_and_await_ack always compares against the *current* last_ack
        // against its own expected_report_id — it never "remembers" an
        // earlier ack, so an ack for someone else's command just becomes
        // the new (non-matching) last_ack, not a false positive for ours.
        let mut state = SharedState::default();
        apply_event(&mut state, &DeviceEvent::CommandAck { success: true, report_id: 0x06 });
        apply_event(&mut state, &DeviceEvent::CommandAck { success: false, report_id: 0x04 });
        assert_eq!(state.last_ack, Some((false, 0x04)));
    }

    #[test]
    fn an_unrecognized_report_only_downgrades_identity_while_still_unconfirmed() {
        let mut state = SharedState::default();
        apply_event(&mut state, &DeviceEvent::Unrecognized(vec![0x03, 0x99]));
        assert_eq!(state.identity, DeviceIdentity::Mismatch(0x99));
    }

    #[test]
    fn an_unrecognized_report_never_downgrades_an_already_confirmed_identity() {
        let mut state = SharedState::default();
        apply_event(&mut state, &DeviceEvent::Battery { charging: ChargingState::NotCharging, level: BatteryLevel::Percentage(50) });
        assert_eq!(state.identity, DeviceIdentity::Confirmed);
        apply_event(&mut state, &DeviceEvent::Unrecognized(vec![0x03, 0x99]));
        assert_eq!(state.identity, DeviceIdentity::Confirmed);
    }
}
