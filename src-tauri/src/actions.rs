//! The buttons next to the findings.

use std::path::Path;
use std::sync::atomic::Ordering;

use arboard::Clipboard;
use serde::Deserialize;
use tauri::{AppHandle, Manager, State};
use wipecheck_core::backup::check_drive;
use wipecheck_core::{Message, actions};

use crate::run::run;
use crate::state::AppState;
use crate::system::place_copy;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Page {
    InstalledPrograms,
    GitDownload,
    AppInstaller,
}

#[tauri::command]
pub async fn show_item(app: AppHandle, id: String) -> Result<(), Message> {
    run(move || actions::show_in_folder(Path::new(&app.state::<AppState>().find(&id)?.item.path))).await
}

#[tauri::command]
pub async fn show_link(app: AppHandle, link: String) -> Result<(), Message> {
    run(move || actions::show_in_folder(&app.state::<AppState>().find_link_target(&link)?)).await
}

/// Returns the address of the settings page when it is on the clipboard and only needs to be pasted.
#[tauri::command]
pub async fn open_browser(app: AppHandle, id: String) -> Result<Option<&'static str>, Message> {
    run(move || {
        let finding = app.state::<AppState>().find(&id)?;
        let is_copied = |page: &&str| Clipboard::new().and_then(|mut clipboard| clipboard.set_text(*page)).is_ok();
        actions::open_browser(&finding)?;
        Ok(actions::browser_page(&finding).filter(is_copied))
    })
    .await
}

#[tauri::command]
pub async fn close_app(app: AppHandle, id: String) -> Result<(), Message> {
    run(move || actions::close_app(&app.state::<AppState>().find(&id)?)).await
}

#[tauri::command]
pub fn trust_repos(state: State<AppState>, ids: Vec<String>) -> Result<(), Message> {
    for id in &ids {
        actions::trust_repo(&state.find(id)?);
    }
    Ok(())
}

#[tauri::command]
pub async fn export_wsl(app: AppHandle, id: String, destination: String) -> Result<String, Message> {
    run(move || {
        let state = app.state::<AppState>();
        let _guard = state.start_saving()?;
        check_drive(Path::new(&destination), &state.system_drive())?;
        let finding = state.find(&id)?;
        state.is_writing_cancelled.store(false, Ordering::Relaxed);
        let folder = place_copy(destination);
        let archive = actions::export_wsl(&finding, Path::new(&folder), &state.is_writing_cancelled)?;
        Ok(archive.to_string_lossy().into_owned())
    })
    .await
}

#[tauri::command]
pub fn open_docker() -> Result<(), Message> {
    actions::open_docker()
}

#[tauri::command]
pub fn find_recovery_key() -> Result<(), Message> {
    actions::find_recovery_key()
}

#[tauri::command]
pub fn open_page(page: Page) -> Result<(), Message> {
    actions::open_page(match page {
        Page::InstalledPrograms => "ms-settings:appsfeatures",
        Page::GitDownload => "https://git-scm.com/downloads/win",
        Page::AppInstaller => "ms-windows-store://pdp/?ProductId=9NBLGGH4NNS1",
    })
}
