//! The page in every copy that says how to put the files back.

use tauri::{AppHandle, Manager};
use wipecheck_core::Message;
use wipecheck_core::actions::open_file;

use crate::run::run;
use crate::state::AppState;

#[tauri::command]
pub async fn save_guide(app: AppHandle, folder: String, title: String, page: String) -> Result<(), Message> {
    run(move || {
        let state = app.state::<AppState>();
        let guide = wipecheck_core::backup::save_guide(&state.find_backup(&folder)?, &title, &page)?;
        state.add_guide(guide);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn open_guide(app: AppHandle, folder: String) -> Result<(), Message> {
    run(move || open_file(&app.state::<AppState>().find_guide(&folder)?)).await
}
