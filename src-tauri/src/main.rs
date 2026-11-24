#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(error) = aak_tauri::run() {
        eprintln!("Alliance Audit Key failed to start: {error}");
        std::process::exit(1);
    }
}
