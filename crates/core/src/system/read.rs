use std::env;
use std::path::{Path, PathBuf};

use super::bitlocker::encrypted_drives;
use super::drives::{is_beside_windows, list_drives, list_fixed_roots, read_fixed_drive, system_drive};
use super::registry::{installed_apps, one_drive_roots, read_steam, windows_installed_at, wsl_distros};
use super::{NamedPath, Neighbour, SystemInfo};
use crate::backup::check_drive;
use crate::cloud::UploadMarks;
use crate::files::paths::{drive_of, is_same_path};
use crate::files::probe::read_json;
use crate::message::Message;
use crate::restore::USUAL_FOLDER;
use crate::settings::{Networks, Registry, SettingsSource, Tasks};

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

/// The link to it cannot be opened as a file, so only the link itself is looked at.
fn find_winget(local: &Path) -> Option<PathBuf> {
    let program = local.join(r"Microsoft\WindowsApps\winget.exe");
    program.symlink_metadata().is_ok().then_some(program)
}

fn program_folders() -> Vec<PathBuf> {
    ["ProgramFiles", "ProgramFiles(x86)"].iter().filter_map(env::var_os).map(PathBuf::from).collect()
}

fn settings() -> SettingsSource {
    let windows = env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    SettingsSource {
        registry: Registry::User,
        networks: Networks::Windows,
        tasks: Tasks::Windows,
        hosts: windows.join(r"System32\drivers\etc\hosts"),
    }
}

/// Also on USB sticks and network drives, where the scan does not look.
fn copy_places() -> Vec<PathBuf> {
    let system_drive = system_drive();
    let roots = list_drives().into_iter().map(|drive| drive.root);
    let safe = roots.filter(|root| check_drive(root, &system_drive).is_ok());
    safe.flat_map(|root| [root.join(USUAL_FOLDER), root]).collect()
}

pub fn read_system_info() -> Result<SystemInfo, Message> {
    let home = dirs::home_dir().ok_or(Message::HomeUnknown)?;
    let local = dirs::data_local_dir().unwrap_or_else(|| home.join("AppData").join("Local"));
    let roaming = dirs::data_dir().unwrap_or_else(|| home.join("AppData").join("Roaming"));
    let roots = list_fixed_roots();
    let opened: Vec<_> = roots.iter().filter_map(|root| read_fixed_drive(root)).collect();
    let closed_drives = roots.iter().filter(|root| !opened.iter().any(|drive| drive.root == **root)).cloned().collect();
    let system_drive = system_drive();
    let size_of =
        |root: &Path| opened.iter().find(|drive| is_same_path(&drive.root, root)).map(|drive| drive.total_bytes);
    let windows_bytes = size_of(Path::new(&system_drive));
    let is_google =
        |root: &Path| opened.iter().any(|drive| drive.label == GOOGLE_DRIVE_LABEL && is_same_path(&drive.root, root));
    let (mut beside_windows, mut unknown_disks) = (Vec::new(), Vec::new());
    for root in roots.iter().filter(|root| !is_same_path(root, Path::new(&system_drive)) && !is_google(root)) {
        let Some(drive) = drive_of(root) else { continue };
        match is_beside_windows(root) {
            Some(true) => beside_windows.push(Neighbour { drive, total_bytes: size_of(root) }),
            Some(false) => {}
            None => unknown_disks.push(drive),
        }
    }
    let (google_drives, drives): (Vec<_>, Vec<_>) =
        opened.into_iter().partition(|drive| drive.label == GOOGLE_DRIVE_LABEL);

    let mut cloud_roots = one_drive_roots();
    cloud_roots.extend(dropbox_roots(&local));
    cloud_roots.extend(google_drives.into_iter().map(|drive| NamedPath::new(GOOGLE_DRIVE_LABEL, drive.root)));

    Ok(SystemInfo {
        installed_at: windows_installed_at(),
        folders: personal_folders(&home),
        winget: find_winget(&local),
        home,
        roaming,
        local,
        system_drive,
        drives,
        closed_drives,
        encrypted_drives: encrypted_drives(roots),
        beside_windows,
        unknown_disks,
        windows_bytes,
        cloud_roots,
        uploads: UploadMarks::Windows,
        apps: installed_apps(),
        wsl_distros: wsl_distros(),
        steam: read_steam(),
        program_folders: program_folders(),
        copy_places: copy_places(),
        settings: settings(),
    })
}
