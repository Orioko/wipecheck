//! The last copy of this Windows: what it already has and whether its files are still intact.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, WebviewWindow};
use wipecheck_core::Message;
use wipecheck_core::backup::check_drive;
use wipecheck_core::compare::{Compared, Comparison, CopyCheck, OwnCopies, check_copies};
use wipecheck_core::model::BackupProgress;

use crate::carrying::program_folder;
use crate::run::run;
use crate::state::AppState;
use crate::system::place_copy;
use crate::taskbar::TaskbarProgress;

#[derive(Clone)]
pub struct LastCopy {
    pub copies: OwnCopies,
    pub compared: Compared,
}

/// Folders that can hold copies besides the usual ones on every drive.
pub fn list_chosen_places(state: &AppState) -> Vec<String> {
    let beside = program_folder().map(|folder| folder.to_string_lossy().into_owned());
    state.settings().destination.into_iter().chain(beside).collect()
}

/// Those of them that survive a new Windows.
pub fn list_safe_places(state: &AppState, system_drive: &str) -> Vec<PathBuf> {
    let places = list_chosen_places(state).into_iter();
    let safe = places.filter(|folder| check_drive(Path::new(folder), system_drive).is_ok());
    safe.map(|folder| place_copy(folder).into()).collect()
}

/// Compares again with the content of encrypted copies. The interface gets the whole answer anew.
#[tauri::command]
pub async fn unlock_last_copy(app: AppHandle, password: String) -> Result<Comparison, Message> {
    run(move || {
        let state = app.state::<AppState>();
        let _guard = state.start_long_work()?;
        state.is_scan_cancelled.store(false, Ordering::Relaxed);
        let LastCopy { mut copies, .. } = state.last_copy()?;
        copies.unlock(&password)?;
        let mut compared = copies.compare(&state.findings(), &state.is_scan_cancelled);
        compared.note_damage(&state.damage());
        let comparison = compared.report.clone();
        state.set_last_copy(Some(LastCopy { copies, compared }));
        Ok(comparison)
    })
    .await
}

/// Reads every file of the copies again, which works without their password.
#[tauri::command]
pub async fn check_last_copy(
    app: AppHandle,
    window: WebviewWindow,
    on_progress: Channel<BackupProgress>,
) -> Result<CopyCheck, Message> {
    run(move || {
        let state = app.state::<AppState>();
        let _guard = state.start_long_work()?;
        state.is_writing_cancelled.store(false, Ordering::Relaxed);
        let taskbar = TaskbarProgress::start(window);
        let show_progress = |progress: BackupProgress| {
            taskbar.show(progress.copied_bytes, progress.total_bytes);
            let _ = on_progress.send(progress);
        };
        let mut damage = state.damage();
        let compared = state.last_copy()?.compared;
        let result = check_copies(&compared, &mut damage, &state.is_writing_cancelled, &show_progress)?;
        state.set_damage(damage);
        Ok(result)
    })
    .await
}
