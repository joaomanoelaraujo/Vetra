//! Manual hardware validation tool for the DPI write path (Report ID
//! `0x04`), mirroring how polling rate was validated (see HARDWARE.md).
//! Opens the Commands and Events collections directly and sends a
//! single-stage DPI report built by hand from the same table/checksum the
//! driver uses (`src/drivers/attack_shark_x11/protocol.rs`), then prints
//! every Events report received afterward so a `CommandAck` is visible.
//!
//! Deliberately does **not** depend on the `vetra_lib` crate (unlike
//! `hid_probe`, every other example here is also hidapi-only) — see
//! TESTING.md for why: this build's MinGW/windres toolchain has a resource-
//! merge bug (ARCHITECTURE.md) that, once enough floating-point-heavy code
//! links into a *secondary* binary artifact (a test harness or an example),
//! corrupts that artifact's entry point. The real app binary is unaffected
//! (confirmed by actually launching it), but a standalone example that
//! pulls in the whole lib is not a safe way to probe hardware right now.
//!
//! Run with: `cargo run --example dpi_probe -- 800` (DPI defaults to 800;
//! pass `--wireless` if the connected unit is the 2.4GHz dongle).

use std::time::Duration;

use hidapi::HidApi;

const VENDOR_ID: u16 = 0x1d57;
const PRODUCT_ID_WIRED: u16 = 0xfa55;
const PRODUCT_ID_WIRELESS_DONGLE: u16 = 0xfa60;
const EVENTS_USAGE_PAGE: u16 = 0x000a;
const COMMANDS_USAGE_PAGE: u16 = 0x000b;
const REPORT_ID_DPI: u8 = 0x04;

const MIN_DPI: u32 = 50;
const MAX_DPI: u32 = 10_000;
const DPI_STEP: u32 = 50;

/// Same table as `protocol::DPI_TABLE` — see that file for provenance.
#[rustfmt::skip]
const DPI_TABLE: [u8; 200] = [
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

fn encode_dpi(dpi: u32) -> Option<u8> {
    if dpi < MIN_DPI || dpi > MAX_DPI || dpi % DPI_STEP != 0 {
        return None;
    }
    DPI_TABLE.get((dpi / DPI_STEP - 1) as usize).copied()
}

fn dpi_checksum(payload: &[u8]) -> (u8, u8) {
    let sum: u32 = payload.iter().map(|&b| b as u32).sum();
    let sum = (sum & 0xFFFF) as u16;
    (((sum >> 8) & 0xFF) as u8, (sum & 0xFF) as u8)
}

/// Single-stage (stage 0) 52-byte wired DPI report — see
/// `attack_shark_x11::build_dpi_report` for the full documented layout.
fn build_dpi_report_wired(dpi: u32) -> Option<[u8; 52]> {
    let encoded = encode_dpi(dpi)?;
    let mut buf = [0u8; 52];
    buf[0] = REPORT_ID_DPI;
    buf[1] = 0x38;
    buf[2] = 0x01;
    buf[3] = 0x00;
    buf[4] = 0x00;
    buf[5] = 0b0000_0001; // active_mask: stage 0 only
    buf[8] = encoded;
    buf[24] = 0; // active_stage
    buf[25] = 255;
    buf[26] = 255;
    buf[27] = 255; // stage 0 indicator color: white
    buf[49] = 0x02; // indicator mode: static
    let (hi, lo) = dpi_checksum(&buf[3..50]);
    buf[50] = hi;
    buf[51] = lo;
    Some(buf)
}

fn main() {
    let mut dpi = 800u32;
    let mut wireless = false;
    for arg in std::env::args().skip(1) {
        if arg == "--wireless" {
            wireless = true;
        } else if let Ok(v) = arg.parse::<u32>() {
            dpi = v;
        }
    }
    let product_id = if wireless { PRODUCT_ID_WIRELESS_DONGLE } else { PRODUCT_ID_WIRED };

    println!("[dpi_probe] procurando {VENDOR_ID:04x}:{product_id:04x} (wireless={wireless}), DPI alvo={dpi}");
    if wireless {
        println!("[dpi_probe] aviso: este probe só monta o layout de 52 bytes (com fio); --wireless só troca o PID procurado.");
    }

    let report = build_dpi_report_wired(dpi).expect("DPI fora da faixa suportada (múltiplo de 50 entre 50 e 10000)");

    let api = HidApi::new().expect("failed to init hidapi");
    let events_path = api
        .device_list()
        .find(|d| d.vendor_id() == VENDOR_ID && d.product_id() == product_id && d.usage_page() == EVENTS_USAGE_PAGE)
        .map(|d| d.path().to_owned())
        .expect("coleção Events não encontrada — dispositivo conectado?");
    let commands_path = api
        .device_list()
        .find(|d| d.vendor_id() == VENDOR_ID && d.product_id() == product_id && d.usage_page() == COMMANDS_USAGE_PAGE)
        .map(|d| d.path().to_owned())
        .expect("coleção Commands não encontrada — dispositivo conectado?");

    let events = api.open_path(&events_path).expect("falha ao abrir coleção Events");
    let commands = api.open_path(&commands_path).expect("falha ao abrir coleção Commands");

    println!("[dpi_probe] enviando relatório ({} bytes): {:02x?}", report.len(), report);
    commands.send_feature_report(&report).expect("send_feature_report falhou");
    println!("[dpi_probe] relatório enviado, aguardando eventos por 3s...");

    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    let mut buf = [0u8; 64];
    let mut saw_ack = false;
    while std::time::Instant::now() < deadline {
        match events.read_timeout(&mut buf, 250) {
            Ok(0) => continue,
            Ok(n) => {
                println!("[dpi_probe] evento bruto: {:02x?}", &buf[..n]);
                if n >= 5 && buf[2] == 0x50 {
                    let success = buf[3] == 0x00;
                    let report_id = buf[4];
                    println!("[dpi_probe] CommandAck: success={success} report_id=0x{report_id:02x}");
                    if report_id == REPORT_ID_DPI {
                        saw_ack = true;
                        println!(
                            "[dpi_probe] >>> ACK para o Report ID de DPI (0x{REPORT_ID_DPI:02x}): {}",
                            if success { "SUCESSO" } else { "REJEITADO pelo dispositivo" }
                        );
                    }
                }
            }
            Err(e) => {
                println!("[dpi_probe] erro de leitura: {e}");
                break;
            }
        }
    }

    if !saw_ack {
        println!("[dpi_probe] >>> Nenhum ACK para o Report ID de DPI observado em 3s.");
    }
}
