use std::fs;
use std::path::{Path, PathBuf};

use tauri::AppHandle;
use wipecheck_core::Message;
use wipecheck_core::sandbox::{create_fresh_pc, create_sandbox};
use wipecheck_core::system::drives::DriveKind;
use wipecheck_core::system::{Drive, SystemInfo};

use crate::drives::DriveChoice;

const GB: u64 = 1 << 30;
/// The made-up drives are folders of the sandbox.
const DRIVES: [(&str, &str); 2] = [(r"X:\", "drive-x"), (r"Y:\", "drive-y")];

fn sandbox() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).with_file_name(".sandbox")
}

fn list_made_up_drives(system_drive: &str) -> [Drive; 3] {
    let drive = |root: &str, label: &str, kind, free, total| Drive {
        is_portable: kind == DriveKind::Removable,
        root: root.into(),
        label: label.to_owned(),
        kind,
        free_bytes: free,
        total_bytes: total,
    };
    [
        drive(&format!("{system_drive}\\"), "System", DriveKind::Fixed, 120 * GB, 476 * GB),
        drive(r"X:\", "Backup", DriveKind::Fixed, 1_300 * GB, 1_863 * GB),
        drive(r"Y:\", "USB", DriveKind::Removable, 51 * GB, 58 * GB),
    ]
}

pub fn load_system() -> Result<SystemInfo, Message> {
    let root = sandbox();
    for folder in ["home", "remotes"].map(|name| root.join(name)) {
        if folder.exists() {
            fs::remove_dir_all(folder)?;
        }
    }
    Ok(create_sandbox(&root)?)
}

pub fn load_new_system() -> Result<SystemInfo, Message> {
    Ok(create_fresh_pc(&sandbox())?)
}

/// The made-up PC gets another Windows after every copy.
pub fn windows_installed_at() -> Option<u32> {
    None
}

pub fn load_drives() -> Vec<DriveChoice> {
    let system_drive: String = sandbox().to_string_lossy().chars().take(2).collect();
    list_made_up_drives(&system_drive).map(|drive| DriveChoice::new(drive, &system_drive)).into()
}

pub fn list_copy_drives() -> Vec<PathBuf> {
    DRIVES.map(|(_, name)| sandbox().join(name)).into()
}

pub fn place_copy(destination: String) -> String {
    let folder =
        DRIVES.iter().find_map(|(root, name)| Some(sandbox().join(name).join(destination.strip_prefix(root)?)));
    folder.map_or(destination, |folder| folder.to_string_lossy().into_owned())
}

pub fn settings_folder(_app: &AppHandle) -> Result<PathBuf, String> {
    Ok(sandbox())
}
