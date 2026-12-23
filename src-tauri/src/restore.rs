//! Putting the files of a copy back.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, WebviewWindow};
use wipecheck_core::model::BackupProgress;
use wipecheck_core::restore::{FoundCopy, RestoreReport, RestoreSummary, find_sources, locate_sources};
use wipecheck_core::{Message, actions};

use crate::last_copy::list_chosen_places;
use crate::run::run;
use crate::state::AppState;
use crate::system::{list_copy_drives, place_copy};
use crate::taskbar::TaskbarProgress;

fn ask_for_folder(window: &WebviewWindow) -> Option<PathBuf> {
    rfd::FileDialog::new().set_parent(window).pick_folder()
}

#[tauri::command]
pub async fn find_copies(app: AppHandle) -> Result<Vec<FoundCopy>, Message> {
    run(move || {
        let state = app.state::<AppState>();
        let chosen: Vec<_> = list_chosen_places(&state).into_iter().map(|folder| place_copy(folder).into()).collect();
        Ok(state.restoring.remember(find_sources(&list_copy_drives(), &chosen)))
    })
    .await
}

/// Returns nothing if the user has closed the dialog.
#[tauri::command]
pub async fn browse_copies(app: AppHandle, window: WebviewWindow) -> Result<Option<Vec<FoundCopy>>, Message> {
    run(move || {
        let Some(folder) = ask_for_folder(&window) else { return Ok(None) };
        let sources = locate_sources(&folder);
        if sources.is_empty() {
            return Err(Message::NoCopyHere);
        }
        Ok(Some(app.state::<AppState>().restoring.remember(sources)))
    })
    .await
}

/// Without a password the encrypted copies of this PC stay locked.
#[tauri::command]
pub async fn open_copy(app: AppHandle, id: String, password: Option<String>) -> Result<RestoreReport, Message> {
    run(move || app.state::<AppState>().restoring.choose(&id, password)).await
}

/// Opens more copies of the same PC with another password.
#[tauri::command]
pub async fn unlock_copies(app: AppHandle, password: String) -> Result<RestoreReport, Message> {
    run(move || app.state::<AppState>().restoring.unlock(password)).await
}

#[tauri::command]
pub async fn check_copy_again(app: AppHandle) -> Result<RestoreReport, Message> {
    run(move || app.state::<AppState>().restoring.check_again()).await
}

/// Returns nothing if the user has closed the dialog.
#[tauri::command]
pub async fn pick_drive_folder(
    app: AppHandle,
    window: WebviewWindow,
    drive: String,
) -> Result<Option<RestoreReport>, Message> {
    run(move || {
        let Some(folder) = ask_for_folder(&window) else { return Ok(None) };
        app.state::<AppState>().restoring.move_drive(drive, folder).map(Some)
    })
    .await
}

/// Returns nothing if the user has closed the dialog.
#[tauri::command]
pub async fn pick_item_folder(
    app: AppHandle,
    window: WebviewWindow,
    id: String,
) -> Result<Option<RestoreReport>, Message> {
    run(move || {
        let Some(folder) = ask_for_folder(&window) else { return Ok(None) };
        app.state::<AppState>().restoring.move_item(id, folder).map(Some)
    })
    .await
}

#[tauri::command]
pub async fn restore(
    app: AppHandle,
    window: WebviewWindow,
    ids: Vec<String>,
    replaces: bool,
    on_progress: Channel<BackupProgress>,
) -> Result<RestoreSummary, Message> {
    run(move || {
        let state = app.state::<AppState>();
        let _guard = state.start_saving()?;
        state.is_writing_cancelled.store(false, Ordering::Relaxed);
        let taskbar = TaskbarProgress::start(window);
        let show_progress = |progress: BackupProgress| {
            taskbar.show(progress.copied_bytes, progress.total_bytes);
            let _ = on_progress.send(progress);
        };
        let plan = state.restoring.plan()?;
        let summary =
            wipecheck_core::restore::restore(&plan, &ids, replaces, &state.is_writing_cancelled, &show_progress)?;
        state.restoring.add_replaced(&summary.replaced);
        Ok(summary)
    })
    .await
}

/// Shows the place of an item on this PC.
#[tauri::command]
pub async fn show_restored(app: AppHandle, id: String) -> Result<(), Message> {
    run(move || actions::show_in_folder(app.state::<AppState>().restoring.plan()?.place_of(&id)?)).await
}

/// Shows the files of an item in the copy.
#[tauri::command]
pub async fn show_saved(app: AppHandle, id: String) -> Result<(), Message> {
    run(move || actions::open_folder(app.state::<AppState>().restoring.plan()?.saved_files_of(&id)?)).await
}

#[tauri::command]
pub async fn open_copy_folder(app: AppHandle) -> Result<(), Message> {
    run(move || actions::open_folder(&app.state::<AppState>().restoring.copy_folder()?)).await
}

/// Opens the folder with the files that were replaced.
#[tauri::command]
pub async fn open_replaced(app: AppHandle, folder: String) -> Result<(), Message> {
    run(move || actions::open_folder(&app.state::<AppState>().restoring.find_replaced(&folder)?)).await
}

#[tauri::command]
pub async fn open_program_list(app: AppHandle) -> Result<(), Message> {
    run(move || actions::open_file(app.state::<AppState>().restoring.plan()?.program_list()?)).await
}
