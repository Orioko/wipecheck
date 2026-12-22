#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod folders;
mod state;
mod system;

fn main() {
    tauri::Builder::default()
        .manage(state::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::scan,
            commands::backup,
            commands::stop_backup,
            folders::pick_folder,
            folders::open_backup,
        ])
        .run(tauri::generate_context!())
        .expect("Wipecheck could not start");
}
