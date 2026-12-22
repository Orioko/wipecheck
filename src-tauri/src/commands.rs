use std::path::PathBuf;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;

use tauri::async_runtime::spawn_blocking;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};
use wipecheck_core::Finding;
use wipecheck_core::backup::create_backup;
use wipecheck_core::model::{BackupProgress, BackupSummary, Progress, ScanReport};

use crate::state::AppState;
use crate::system::load_system;

async fn run<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    spawn_blocking(work).await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn scan(app: AppHandle, on_progress: Channel<Progress>) -> Result<ScanReport, String> {
    run(move || {
        let state = app.state::<AppState>();
        let mut findings = state.lock()?;
        let result = wipecheck_core::scan(&load_system()?, &|progress| {
            let _ = on_progress.send(progress);
        });
        *findings = result.findings;
        Ok(result.report)
    })
    .await
}

#[tauri::command]
pub async fn backup(
    app: AppHandle,
    ids: Vec<String>,
    destination: String,
    on_progress: Channel<BackupProgress>,
) -> Result<BackupSummary, String> {
    run(move || {
        let state = app.state::<AppState>();
        let findings = state.lock()?;
        let is_selected = |finding: &&Finding| finding.copy.is_some() && ids.contains(&finding.item.id);
        let selected: Vec<_> = findings.iter().filter(is_selected).collect();
        if selected.is_empty() {
            return Err("Nothing is selected. Run the scan again.".to_owned());
        }
        state.is_backup_cancelled.store(false, Ordering::Relaxed);
        let summary = create_backup(&selected, &destination, &state.is_backup_cancelled, &|progress| {
            let _ = on_progress.send(progress);
        })?;
        *state.last_backup.lock().unwrap_or_else(PoisonError::into_inner) = Some(PathBuf::from(&summary.folder));
        Ok(summary)
    })
    .await
}

#[tauri::command]
pub fn stop_backup(state: State<AppState>) {
    state.is_backup_cancelled.store(true, Ordering::Relaxed);
}
