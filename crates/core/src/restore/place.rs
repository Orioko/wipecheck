use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::backup::Entry;
use crate::files::paths::{base_name, drive_of, is_same_path};
use crate::files::resolve::resolve;
use crate::files::skipped::is_system_folder;
use crate::message::Message;
use crate::steam::STEAM;
use crate::system::{Pc, SystemInfo};

const SHARED_USERS: [&str; 4] = ["all users", "default", "default user", "public"];

/// Where the files of drives go that this PC does not have. The key is a letter with a colon.
pub type MovedDrives = BTreeMap<String, PathBuf>;

/// The folder of the user by a path in it.
pub fn find_old_home(path: &Path) -> Option<PathBuf> {
    drive_of(path)?;
    let mut parts = path.components();
    let start: PathBuf = parts.by_ref().take(2).collect();
    let (users, user) = (parts.next()?.as_os_str(), parts.next()?.as_os_str());
    let is_person = !SHARED_USERS.contains(&user.to_string_lossy().to_lowercase().as_str());
    (users.eq_ignore_ascii_case("users") && is_person).then(|| start.join(users).join(user))
}

/// Copies made before version 0.3 do not say which folder the files belong to. It is the path of the item, or the folder
/// around it if the item is a single file.
pub fn root_of(entry: &Entry, files: &Path) -> PathBuf {
    let path = Path::new(&entry.original_path);
    if let Some(root) = &entry.root {
        return root.into();
    }
    let name = base_name(path);
    let is_name = |saved: &fs::DirEntry| saved.file_name().to_string_lossy().starts_with(&name);
    let is_only_it =
        fs::read_dir(files).is_ok_and(|mut saved| saved.all(|saved| saved.is_ok_and(|saved| is_name(&saved))));
    if is_only_it && files.join(&name).is_file() { path.parent().unwrap_or(path).to_owned() } else { path.to_owned() }
}

/// A drive that can be unplugged does not count, because its letter may belong to another one now. The files could even
/// end up on the drive with the copy, and this PC would have nothing.
pub fn stays_in_pc(drive: &str, system: &SystemInfo) -> bool {
    let is_it = |root: &Path| is_same_path(root, Path::new(drive));
    system.is_windows_drive(Path::new(drive))
        || system.drives.iter().any(|known| !known.is_portable && is_it(&known.root))
        || system.closed_drives.iter().any(|root| is_it(root))
}

pub struct Relocation<'a> {
    pub old: &'a Pc,
    pub new: &'a Pc,
    pub system: &'a SystemInfo,
    pub moved: &'a MovedDrives,
}

impl Relocation<'_> {
    /// The folder that takes the files of a drive which this PC does not have.
    pub fn folder_for(&self, drive: &str) -> PathBuf {
        let usual = || self.system.home.join(format!("Drive {}", drive.trim_end_matches(':')));
        self.moved.get(drive).cloned().unwrap_or_else(usual)
    }

    /// The same folder can be written in other ways, such as `C:\PROGRA~1`.
    fn belongs_to_windows(&self, folder: &Path) -> bool {
        let real = resolve(folder);
        let is_windows_drive = drive_of(&real).is_some_and(|drive| self.system.is_windows_drive(Path::new(&drive)));
        let first = real.components().nth(2);
        first.is_some_and(|part| is_system_folder(&part.as_os_str().to_string_lossy(), is_windows_drive))
    }

    /// Where a folder belongs on this PC. Other places than folders of the user have none.
    pub fn find(&self, folder: &Path) -> Result<PathBuf, Message> {
        let was_in_steam = self.old.folder_of(folder).is_some_and(|known| known.name == STEAM);
        /* Steam can be installed anywhere, and it looks only into its own folder. */
        if was_in_steam && self.new.folder(STEAM).is_none() {
            return Err(Message::SteamMissing);
        }
        self.find_place(folder).ok_or(Message::PlaceUnknown)
    }

    fn find_place(&self, folder: &Path) -> Option<PathBuf> {
        let drive = drive_of(folder)?;
        let parts: Vec<_> = folder.components().skip(2).collect();
        if !parts.iter().all(|part| matches!(part, Component::Normal(_))) {
            return None;
        }
        let known = self.old.folder_of(folder).and_then(|old| Some((&old.path, self.new.folder(&old.name)?)));
        if let Some((old, new)) = known {
            return Some(new.components().chain(parts.into_iter().skip(old.components().count() - 2)).collect());
        }
        if !stays_in_pc(&drive, self.system) {
            return Some(self.folder_for(&drive).components().chain(parts).collect());
        }
        (!self.belongs_to_windows(folder)).then(|| folder.components().collect())
    }
}
