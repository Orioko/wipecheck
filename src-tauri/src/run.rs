use tauri::async_runtime::spawn_blocking;
use wipecheck_core::Message;

/// Slow work gets its own thread, so the window keeps answering.
pub async fn run<T: Send + 'static>(work: impl FnOnce() -> Result<T, Message> + Send + 'static) -> Result<T, Message> {
    spawn_blocking(work).await.map_err(|error| error.to_string())?
}
