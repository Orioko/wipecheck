use serde::Serialize;
use wipecheck_core::Message;
use wipecheck_core::system::Drive;
use wipecheck_core::system::drives::DriveKind;

use crate::run::run;
use crate::system::load_drives;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveChoice {
    root: String,
    label: String,
    kind: DriveKind,
    is_system: bool,
    is_portable: bool,
    is_beside_windows: Option<bool>,
    free_bytes: u64,
    total_bytes: u64,
}

impl DriveChoice {
    pub fn new(drive: Drive, system_drive: &str) -> Self {
        let root = drive.root.to_string_lossy().into_owned();
        Self {
            is_system: root.starts_with(system_drive),
            root,
            label: drive.label,
            kind: drive.kind,
            is_portable: drive.is_portable,
            is_beside_windows: drive.is_beside_windows,
            free_bytes: drive.free_bytes,
            total_bytes: drive.total_bytes,
        }
    }
}

#[tauri::command]
pub async fn list_drives() -> Result<Vec<DriveChoice>, Message> {
    run(|| Ok(load_drives())).await
}
