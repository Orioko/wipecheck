use std::path::Path;
use std::sync::atomic::Ordering;

use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State, WebviewWindow};
use wipecheck_core::backup::{check_drive, create_backup};
use wipecheck_core::model::{BackupProgress, BackupSummary, Progress, ScanReport};
use wipecheck_core::{Finding, Message, SkippedFolders};

use crate::carrying::carry_program;
use crate::last_copy::list_safe_places;
use crate::run::run;
use crate::state::AppState;
use crate::system::{load_system, place_copy};
use crate::taskbar::TaskbarProgress;

/// Returns nothing if the scan was stopped.
#[tauri::command]
pub async fn scan(
    app: AppHandle,
    window: WebviewWindow,
    on_progress: Channel<Progress>,
) -> Result<Option<ScanReport>, Message> {
    run(move || {
        let state = app.state::<AppState>();
        let _guard = state.start_long_work()?;
        state.is_scan_cancelled.store(false, Ordering::Relaxed);
        let taskbar = TaskbarProgress::start(window);
        let skipped = SkippedFolders::new(state.settings().skipped_folders);
        let mut system = load_system()?;
        system.copy_places.extend(list_safe_places(&state, &system.system_drive));
        let result = wipecheck_core::scan(&system, &skipped, &state.is_scan_cancelled, &|progress| {
            taskbar.show(progress.done as u64, progress.total as u64);
            let _ = on_progress.send(progress);
        });
        // The old report stays on the screen, so its findings have to stay too.
        let result = result.filter(|_| !state.is_scan_cancelled.load(Ordering::Relaxed));
        let Some(mut result) = result else { return Ok(None) };
        result.note_damage(&state.damage());
        state.set_scan(&result);
        Ok(Some(result.report))
    })
    .await
}

#[tauri::command]
pub async fn backup(
    app: AppHandle,
    window: WebviewWindow,
    ids: Vec<String>,
    destination: String,
    on_progress: Channel<BackupProgress>,
) -> Result<BackupSummary, Message> {
    run(move || {
        let state = app.state::<AppState>();
        let _guard = state.start_saving()?;
        check_drive(Path::new(&destination), &state.system_drive())?;
        let findings = state.findings();
        let is_selected = |finding: &&Finding| finding.copy.is_some() && ids.contains(&finding.item.id);
        let selected: Vec<_> = findings.iter().filter(is_selected).collect();
        if selected.is_empty() {
            return Err(Message::NothingSelected);
        }
        state.is_writing_cancelled.store(false, Ordering::Relaxed);
        let taskbar = TaskbarProgress::start(window);
        let show_progress = |progress: BackupProgress| {
            taskbar.show(progress.copied_bytes, progress.total_bytes);
            let _ = on_progress.send(progress);
        };
        let destination = place_copy(destination);
        let lock = state.lock();
        let mut summary = create_backup(
            &selected,
            &state.pc(),
            &destination,
            lock.as_ref(),
            &state.is_writing_cancelled,
            &show_progress,
        )?;
        summary.has_program = !summary.cancelled && carry_program(Path::new(&summary.folder));
        state.add_backup(&summary);
        Ok(summary)
    })
    .await
}

#[tauri::command]
pub fn stop_scan(state: State<AppState>) {
    state.is_scan_cancelled.store(true, Ordering::Relaxed);
}

/// Stops a backup as well as a restore, because only one of them can run.
#[tauri::command]
pub fn stop_copying(state: State<AppState>) {
    state.is_writing_cancelled.store(true, Ordering::Relaxed);
}
