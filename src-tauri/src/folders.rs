use std::process::Command;
use std::sync::PoisonError;

use tauri::async_runtime::spawn_blocking;
use tauri::{State, WebviewWindow};

use crate::state::AppState;

#[tauri::command]
pub async fn pick_folder(window: WebviewWindow) -> Result<Option<String>, String> {
    let picked = spawn_blocking(move || rfd::FileDialog::new().set_parent(&window).pick_folder());
    let folder = picked.await.map_err(|error| error.to_string())?;
    Ok(folder.map(|folder| folder.to_string_lossy().into_owned()))
}

/// Takes no path from the interface, so it can only open the folder of the last copy.
#[tauri::command]
pub fn open_backup(state: State<AppState>) -> Result<(), String> {
    let folder = state.last_backup.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let folder = folder.ok_or("There is no copy yet")?;
    Command::new("explorer.exe").arg(folder).spawn().map(|_| ()).map_err(|error| error.to_string())
}
