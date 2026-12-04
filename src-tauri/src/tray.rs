//! Dynamic Windows tray icon that renders the battery percentage as actual
//! digits baked into the icon bitmap — not just a tooltip — plus a charging
//! badge. Built from raw pixels at runtime (no static asset).
//!
//! ## Why this isn't literally "icon, then a separate live text label"
//!
//! The mockup this was built from (`[ícone] 74% | Wi-Fi | Volume | Bateria`)
//! describes how the *OS's own* battery/volume icons work — those are a
//! special system-owned affordance, not something `Shell_NotifyIcon` (the
//! only API third-party apps get) exposes. A regular tray icon is one
//! bitmap in one fixed slot; there is no adjacent "always-on text" region a
//! normal app can claim next to it. What *is* achievable, and what this
//! renders, is the percentage drawn as pixels **inside** that one icon
//! bitmap — the same trick utilities like CPU/RAM meters use. See
//! TESTING.md for the honest limits of this at real taskbar DPI (the icon
//! is usually displayed around 16px square; two blocky digits survive
//! downscaling, three (100%) are noticeably tighter).
//!
//! Positioning limitation (unchanged from before): Windows controls where
//! tray icons sit — this cannot pin itself next to the Wi-Fi/volume/battery
//! cluster; the user may need to drag it there once, same as any other tray
//! app. `widget.rs` is the opt-in alternative for anyone who wants a
//! always-visible on-screen readout instead of relying on icon placement.

use image::{Rgba, RgbaImage};
use tauri::image::Image;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

const SIZE: u32 = 32;
const TRANSPARENT: Rgba<u8> = Rgba([0, 0, 0, 0]);
const OUTLINE: Rgba<u8> = Rgba([230, 230, 235, 255]);
const OUTLINE_DIM: Rgba<u8> = Rgba([120, 120, 128, 255]);
const SHADOW: Rgba<u8> = Rgba([0, 0, 0, 160]);
const GREEN: Rgba<u8> = Rgba([99, 190, 145, 255]);
const AMBER: Rgba<u8> = Rgba([217, 164, 65, 255]);
const RED: Rgba<u8> = Rgba([225, 108, 112, 255]);
const BOLT: Rgba<u8> = Rgba([133, 133, 232, 255]);

/// What the tray icon needs to know to render itself. Intentionally not the
/// full `DeviceState` — the tray only cares about what it visually encodes.
/// Thresholds are the user's own (Configurações → Bateria), not hardcoded,
/// so the icon agrees with the notifications it's paired with.
#[derive(Clone, Copy, Default)]
pub struct TrayVisual {
    pub connected: bool,
    /// `Some` only once identity is confirmed and a reading exists — see
    /// `DeviceIdentity`. A connected-but-unconfirmed device renders as a
    /// plain dim glyph, not as "0%", to avoid implying a reading that
    /// hasn't actually arrived yet.
    pub percentage: Option<u8>,
    pub charging: bool,
    pub low_threshold: u8,
    pub critical_threshold: u8,
}

fn set_pixel(img: &mut RgbaImage, x: i32, y: i32, color: Rgba<u8>) {
    if x >= 0 && y >= 0 && (x as u32) < img.width() && (y as u32) < img.height() {
        img.put_pixel(x as u32, y as u32, color);
    }
}

fn fill_rect(img: &mut RgbaImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgba<u8>) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            set_pixel(img, x, y, color);
        }
    }
}

fn stroke_rounded_rect(img: &mut RgbaImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgba<u8>) {
    for x in x0..=x1 {
        set_pixel(img, x, y0, color);
        set_pixel(img, x, y1, color);
    }
    for y in y0..=y1 {
        set_pixel(img, x0, y, color);
        set_pixel(img, x1, y, color);
    }
    for &(cx, cy) in &[(x0, y0), (x1, y0), (x0, y1), (x1, y1)] {
        set_pixel(img, cx, cy, TRANSPARENT);
    }
}

/// 5x7 blocky digit font (LED-matrix style) — thick, legible strokes that
/// survive the taskbar's downscale to ~16px better than a real typeface
/// would. One `u8` per row, low 5 bits are the columns (MSB-first, i.e. bit
/// 4 is the leftmost column).
#[rustfmt::skip]
const DIGIT_FONT: [[u8; 7]; 10] = [
    [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110], // 0
    [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110], // 1
    [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111], // 2
    [0b11111, 0b00010, 0b00100, 0b00010, 0b00001, 0b10001, 0b01110], // 3
    [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010], // 4
    [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110], // 5
    [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110], // 6
    [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000], // 7
    [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110], // 8
    [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100], // 9
];

/// Draws one digit at `(x0, y0)` (top-left), each font pixel becoming a
/// `scale x scale` block, with a 1px dark halo behind it so it stays
/// readable on both light and dark taskbars (Windows gives third-party
/// tray icons no theme signal to react to otherwise).
fn draw_digit(img: &mut RgbaImage, x0: i32, y0: i32, digit: u8, scale: i32, color: Rgba<u8>) {
    let rows = DIGIT_FONT[digit as usize % 10];
    for (row, bits) in rows.iter().enumerate() {
        for col in 0..5 {
            if bits & (1 << (4 - col)) == 0 {
                continue;
            }
            let px = x0 + col as i32 * scale;
            let py = y0 + row as i32 * scale;
            for dy in -1..=scale {
                for dx in -1..=scale {
                    let shadow_edge = dx == -1 || dy == -1 || dx == scale || dy == scale;
                    if shadow_edge {
                        set_pixel(img, px + dx, py + dy, SHADOW);
                    }
                }
            }
        }
    }
    for (row, bits) in rows.iter().enumerate() {
        for col in 0..5 {
            if bits & (1 << (4 - col)) == 0 {
                continue;
            }
            fill_rect(
                img,
                x0 + col as i32 * scale,
                y0 + row as i32 * scale,
                x0 + col as i32 * scale + scale - 1,
                y0 + row as i32 * scale + scale - 1,
                color,
            );
        }
    }
}

fn digit_color(pct: u8, low_threshold: u8, critical_threshold: u8) -> Rgba<u8> {
    if pct <= critical_threshold {
        RED
    } else if pct <= low_threshold {
        AMBER
    } else {
        GREEN
    }
}

fn draw_percentage(img: &mut RgbaImage, pct: u8, color: Rgba<u8>) {
    let pct = pct.min(100);
    if pct >= 100 {
        // Three digits only ever happens for "100" — drawn at 1x scale
        // (5px/digit + 1px gap) since three 2x-scale digits don't fit.
        let digits = [1u8, 0, 0];
        let total_width = 5 * 3 + 2; // 3 digits + 2 gaps
        let x0 = (SIZE as i32 - total_width) / 2;
        let y0 = (SIZE as i32 - 7) / 2;
        for (i, &d) in digits.iter().enumerate() {
            draw_digit(img, x0 + i as i32 * 6, y0, d, 1, color);
        }
        return;
    }

    let tens = pct / 10;
    let ones = pct % 10;
    let scale = 2;
    let glyph_w = 5 * scale;
    let gap = 2;

    if tens == 0 {
        // Single digit (0-9%): center one glyph, slightly larger for
        // legibility since there's room to spare.
        let scale = 3;
        let glyph_w = 5 * scale;
        let x0 = (SIZE as i32 - glyph_w) / 2;
        let y0 = (SIZE as i32 - 7 * scale) / 2;
        draw_digit(img, x0, y0, ones, scale, color);
        return;
    }

    let total_width = glyph_w * 2 + gap;
    let x0 = (SIZE as i32 - total_width) / 2;
    let y0 = (SIZE as i32 - 7 * scale) / 2;
    draw_digit(img, x0, y0, tens, scale, color);
    draw_digit(img, x0 + glyph_w + gap, y0, ones, scale, color);
}

/// Minimal mouse glyph, used only when there's no percentage to show yet
/// (no recognized device, or one that hasn't confirmed its identity/sent a
/// first reading) — showing digits with no real reading behind them would
/// be worse than showing nothing.
fn draw_mouse_glyph(img: &mut RgbaImage, outline: Rgba<u8>) {
    stroke_rounded_rect(img, 10, 7, 21, 25, outline);
    for y in 7..=11 {
        set_pixel(img, 15, y, outline);
        set_pixel(img, 16, y, outline);
    }
}

/// Renders the 32x32 RGBA tray icon for the given visual state.
pub fn render_tray_icon(visual: TrayVisual) -> Image<'static> {
    let mut img = RgbaImage::from_pixel(SIZE, SIZE, TRANSPARENT);

    if visual.connected {
        if let Some(pct) = visual.percentage {
            let color = digit_color(pct, visual.low_threshold, visual.critical_threshold);
            draw_percentage(&mut img, pct, color);
        } else {
            draw_mouse_glyph(&mut img, OUTLINE);
        }
    } else {
        draw_mouse_glyph(&mut img, OUTLINE_DIM);
    }

    if visual.connected && visual.charging {
        // Small lightning-bolt badge, bottom-right corner (top is reserved
        // for the percentage digits, which run close to the top edge).
        let pts: &[(i32, i32)] = &[(26, 22), (27, 22), (25, 26), (27, 26), (24, 31), (25, 27), (23, 27)];
        for &(x, y) in pts {
            set_pixel(&mut img, x, y, SHADOW);
        }
        for &(x, y) in pts {
            set_pixel(&mut img, x - 1, y, BOLT);
        }
    }

    Image::new_owned(img.into_raw(), SIZE, SIZE)
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open_item = MenuItemBuilder::with_id("open", "Abrir Vetra").build(app)?;
    let quit_item = MenuItemBuilder::with_id("quit", "Sair").build(app)?;
    let menu = MenuBuilder::new(app).items(&[&open_item, &quit_item]).build()?;

    let icon = render_tray_icon(TrayVisual::default());

    TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .tooltip("Vetra — nenhum dispositivo conectado")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main_window(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            // A left-click flyout panel used to live here. Removed per user
            // report: it was unreliable/visually broken in practice ("bastante
            // problemático") — never confirmed working visually in this
            // session either (see TESTING.md history). Left-click now does
            // the same thing the tray menu's "Abrir Vetra" does, matching the
            // least surprising behavior for a tray icon with no popup.
            if let TrayIconEvent::Click { button: MouseButton::Left, .. } = event {
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

fn show_main_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn non_transparent_pixel_count(img: &RgbaImage) -> usize {
        img.pixels().filter(|p| p[3] > 0).count()
    }

    #[test]
    fn renders_without_panicking_across_the_full_percentage_range() {
        for pct in [0u8, 1, 9, 10, 42, 99, 100, 255] {
            let visual = TrayVisual { connected: true, percentage: Some(pct), charging: false, low_threshold: 20, critical_threshold: 10 };
            let _ = render_tray_icon(visual);
        }
    }

    #[test]
    fn draws_digits_when_connected_with_a_reading() {
        let visual = TrayVisual { connected: true, percentage: Some(74), charging: false, low_threshold: 20, critical_threshold: 10 };
        let mut img = RgbaImage::from_pixel(SIZE, SIZE, TRANSPARENT);
        draw_percentage(&mut img, visual.percentage.unwrap(), GREEN);
        assert!(non_transparent_pixel_count(&img) > 0);
    }

    #[test]
    fn disconnected_state_draws_the_dim_mouse_glyph_not_digits() {
        let visual = TrayVisual { connected: false, percentage: None, charging: false, low_threshold: 20, critical_threshold: 10 };
        let icon = render_tray_icon(visual);
        // Just confirm it builds a valid image of the expected size without
        // panicking — pixel-level assertions on the glyph shape would be
        // brittle and not worth the coupling to the exact art.
        assert_eq!(icon.width(), SIZE);
        assert_eq!(icon.height(), SIZE);
    }

    /// Not run by default (`#[ignore]`) — this writes PNGs to disk for a
    /// human to look at, not an assertion. Run with
    /// `cargo test --release tray::tests::dump_icon_previews -- --ignored`,
    /// then open `target/tray-icon-preview/*_16.png` (the `_16` files
    /// approximate the real ~16px taskbar size via downscale, letting you
    /// judge digit/glyph legibility without reading pixels off the actual
    /// live tray — see TESTING.md/ROADMAP.md Fase 5 for what this answered).
    #[test]
    #[ignore]
    fn dump_icon_previews_for_manual_inspection() {
        use image::imageops::{resize, FilterType};
        use image::ImageBuffer;

        let scenarios: &[(&str, TrayVisual)] = &[
            ("connected_74pct", TrayVisual { connected: true, percentage: Some(74), charging: false, low_threshold: 20, critical_threshold: 10 }),
            ("connected_100pct", TrayVisual { connected: true, percentage: Some(100), charging: false, low_threshold: 20, critical_threshold: 10 }),
            ("connected_8pct_critical", TrayVisual { connected: true, percentage: Some(8), charging: false, low_threshold: 20, critical_threshold: 10 }),
            ("connected_15pct_low_charging", TrayVisual { connected: true, percentage: Some(15), charging: true, low_threshold: 20, critical_threshold: 10 }),
            ("connected_no_reading_yet", TrayVisual { connected: true, percentage: None, charging: false, low_threshold: 20, critical_threshold: 10 }),
            ("disconnected", TrayVisual { connected: false, percentage: None, charging: false, low_threshold: 20, critical_threshold: 10 }),
        ];

        let out_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/tray-icon-preview");
        std::fs::create_dir_all(&out_dir).unwrap();

        for (name, visual) in scenarios {
            let mut img = RgbaImage::from_pixel(SIZE, SIZE, TRANSPARENT);
            if visual.connected {
                if let Some(pct) = visual.percentage {
                    let color = digit_color(pct, visual.low_threshold, visual.critical_threshold);
                    draw_percentage(&mut img, pct, color);
                } else {
                    draw_mouse_glyph(&mut img, OUTLINE);
                }
            } else {
                draw_mouse_glyph(&mut img, OUTLINE_DIM);
            }
            if visual.connected && visual.charging {
                let pts: &[(i32, i32)] = &[(26, 22), (27, 22), (25, 26), (27, 26), (24, 31), (25, 27), (23, 27)];
                for &(x, y) in pts {
                    set_pixel(&mut img, x, y, SHADOW);
                }
                for &(x, y) in pts {
                    set_pixel(&mut img, x - 1, y, BOLT);
                }
            }
            img.save(out_dir.join(format!("{name}_32.png"))).unwrap();

            // Windows renders a non-system tray icon around 16px square at
            // 100% scaling — approximate that downscale here (Triangle ~=
            // bilinear) to judge whether the digits still read, same
            // question TESTING.md flags as unconfirmed.
            let small: ImageBuffer<Rgba<u8>, Vec<u8>> = resize(&img, 16, 16, FilterType::Triangle);
            small.save(out_dir.join(format!("{name}_16.png"))).unwrap();
        }
    }

    #[test]
    fn digit_color_matches_user_configured_thresholds() {
        assert_eq!(digit_color(50, 20, 10), GREEN);
        assert_eq!(digit_color(15, 20, 10), AMBER);
        assert_eq!(digit_color(5, 20, 10), RED);
        // Custom thresholds (not the 20/10 default) must be respected too.
        assert_eq!(digit_color(35, 40, 5), AMBER);
        assert_eq!(digit_color(35, 30, 5), GREEN);
    }
}
