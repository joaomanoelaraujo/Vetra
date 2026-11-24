//! Foreground-process detection for per-application profile switching.
//! Windows-only (the only platform this project targets so far — see
//! ARCHITECTURE.md); returns `None` everywhere else so the monitor loop
//! simply never finds a match instead of needing its own platform branch.

#[cfg(windows)]
pub fn foreground_executable() -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return None;
        }
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        if ok == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit(['\\', '/']).next().map(|s| s.to_lowercase())
    }
}

#[cfg(not(windows))]
pub fn foreground_executable() -> Option<String> {
    None
}

/// Whether a fullscreen-exclusive app (typically a game) currently owns the
/// screen, per the same `SHQueryUserNotificationState` signal Windows uses
/// to decide whether to suppress its own notification toasts. Used to hide
/// the tray icon's live updates — not to stop monitoring, just to avoid
/// flickering an icon update or stealing a frame while something is
/// rendering exclusive fullscreen.
#[cfg(windows)]
pub fn is_fullscreen_app_active() -> bool {
    use windows_sys::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
    };

    let mut state = 0i32;
    let hr = unsafe { SHQueryUserNotificationState(&mut state) };
    hr == 0 && (state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_PRESENTATION_MODE)
}

#[cfg(not(windows))]
pub fn is_fullscreen_app_active() -> bool {
    false
}
