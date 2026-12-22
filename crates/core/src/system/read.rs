use std::path::{Path, PathBuf};

use super::bitlocker::encrypted_drives;
use super::drives::{list_fixed_roots, read_fixed_drive, system_drive};
use super::registry::{installed_apps, one_drive_roots, windows_installed_at, wsl_distros};
use super::{NamedPath, SystemInfo};
use crate::files::probe::read_json;
use crate::message::Message;

const GOOGLE_DRIVE_LABEL: &str = "Google Drive";

fn dropbox_roots(local: &Path) -> Vec<NamedPath> {
    let info = read_json(&local.join("Dropbox").join("info.json"));
    let Some(accounts) = info.as_ref().and_then(|info| info.as_object()) else { return Vec::new() };
    accounts.values().filter_map(|account| Some(NamedPath::new("Dropbox", account["path"].as_str()?))).collect()
}

fn personal_folders(home: &Path) -> Vec<NamedPath> {
    let known: [(&str, Option<PathBuf>); 6] = [
        ("Desktop", dirs::desktop_dir()),
        ("Documents", dirs::document_dir()),
        ("Downloads", dirs::download_dir()),
        ("Pictures", dirs::picture_dir()),
        ("Videos", dirs::video_dir()),
        ("Music", dirs::audio_dir()),
    ];
    known.into_iter().map(|(name, path)| NamedPath::new(name, path.unwrap_or_else(|| home.join(name)))).collect()
}

pub fn read_system_info() -> Result<SystemInfo, Message> {
    let home = dirs::home_dir().ok_or(Message::HomeUnknown)?;
    let local = dirs::data_local_dir().unwrap_or_else(|| home.join("AppData").join("Local"));
    let roaming = dirs::data_dir().unwrap_or_else(|| home.join("AppData").join("Roaming"));
    let roots = list_fixed_roots();
    let opened: Vec<_> = roots.iter().filter_map(|root| read_fixed_drive(root)).collect();
    let closed_drives = roots.iter().filter(|root| !opened.iter().any(|drive| drive.root == **root)).cloned().collect();
    let (google_drives, drives): (Vec<_>, Vec<_>) =
        opened.into_iter().partition(|drive| drive.label == GOOGLE_DRIVE_LABEL);

    let mut cloud_roots = one_drive_roots();
    cloud_roots.extend(dropbox_roots(&local));
    cloud_roots.extend(google_drives.into_iter().map(|drive| NamedPath::new(GOOGLE_DRIVE_LABEL, drive.root)));

    Ok(SystemInfo {
        installed_at: windows_installed_at(),
        folders: personal_folders(&home),
        home,
        roaming,
        local,
        system_drive: system_drive(),
        drives,
        closed_drives,
        encrypted_drives: encrypted_drives(roots),
        cloud_roots,
        apps: installed_apps(),
        wsl_distros: wsl_distros(),
    })
}
