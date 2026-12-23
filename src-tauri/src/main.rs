#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod awake;
mod carrying;
mod closing;
mod commands;
mod drives;
mod folders;
mod guides;
mod last_copy;
mod password;
mod programs;
mod restore;
mod restoring;
mod run;
mod settings;
mod state;
mod system;
mod taskbar;

use tauri::{App, Manager};

fn apply_settings(app: &App) -> tauri::Result<()> {
    let settings = settings::read_settings(app.handle());
    if let Some(window) = app.get_webview_window("main") {
        window.set_theme(settings.theme.to_window_theme())?;
    }
    app.state::<state::AppState>().set_settings(settings);
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .manage(state::AppState::default())
        .setup(|app| Ok(apply_settings(app)?))
        .on_window_event(closing::guard_closing)
        .invoke_handler(tauri::generate_handler![
            commands::scan,
            commands::stop_scan,
            commands::backup,
            commands::stop_copying,
            last_copy::unlock_last_copy,
            last_copy::check_last_copy,
            password::set_password,
            password::has_password,
            closing::watch_closing,
            closing::unwatch_closing,
            closing::stop_and_close,
            restore::find_copies,
            restore::browse_copies,
            restore::open_copy,
            restore::unlock_copies,
            restore::check_copy_again,
            restore::pick_drive_folder,
            restore::pick_item_folder,
            restore::restore,
            restore::show_restored,
            restore::show_saved,
            restore::open_copy_folder,
            restore::open_replaced,
            restore::open_program_list,
            programs::install_programs,
            drives::list_drives,
            folders::pick_folder,
            folders::open_backup,
            guides::save_guide,
            guides::open_guide,
            actions::show_item,
            actions::show_link,
            actions::open_browser,
            actions::close_app,
            actions::trust_repos,
            actions::export_wsl,
            actions::open_docker,
            actions::find_recovery_key,
            actions::open_page,
            settings::load_settings,
            settings::save_settings,
        ])
        .run(tauri::generate_context!())
        .expect("Wipecheck could not start");
}
