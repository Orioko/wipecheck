use tauri::{AppHandle, Manager, WebviewWindow};
use wipecheck_core::Message;
use wipecheck_core::actions::open_folder;

use crate::run::run;
use crate::state::AppState;

#[tauri::command]
pub async fn pick_folder(window: WebviewWindow) -> Result<Option<String>, Message> {
    let folder = run(move || Ok(rfd::FileDialog::new().set_parent(&window).pick_folder())).await?;
    Ok(folder.map(|folder| folder.to_string_lossy().into_owned()))
}

#[tauri::command]
pub async fn open_backup(app: AppHandle, folder: String) -> Result<(), Message> {
    run(move || open_folder(&app.state::<AppState>().find_backup(&folder)?)).await
}
