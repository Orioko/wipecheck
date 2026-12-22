use std::path::PathBuf;

use tauri::{AppHandle, Manager};
use wipecheck_core::Message;
use wipecheck_core::system::SystemInfo;
use wipecheck_core::system::drives::{list_drives, system_drive};
pub use wipecheck_core::system::windows_installed_at;

use crate::drives::DriveChoice;

pub fn load_system() -> Result<SystemInfo, Message> {
    wipecheck_core::system::read_system_info()
}

/// The PC that gets the files back. Only the demo has another one for that.
pub fn load_new_system() -> Result<SystemInfo, Message> {
    load_system()
}

pub fn load_drives() -> Vec<DriveChoice> {
    let system_drive = system_drive();
    list_drives().into_iter().map(|drive| DriveChoice::new(drive, &system_drive)).collect()
}

/// Drives that can hold a copy.
pub fn list_copy_drives() -> Vec<PathBuf> {
    list_drives().into_iter().map(|drive| drive.root).collect()
}

pub fn place_copy(destination: String) -> String {
    destination
}

pub fn settings_folder(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_config_dir().map_err(|error| error.to_string())
}
