//! Installing the programs of the old PC again.

use std::cell::Cell;
use std::sync::atomic::Ordering;

use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, WebviewWindow};
use wipecheck_core::Message;
use wipecheck_core::winget::InstallProgress;

use crate::run::run;
use crate::state::AppState;
use crate::taskbar::TaskbarProgress;

#[tauri::command]
pub async fn install_programs(
    app: AppHandle,
    window: WebviewWindow,
    ids: Vec<String>,
    on_progress: Channel<InstallProgress>,
) -> Result<(), Message> {
    run(move || {
        let state = app.state::<AppState>();
        let _guard = state.start_saving()?;
        state.is_writing_cancelled.store(false, Ordering::Relaxed);
        let taskbar = TaskbarProgress::start(window);
        let done = Cell::new(0);
        let show_progress = |progress: InstallProgress| {
            done.set(done.get() + u64::from(progress.outcome.is_some()));
            taskbar.show(done.get(), ids.len() as u64);
            let _ = on_progress.send(progress);
        };
        state.restoring.plan()?.install(&ids, &state.is_writing_cancelled, &show_progress)
    })
    .await
}
