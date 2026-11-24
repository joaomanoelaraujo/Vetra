//! Manual diagnostic tool: lists every HID top-level collection for a given
//! VID (defaults to the Attack Shark family, 0x1d57), with usage page/usage
//! and interface number, so we can map each Windows collection to the
//! channel documented in HARDWARE.md (Commands/Events/Consumer Control).
//!
//! Run with: `cargo run --example hid_probe` (optionally `-- 0x1d57 0xfa60`
//! to filter by PID too).

use hidapi::HidApi;

fn main() {
    let mut args = std::env::args().skip(1);
    let vid_filter = args
        .next()
        .and_then(|s| u16::from_str_radix(s.trim_start_matches("0x"), 16).ok())
        .unwrap_or(0x1d57);
    let pid_filter = args
        .next()
        .and_then(|s| u16::from_str_radix(s.trim_start_matches("0x"), 16).ok());

    let api = HidApi::new().expect("failed to init hidapi");
    let mut found = 0;
    for d in api.device_list() {
        if d.vendor_id() != vid_filter {
            continue;
        }
        if let Some(pid) = pid_filter {
            if d.product_id() != pid {
                continue;
            }
        }
        found += 1;
        println!(
            "VID:PID {:04x}:{:04x}  iface={:?}  usage_page=0x{:04x}  usage=0x{:04x}  product={:?}  path={:?}",
            d.vendor_id(),
            d.product_id(),
            d.interface_number(),
            d.usage_page(),
            d.usage(),
            d.product_string(),
            d.path(),
        );
    }
    if found == 0 {
        println!(
            "No HID collection found for VID 0x{:04x}{}.",
            vid_filter,
            pid_filter.map(|p| format!(" PID 0x{:04x}", p)).unwrap_or_default()
        );
    }
}
