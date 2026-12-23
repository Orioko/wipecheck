use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tauri::AppHandle;
use wipecheck_core::Message;
use wipecheck_core::sandbox::{create_fresh_pc, create_sandbox};
use wipecheck_core::system::drives::DriveKind;
use wipecheck_core::system::{Drive, Neighbour, SystemInfo};

use crate::drives::DriveChoice;
use crate::state::lock;

const GB: u64 = 1 << 30;
/// The made-up drives are folders of the sandbox.
const DRIVES: [(&str, &str); 3] = [(r"X:\", "drive-x"), (r"Y:\", "drive-y"), (BESIDE_WINDOWS, "drive-z")];
const BESIDE_WINDOWS: &str = r"Z:\";
const BESIDE_BYTES: u64 = 1_700 * GB;
const WINDOWS_BYTES: u64 = 476 * GB;

fn sandbox() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).with_file_name(".sandbox")
}

fn list_made_up_drives(system_drive: &str) -> [Drive; 4] {
    let drive = |root: &str, label: &str, kind, free, total| Drive {
        is_portable: kind == DriveKind::Removable,
        is_beside_windows: Some(root == BESIDE_WINDOWS),
        root: root.into(),
        label: label.to_owned(),
        kind,
        free_bytes: free,
        total_bytes: total,
    };
    [
        drive(&format!("{system_drive}\\"), "System", DriveKind::Fixed, 120 * GB, WINDOWS_BYTES),
        drive(r"X:\", "Backup", DriveKind::Fixed, 1_300 * GB, 1_863 * GB),
        drive(BESIDE_WINDOWS, "Data", DriveKind::Fixed, 1_500 * GB, BESIDE_BYTES),
        drive(r"Y:\", "USB", DriveKind::Removable, 51 * GB, 58 * GB),
    ]
}

/// Another scan finds the same PC, so it can be compared with the last copy.
pub fn load_system() -> Result<SystemInfo, Message> {
    static SYSTEM: Mutex<Option<SystemInfo>> = Mutex::new(None);
    let mut known = lock(&SYSTEM);
    if let Some(system) = &*known {
        return Ok(system.clone());
    }
    let system = create_old_pc()?;
    *known = Some(system.clone());
    Ok(system)
}

fn create_old_pc() -> Result<SystemInfo, Message> {
    let root = sandbox();
    for folder in ["home", "remotes"].map(|name| root.join(name)) {
        if folder.exists() {
            fs::remove_dir_all(folder)?;
        }
    }
    let system = create_sandbox(&root)?;
    let beside = Neighbour { drive: "Z:".to_owned(), total_bytes: Some(BESIDE_BYTES) };
    let copy_places = list_copy_drives().iter().map(|drive| drive.join("wipecheck-backup")).collect();
    Ok(SystemInfo { beside_windows: vec![beside], windows_bytes: Some(WINDOWS_BYTES), copy_places, ..system })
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
