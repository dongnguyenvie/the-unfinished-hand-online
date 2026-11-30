//! The desktop shell: one window on the bundled `/play/` page. Everything else (API, sockets, the
//! simulation in its worker) is the web client unchanged.

// No console window next to the game on Windows in a release build.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("the desktop shell failed to start");
}
