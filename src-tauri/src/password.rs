use tauri::{AppHandle, Manager, State};
use wipecheck_core::{LockedKey, Message};

use crate::run::run;
use crate::state::AppState;

/// The next copies open only with this password. Without one they are not encrypted. The window never gets it back.
#[tauri::command]
pub async fn set_password(app: AppHandle, password: Option<String>) -> Result<(), Message> {
    run(move || {
        let lock = password.map(LockedKey::new).transpose()?;
        app.state::<AppState>().set_lock(lock);
        Ok(())
    })
    .await
}

#[tauri::command]
pub fn has_password(state: State<AppState>) -> bool {
    state.lock().is_some()
}
