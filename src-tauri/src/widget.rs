//! Experimental always-visible battery widget — independent of the tray
//! icon, for anyone who'd rather have a small on-screen readout than rely
//! on a tray icon's placement (which Windows, not the app, controls). Off
//! by default. Reuses the same `device-state-changed` event and
//! `get_device_state` command the rest of the app already uses — no new
//! push mechanism needed, see `src/WidgetApp.tsx`.
//!
//! Position: automatic corner placement above the taskbar by default, or a
//! manual `(x, y)` physical-pixel override (Configurações → Bandeja). The
//! window is drag-movable at runtime (`data-tauri-drag-region`) for
//! convenience, but — a deliberate scope cut, not an oversight — a drag
//! isn't persisted back to the saved offset; restarting the app returns it
//! to the configured position. Saving a live-dragged position would need a
//! debounced `WindowEvent::Moved` listener; skipped to keep this bounded.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

const WIDTH: f64 = 150.0;
const HEIGHT: f64 = 44.0;

fn default_position(app: &AppHandle) -> Option<(i32, i32)> {
    let window = app.get_webview_window("main")?;
    let monitor = window.primary_monitor().ok().flatten().or_else(|| window.current_monitor().ok().flatten())?;
    let screen = monitor.size();
    let scale = monitor.scale_factor();
    let margin = (12.0 * scale) as i32;
    let taskbar_estimate = (48.0 * scale) as i32;
    let w = (WIDTH * scale) as i32;
    let h = (HEIGHT * scale) as i32;
    Some((
        (screen.width as i32 - w - margin).max(0),
        (screen.height as i32 - h - taskbar_estimate - margin).max(0),
    ))
}

/// Creates the widget window if it doesn't exist yet, or just shows it if
/// it does (so toggling the setting off/on doesn't rebuild it every time).
pub fn show(app: &AppHandle, offset_x: Option<i32>, offset_y: Option<i32>) {
    if let Some(w) = app.get_webview_window("widget") {
        let _ = w.show();
        return;
    }

    let Ok(builder) = WebviewWindowBuilder::new(app, "widget", WebviewUrl::App("index.html".into()))
        .title("Vetra — widget")
        .inner_size(WIDTH, HEIGHT)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .visible(false)
        .build()
    else {
        return;
    };

    let position = match (offset_x, offset_y) {
        (Some(x), Some(y)) => Some((x, y)),
        _ => default_position(app),
    };
    if let Some((x, y)) = position {
        let _ = builder.set_position(tauri::Position::Physical(tauri::PhysicalPosition { x, y }));
    }
    let _ = builder.show();
}

pub fn hide(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("widget") {
        let _ = w.hide();
    }
}
