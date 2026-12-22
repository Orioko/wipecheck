use tauri::window::{ProgressBarState, ProgressBarStatus};
use tauri::{UserAttentionType, WebviewWindow};

/// Shows long work on the button of the window in the taskbar, and calls the user back when it is over.
pub struct TaskbarProgress(WebviewWindow);

impl TaskbarProgress {
    pub fn start(window: WebviewWindow) -> Self {
        let taskbar = Self(window);
        taskbar.show(0, 1);
        taskbar
    }

    pub fn show(&self, done: u64, total: u64) {
        let percent = done.min(total) * 100 / total.max(1);
        self.set(ProgressBarStatus::Normal, Some(percent));
    }

    fn set(&self, status: ProgressBarStatus, progress: Option<u64>) {
        let _ = self.0.set_progress_bar(ProgressBarState { status: Some(status), progress });
    }
}

impl Drop for TaskbarProgress {
    fn drop(&mut self) {
        self.set(ProgressBarStatus::None, None);
        if !self.0.is_focused().unwrap_or(true) {
            let _ = self.0.request_user_attention(Some(UserAttentionType::Informational));
        }
    }
}
