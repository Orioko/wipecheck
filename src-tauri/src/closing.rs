//! Work that is cut short is easy to take for a complete one, so the window asks before it closes.

use std::sync::atomic::Ordering;
use std::time::Duration;

use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State, Window, WindowEvent};
use wipecheck_core::Message;

use crate::run::run;
use crate::state::AppState;

const LONGEST_WAIT: Duration = Duration::from_secs(5);

pub fn guard_closing(window: &Window, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event
        && window.state::<AppState>().ask_before_closing()
    {
        api.prevent_close();
    }
}

/// The interface hears through the channel that the user wants to close the window while files are copied.
#[tauri::command]
pub fn watch_closing(state: State<AppState>, on_attempt: Channel<()>) {
    state.set_close_question(Some(on_attempt));
}

#[tauri::command]
pub fn unwatch_closing(state: State<AppState>) {
    state.set_close_question(None);
}

#[tauri::command]
pub async fn stop_and_close(app: AppHandle) -> Result<(), Message> {
    run(move || {
        let state = app.state::<AppState>();
        state.is_writing_cancelled.store(true, Ordering::Relaxed);
        state.wait_for_long_work(LONGEST_WAIT);
        app.exit(0);
        Ok(())
    })
    .await
}
