//! Windows Raw Input layer for the Attack Shark X11 specifically — clicks,
//! scroll, relative movement and an observed report rate, counted
//! system-wide (unlike the webview-only test lab in Diagnóstico), without
//! ever touching the keyboard.
//!
//! Deliberately **not** a global low-level hook (`SetWindowsHookEx`): Raw
//! Input only needs one registered message-only window plus
//! `RegisterRawInputDevices`, which is lighter and — critically for the
//! "never log keystrokes" promise — this module registers *only* the
//! generic mouse usage (page `0x01`, usage `0x02`). There is no code path
//! here that ever sees a keyboard usage page, let alone a keypress.
//!
//! Device filtering: every `WM_INPUT` carries a device `HANDLE`, which
//! `GetRawInputDeviceInfoW(RIDI_DEVICENAME)` resolves to a path containing
//! `VID_1D57&PID_FA55` (wired) or `...&PID_FA60` (2.4GHz dongle) for this
//! specific mouse — the same VID/PID this project already treats as
//! "recognized" everywhere else (see HARDWARE.md). Events from any other
//! mouse are read (Raw Input doesn't let you filter at the OS level by
//! device, only by usage page) and immediately discarded, never counted.
//!
//! Opt-in, off by default — see `settings.rs::AppSettings::raw_input_enabled`.

use std::collections::HashMap;
use std::sync::mpsc;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::{
    GetRawInputData, GetRawInputDeviceInfoW, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE,
    RAWINPUTHEADER, RIDEV_INPUTSINK, RIDI_DEVICENAME, RID_INPUT, RIM_TYPEMOUSE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, PostMessageW, PostQuitMessage,
    RegisterClassW, TranslateMessage, HWND_MESSAGE, MSG, RI_MOUSE_BUTTON_4_DOWN, RI_MOUSE_BUTTON_5_DOWN,
    RI_MOUSE_LEFT_BUTTON_DOWN, RI_MOUSE_MIDDLE_BUTTON_DOWN, RI_MOUSE_RIGHT_BUTTON_DOWN, RI_MOUSE_WHEEL, WM_CLOSE,
    WM_DESTROY, WM_INPUT, WNDCLASSW,
};

/// Button indices used both internally and in the serialized snapshot —
/// mirrors the convention the Diagnóstico/Estatísticas webview test lab
/// already uses (`MouseEvent.button`), so the two don't disagree.
const BTN_LEFT: usize = 0;
const BTN_MIDDLE: usize = 1;
const BTN_RIGHT: usize = 2;
const BTN_BACK: usize = 3;
const BTN_FORWARD: usize = 4;

/// Rolling window used to estimate the device's live report rate — a
/// bounded ring buffer of recent event timestamps, same idea as the
/// webview-side meter but fed by the real HID report cadence instead of
/// browser-coalesced pointer events.
const RATE_WINDOW: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RawInputSnapshot {
    pub clicks_by_button: [u64; 5],
    pub scroll_ticks: u64,
    pub distance_px: f64,
    pub observed_hz: Option<f64>,
    pub running: bool,
}

#[derive(Default)]
struct SharedStats {
    clicks_by_button: [u64; 5],
    scroll_ticks: u64,
    distance_px: f64,
    recent_timestamps: Vec<Instant>,
}

struct Runtime {
    stats: Mutex<SharedStats>,
    device_cache: Mutex<HashMap<usize, bool>>,
}

static RUNTIME: OnceLock<Runtime> = OnceLock::new();

fn runtime() -> &'static Runtime {
    RUNTIME.get_or_init(|| Runtime { stats: Mutex::new(SharedStats::default()), device_cache: Mutex::new(HashMap::new()) })
}

fn is_our_device(handle: windows_sys::Win32::Foundation::HANDLE) -> bool {
    let key = handle as usize;
    if let Some(&cached) = runtime().device_cache.lock().unwrap().get(&key) {
        return cached;
    }
    let is_ours = device_name_matches(handle);
    runtime().device_cache.lock().unwrap().insert(key, is_ours);
    is_ours
}

fn device_name_matches(handle: windows_sys::Win32::Foundation::HANDLE) -> bool {
    unsafe {
        let mut size: u32 = 0;
        GetRawInputDeviceInfoW(handle, RIDI_DEVICENAME, std::ptr::null_mut(), &mut size);
        if size == 0 || size > 4096 {
            return false;
        }
        let mut buf = vec![0u16; size as usize];
        let got = GetRawInputDeviceInfoW(handle, RIDI_DEVICENAME, buf.as_mut_ptr() as *mut _, &mut size);
        if got == u32::MAX {
            return false;
        }
        let len = (got as usize).min(buf.len());
        let name = String::from_utf16_lossy(&buf[..len]).to_lowercase();
        name.contains("vid_1d57") && (name.contains("pid_fa55") || name.contains("pid_fa60"))
    }
}

/// Pure decode of which button indices (see `BTN_*`) went down in this
/// event, from the raw `usButtonFlags` bitmask — separated from the
/// stats-mutating side effects below so it's testable without an actual
/// Windows message loop.
fn buttons_pressed(button_flags: u16) -> Vec<usize> {
    let flags = button_flags as u32;
    let mut pressed = Vec::with_capacity(1);
    if flags & RI_MOUSE_LEFT_BUTTON_DOWN != 0 {
        pressed.push(BTN_LEFT);
    }
    if flags & RI_MOUSE_RIGHT_BUTTON_DOWN != 0 {
        pressed.push(BTN_RIGHT);
    }
    if flags & RI_MOUSE_MIDDLE_BUTTON_DOWN != 0 {
        pressed.push(BTN_MIDDLE);
    }
    if flags & RI_MOUSE_BUTTON_4_DOWN != 0 {
        pressed.push(BTN_BACK);
    }
    if flags & RI_MOUSE_BUTTON_5_DOWN != 0 {
        pressed.push(BTN_FORWARD);
    }
    pressed
}

/// `usButtonData` is a *signed* 16-bit wheel delta (`WHEEL_DELTA` = 120 per
/// detent) that Windows hands back reinterpreted as unsigned — `None` when
/// this event isn't a wheel event at all.
fn scroll_delta(button_flags: u16, button_data: u16) -> Option<i16> {
    if button_flags as u32 & RI_MOUSE_WHEEL == 0 {
        return None;
    }
    Some(button_data as i16)
}

fn record_event(button_flags: u16, button_data: u16, dx: i32, dy: i32, is_relative: bool) {
    let mut stats = runtime().stats.lock().unwrap();

    let now = Instant::now();
    stats.recent_timestamps.push(now);
    let cutoff = now - RATE_WINDOW;
    stats.recent_timestamps.retain(|t| *t >= cutoff);

    for button in buttons_pressed(button_flags) {
        stats.clicks_by_button[button] += 1;
    }
    if let Some(delta) = scroll_delta(button_flags, button_data) {
        if delta != 0 {
            stats.scroll_ticks += 1;
        }
    }
    if is_relative && (dx != 0 || dy != 0) {
        let dist = ((dx * dx + dy * dy) as f64).sqrt();
        stats.distance_px += dist;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_each_button_down_flag_independently() {
        assert_eq!(buttons_pressed(RI_MOUSE_LEFT_BUTTON_DOWN as u16), vec![BTN_LEFT]);
        assert_eq!(buttons_pressed(RI_MOUSE_RIGHT_BUTTON_DOWN as u16), vec![BTN_RIGHT]);
        assert_eq!(buttons_pressed(RI_MOUSE_MIDDLE_BUTTON_DOWN as u16), vec![BTN_MIDDLE]);
        assert_eq!(buttons_pressed(RI_MOUSE_BUTTON_4_DOWN as u16), vec![BTN_BACK]);
        assert_eq!(buttons_pressed(RI_MOUSE_BUTTON_5_DOWN as u16), vec![BTN_FORWARD]);
    }

    #[test]
    fn decodes_no_buttons_for_a_plain_move_event() {
        assert!(buttons_pressed(0).is_empty());
    }

    #[test]
    fn a_single_event_can_report_multiple_button_transitions() {
        // Windows can coalesce a down+up of different buttons into one
        // RAWMOUSE struct when the OS batches events under load.
        let flags = (RI_MOUSE_LEFT_BUTTON_DOWN | RI_MOUSE_RIGHT_BUTTON_DOWN) as u16;
        let mut pressed = buttons_pressed(flags);
        pressed.sort();
        assert_eq!(pressed, vec![BTN_LEFT, BTN_RIGHT]);
    }

    #[test]
    fn scroll_delta_is_none_for_non_wheel_events() {
        assert_eq!(scroll_delta(RI_MOUSE_LEFT_BUTTON_DOWN as u16, 0), None);
    }

    #[test]
    fn scroll_delta_decodes_signed_wheel_amount() {
        assert_eq!(scroll_delta(RI_MOUSE_WHEEL as u16, 120), Some(120));
        // 0xFF88 as i16 is -120 — a scroll-down detent.
        assert_eq!(scroll_delta(RI_MOUSE_WHEEL as u16, 0xFF88), Some(-120));
    }
}

fn handle_raw_input(hrawinput: HRAWINPUT) {
    unsafe {
        let header_size = std::mem::size_of::<RAWINPUTHEADER>() as u32;
        let mut size: u32 = 0;
        GetRawInputData(hrawinput, RID_INPUT, std::ptr::null_mut(), &mut size, header_size);
        if size == 0 || size > 4096 {
            return;
        }
        let mut buf = vec![0u8; size as usize];
        let got = GetRawInputData(hrawinput, RID_INPUT, buf.as_mut_ptr() as *mut _, &mut size, header_size);
        if got == u32::MAX || (got as usize) > buf.len() {
            return;
        }
        if buf.len() < std::mem::size_of::<RAWINPUT>() {
            return;
        }
        let raw = &*(buf.as_ptr() as *const RAWINPUT);
        if raw.header.dwType != RIM_TYPEMOUSE {
            return;
        }
        if !is_our_device(raw.header.hDevice) {
            return;
        }
        let mouse = raw.data.mouse;
        let is_relative = mouse.usFlags == 0; // MOUSE_MOVE_RELATIVE == 0
        let button_flags = mouse.Anonymous.Anonymous.usButtonFlags;
        let button_data = mouse.Anonymous.Anonymous.usButtonData;
        record_event(button_flags, button_data, mouse.lLastX, mouse.lLastY, is_relative);
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_INPUT => {
            handle_raw_input(lparam as HRAWINPUT);
            0
        }
        WM_CLOSE => {
            unsafe { DestroyWindow(hwnd) };
            0
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

const CLASS_NAME: &[u16] = &[
    b'V' as u16, b'e' as u16, b't' as u16, b'r' as u16, b'a' as u16, b'R' as u16, b'a' as u16, b'w' as u16,
    b'I' as u16, b'n' as u16, b'p' as u16, b'u' as u16, b't' as u16, 0,
];

/// Handle to the background Raw Input thread — created by `start()`,
/// stopped by dropping it or calling `stop()` explicitly. `is_active()` is
/// cheap and safe to call from any thread.
pub struct RawInputHandle {
    hwnd: isize,
    join: Option<std::thread::JoinHandle<()>>,
}

impl RawInputHandle {
    pub fn stop(mut self) {
        if self.hwnd != 0 {
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_CLOSE, 0, 0);
            }
        }
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

/// Starts the Raw Input listener on a dedicated thread with its own
/// message loop (required — raw input messages are only delivered to the
/// thread that registered the device). Returns `None` if window/class
/// creation or device registration failed; the caller falls back to
/// "feature unavailable" rather than silently pretending it's running.
pub fn start() -> Option<RawInputHandle> {
    let (tx, rx) = mpsc::channel::<isize>();

    let join = std::thread::Builder::new()
        .name("raw-input".to_string())
        .spawn(move || unsafe {
            let hinstance = GetModuleHandleW(std::ptr::null());

            let mut wc: WNDCLASSW = std::mem::zeroed();
            wc.lpfnWndProc = Some(wnd_proc);
            wc.hInstance = hinstance;
            wc.lpszClassName = CLASS_NAME.as_ptr();
            RegisterClassW(&wc);

            let hwnd = CreateWindowExW(
                0,
                CLASS_NAME.as_ptr(),
                CLASS_NAME.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null(),
            );
            if hwnd.is_null() {
                let _ = tx.send(0);
                return;
            }

            let device = RAWINPUTDEVICE {
                usUsagePage: 0x01, // Generic Desktop Controls
                usUsage: 0x02,     // Mouse — never keyboard (0x06)
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: hwnd,
            };
            let registered = RegisterRawInputDevices(&device, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32);
            if registered == 0 {
                let _ = tx.send(0);
                DestroyWindow(hwnd);
                return;
            }

            let _ = tx.send(hwnd as isize);

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        })
        .ok();

    let hwnd = rx.recv_timeout(Duration::from_secs(2)).unwrap_or(0);
    if hwnd == 0 {
        if let Some(j) = join {
            let _ = j.join();
        }
        return None;
    }
    Some(RawInputHandle { hwnd, join })
}

/// A read-only snapshot of the current counters, for the Tauri command the
/// Diagnóstico/Estatísticas pages poll. `running` reflects whether a
/// listener is currently registered (passed in by the caller, which is the
/// one holding the `Option<RawInputHandle>`).
pub fn snapshot(running: bool) -> RawInputSnapshot {
    let stats = runtime().stats.lock().unwrap();
    let observed_hz = if stats.recent_timestamps.len() >= 2 {
        let span = stats.recent_timestamps.last().unwrap().duration_since(*stats.recent_timestamps.first().unwrap());
        if span.as_secs_f64() > 0.0 {
            Some((stats.recent_timestamps.len() - 1) as f64 / span.as_secs_f64())
        } else {
            None
        }
    } else {
        None
    };
    RawInputSnapshot {
        clicks_by_button: stats.clicks_by_button,
        scroll_ticks: stats.scroll_ticks,
        distance_px: stats.distance_px,
        observed_hz,
        running,
    }
}

pub fn reset() {
    let mut stats = runtime().stats.lock().unwrap();
    *stats = SharedStats::default();
}
