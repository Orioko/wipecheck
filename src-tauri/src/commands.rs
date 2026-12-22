use std::path::Path;
use std::sync::atomic::Ordering;

use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};
use wipecheck_core::backup::{check_drive, create_backup};
use wipecheck_core::model::{BackupProgress, BackupSummary, Progress, ScanReport};
use wipecheck_core::{Finding, Message, SkippedFolders};

use crate::run::run;
use crate::state::AppState;
use crate::system::{load_system, place_copy};

#[tauri::command]
pub async fn scan(app: AppHandle, on_progress: Channel<Progress>) -> Result<ScanReport, Message> {
    run(move || {
        let state = app.state::<AppState>();
        let _guard = state.start_long_work()?;
        let skipped = SkippedFolders::new(state.settings().skipped_folders);
        let result = wipecheck_core::scan(&load_system()?, &skipped, &|progress| {
            let _ = on_progress.send(progress);
        });
        state.set_scan(&result);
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
) -> Result<BackupSummary, Message> {
    run(move || {
        let state = app.state::<AppState>();
        let _guard = state.start_long_work()?;
        check_drive(Path::new(&destination), &state.system_drive())?;
        let findings = state.findings();
        let is_selected = |finding: &&Finding| finding.copy.is_some() && ids.contains(&finding.item.id);
        let selected: Vec<_> = findings.iter().filter(is_selected).collect();
        if selected.is_empty() {
            return Err(Message::NothingSelected);
        }
        state.is_backup_cancelled.store(false, Ordering::Relaxed);
        let summary = create_backup(&selected, &place_copy(destination), &state.is_backup_cancelled, &|progress| {
            let _ = on_progress.send(progress);
        })?;
        state.add_backup(&summary);
        Ok(summary)
    })
    .await
}

#[tauri::command]
pub fn stop_backup(state: State<AppState>) {
    state.is_backup_cancelled.store(true, Ordering::Relaxed);
}
