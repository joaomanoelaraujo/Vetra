//! Wire format for the Attack Shark X11 HID protocol.
//!
//! This module encodes a protocol that Vetra did not design and has not
//! yet been able to validate against a physical X11 (no unit was connected
//! during this development session — see `super::PROTOCOL_VERIFIED_ON_HARDWARE`).
//! Everything here is transcribed from third-party reverse-engineering docs:
//!
//! - HarukaYamamoto0, `attack-shark-x11-driver` (MIT License, Copyright (c) 2026 HarukaYamamoto0)
//!   <https://github.com/HarukaYamamoto0/attack-shark-x11-driver> — primary source for the
//!   byte layouts, checksum rules and the `DPI_TABLE` lookup values below.
//! - `libratbag` PR #1822, "Add Attack Shark driver and Attack Shark X11 Device profile"
//!   <https://github.com/libratbag/libratbag/pull/1822> — cross-check for report IDs,
//!   buffer sizes and the VID/PID pair.
//!
//! Do not extend this file with undocumented/guessed command bytes — if a
//! feature isn't in one of the sources above, it stays unimplemented and the
//! corresponding capability flag stays `false`.

pub const VENDOR_ID: u16 = 0x1d57;
pub const PRODUCT_ID_WIRED: u16 = 0xfa55;
pub const PRODUCT_ID_WIRELESS_DONGLE: u16 = 0xfa60;

/// First payload byte of every asynchronous Events-interface report.
pub const DEVICE_ID_X11: u8 = 0x55;

pub const REPORT_ID_DPI: u8 = 0x04;
pub const REPORT_ID_PREFS: u8 = 0x05;
pub const REPORT_ID_POLLING_RATE: u8 = 0x06;
pub const REPORT_ID_BUTTONS: u8 = 0x08;
pub const REPORT_ID_READ_AUTH: u8 = 0xa0;

pub const DPI_REPORT_LEN_WIRED: usize = 52;
pub const DPI_REPORT_LEN_WIRELESS: usize = 56;
pub const POLLING_RATE_REPORT_LEN: usize = 9;

/// Minimum spacing the firmware requires between feature reports before it
/// stops responding. Source: HarukaYamamoto0 driver + libratbag PR #1822.
pub const INTER_COMMAND_DELAY: std::time::Duration = std::time::Duration::from_millis(250);

pub const MIN_DPI: u32 = 50;
pub const MAX_DPI: u32 = 10_000;
pub const DPI_STEP: u32 = 50;
pub const NUM_DPI_STAGES: usize = 8;

/// `dpi_table[i]` is the firmware byte for `(i + 1) * DPI_STEP` DPI, i.e.
/// index 0 -> 50 DPI, index 1 -> 100 DPI, ... up to `MAX_DPI`.
///
/// Ported from `DPI_3311` in HarukaYamamoto0/attack-shark-x11-driver
/// (`src/tables/dpi-map.ts`, MIT licensed), truncated right before the
/// table starts reusing earlier byte values — that reuse encodes DPI
/// stages above 10,000 via an extra multiplier bitmask, which this build
/// does not implement (the PAW3311 sensor used in the X11 natively tops
/// out around 10,000 CPI, so the truncated range covers its real ceiling).
#[rustfmt::skip]
pub const DPI_TABLE: [u8; 200] = [
    0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x15, 0x16,
    0x17, 0x18, 0x19, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x29, 0x2a, 0x2b, 0x2c,
    0x2d, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3d, 0x3e, 0x3f, 0x40, 0x41, 0x43,
    0x44, 0x45, 0x46, 0x47, 0x48, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f, 0x51, 0x52, 0x53, 0x54, 0x55, 0x57, 0x58, 0x59,
    0x5a, 0x5b, 0x5c, 0x5e, 0x5f, 0x60, 0x61, 0x62, 0x63, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f,
    0x70, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7f, 0x80, 0x81, 0x82, 0x83, 0x84, 0x86,
    0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8d, 0x8e, 0x8f, 0x90, 0x91, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x9a, 0x9b, 0x9c,
    0x9d, 0x9e, 0x9f, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xae, 0xaf, 0xb0, 0xb1, 0xb2,
    0xb3, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xbb, 0xbc, 0xbd, 0xbe, 0xbf, 0xc0, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc9,
    0xca, 0xcb, 0xcc, 0xcd, 0xcf, 0xd0, 0xd1, 0xd2, 0xd3, 0xd4, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xdb, 0xdd, 0xde, 0xdf,
    0xe0, 0xe1, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xea, 0xeb,
];

/// Encodes `dpi` to its firmware byte. `dpi` must be a multiple of
/// `DPI_STEP` within `[MIN_DPI, MAX_DPI]`.
pub fn encode_dpi(dpi: u32) -> Option<u8> {
    if dpi < MIN_DPI || dpi > MAX_DPI || dpi % DPI_STEP != 0 {
        return None;
    }
    let index = (dpi / DPI_STEP - 1) as usize;
    DPI_TABLE.get(index).copied()
}

/// One's complement checksum used by the 9-byte polling-rate report:
/// `checksum = 0xFF - value`.
pub fn polling_rate_checksum(value: u8) -> u8 {
    0xFF - value
}

/// 16-bit big-endian additive checksum over `payload`, used by the DPI
/// report (summed over offsets 3..=49 of the full report, i.e. everything
/// this function is given).
pub fn dpi_checksum(payload: &[u8]) -> (u8, u8) {
    let sum: u32 = payload.iter().map(|&b| b as u32).sum();
    let sum = (sum & 0xFFFF) as u16;
    (((sum >> 8) & 0xFF) as u8, (sum & 0xFF) as u8)
}

/// Firmware codes for the eSports/Gaming/Office/Power-Saving polling rate
/// presets documented for 1000Hz-class Attack Shark models.
pub fn polling_rate_to_byte(hz: u16) -> Option<u8> {
    match hz {
        125 => Some(0x08),
        250 => Some(0x04),
        500 => Some(0x02),
        1000 => Some(0x01),
        _ => None,
    }
}

pub fn polling_rate_from_byte(byte: u8) -> Option<u16> {
    match byte {
        0x08 => Some(125),
        0x04 => Some(250),
        0x02 => Some(500),
        0x01 => Some(1000),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Default per-stage DPI values from HarukaYamamoto0/attack-shark-x11-driver's
    /// `dpiBuilderDefaultOptions`, cross-checked against the default-byte column of
    /// the dpi-protocol.md table (stages 1-5; stage 6's default of 22000 DPI is
    /// outside the range this build supports, see module docs).
    #[test]
    fn encodes_documented_default_dpi_values() {
        assert_eq!(encode_dpi(800), Some(0x12));
        assert_eq!(encode_dpi(1600), Some(0x25));
        assert_eq!(encode_dpi(2400), Some(0x38));
        assert_eq!(encode_dpi(3200), Some(0x4b));
        assert_eq!(encode_dpi(5000), Some(0x75));
    }

    #[test]
    fn encodes_table_boundaries() {
        assert_eq!(encode_dpi(50), Some(0x01));
        assert_eq!(encode_dpi(10_000), Some(0xeb));
    }

    #[test]
    fn rejects_dpi_outside_supported_range_or_off_step() {
        assert_eq!(encode_dpi(0), None);
        assert_eq!(encode_dpi(49), None);
        assert_eq!(encode_dpi(25), None); // not a multiple of DPI_STEP
        assert_eq!(encode_dpi(10_050), None);
        assert_eq!(encode_dpi(22_000), None); // documented default stage 6, out of our range
    }

    #[test]
    fn polling_rate_checksum_matches_documented_example() {
        // `docs/protocols/polling-rate.md`: rate byte 0x01 (1000Hz) -> checksum 0xFE.
        assert_eq!(polling_rate_checksum(0x01), 0xFE);
    }

    #[test]
    fn polling_rate_round_trips_through_byte_encoding() {
        for hz in [125u16, 250, 500, 1000] {
            let byte = polling_rate_to_byte(hz).unwrap();
            assert_eq!(polling_rate_from_byte(byte), Some(hz));
        }
        assert_eq!(polling_rate_to_byte(8000), None);
    }

    #[test]
    fn dpi_checksum_matches_documented_default_report() {
        // Offsets 3..=49 of the default report example in dpi-protocol.md,
        // which documents the resulting checksum as (0x0F, 0x68).
        #[rustfmt::skip]
        let payload: [u8; 47] = [
            0x00, 0x01, 0x3f, 0x20, 0x20, 0x12, 0x25, 0x38, 0x4b, 0x75, 0x81, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x02, 0xff, 0x00, 0x00, 0x00,
            0xff, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00,
            0xff, 0xff, 0x40, 0x00, 0xff, 0xff, 0xff, 0x02,
        ];
        assert_eq!(dpi_checksum(&payload), (0x0f, 0x68));
    }

    /// Offline fuzz pass (Fase 11): random `u32`/`u8` inputs across the full
    /// range, including values well outside anything a real report would
    /// carry — the property under test is "never panics", not a specific
    /// output. Deterministic PRNG, same rationale as `events::tests`.
    #[test]
    fn encoders_never_panic_on_arbitrary_input() {
        let mut state: u64 = 0x9E3779B97F4A7C15;
        let mut next_u64 = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };

        for _ in 0..20_000 {
            let dpi = next_u64() as u32;
            let _ = encode_dpi(dpi);
            let hz = next_u64() as u16;
            let _ = polling_rate_to_byte(hz);
            let byte = next_u64() as u8;
            let _ = polling_rate_from_byte(byte);
            let _ = polling_rate_checksum(byte);
        }

        // dpi_checksum takes a slice — exercise it with random lengths too,
        // since an off-by-one there would be a real adversarial-input risk.
        let mut buf = vec![0u8; 64];
        for chunk in buf.iter_mut() {
            *chunk = next_u64() as u8;
        }
        for len in 0..=buf.len() {
            let _ = dpi_checksum(&buf[..len]);
        }
    }
}
