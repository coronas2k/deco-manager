//! Deco for Desktop — Rust core and CLI helpers.
//!
//! `--deco-find`: headless network scan — prints every Deco unit found on
//! this network (no login attempts). Not part of normal use.
//!
//! The graphical UI lives in the Tauri shell (`desktop/`). `cargo run` in
//! `app/` does not open a window unless `--deco-find` is passed.

use deco_desktop::api;

fn main() {
    if std::env::args().any(|a| a == "--deco-find") {
        let found = api::discover_decos();
        if found.is_empty() {
            println!("no Deco units found on this network");
        }
        for f in found {
            println!("Deco found: {} ({})", f.ip, f.ssid);
        }
        std::process::exit(0);
    }
    eprintln!("The window is the Tauri app. From desktop/: npm run tauri dev");
}
