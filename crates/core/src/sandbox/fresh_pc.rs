use std::fs;
use std::io;
use std::path::Path;

use super::put;
use super::settings::create_new_settings;
use super::winget::create_winget;
use crate::cloud::UploadMarks;
use crate::system::{NamedPath, Steam, SystemInfo};

/// The same PC after Windows was installed again: the user has another name, OneDrive holds the desktop, and some
/// programs have already made files of their own. What is there stays, so a second call only describes the PC.
pub fn create_fresh_pc(root: &Path) -> io::Result<SystemInfo> {
    let home = root.join("new-home");
    let roaming = home.join(r"AppData\Roaming");
    let local = home.join(r"AppData\Local");
    let one_drive = home.join("OneDrive");
    let chrome = local.join(r"Google\Chrome\User Data\Default");
    let desktop = one_drive.join("Desktop");
    let folders = ["Documents", "Downloads", "Pictures"].map(|name| NamedPath::new(name, home.join(name)));
    if !home.exists() {
        for folder in [&roaming, &desktop].into_iter().chain(folders.iter().map(|folder| &folder.path)) {
            fs::create_dir_all(folder)?;
        }
        put(chrome.join("Preferences"), "{}")?;
        put(chrome.join("Bookmarks"), "{}")?;
        put(home.join(".gitconfig"), "new\n")?;
    }

    Ok(SystemInfo {
        installed_at: Some(2),
        folders: [NamedPath::new("Desktop", desktop)].into_iter().chain(folders).collect(),
        cloud_roots: vec![NamedPath::new("OneDrive", one_drive)],
        uploads: UploadMarks::Waiting(Vec::new()),
        apps: Vec::new(),
        system_drive: root.to_string_lossy().chars().take(2).collect(),
        drives: Vec::new(),
        closed_drives: Vec::new(),
        encrypted_drives: Vec::new(),
        beside_windows: Vec::new(),
        unknown_disks: Vec::new(),
        windows_bytes: None,
        wsl_distros: Vec::new(),
        steam: Some(root.join("New Steam")).filter(|folder| folder.is_dir()).map(Steam::at),
        winget: Some(create_winget(root)?),
        program_folders: Vec::new(),
        copy_places: vec![root.join("backup")],
        settings: create_new_settings(root)?,
        home,
        roaming,
        local,
    })
}
