use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, PoisonError};

use crate::backup::create_folder;
use crate::files::measure::measure_folder;
use crate::files::move_file::move_file;
use crate::files::paths::drive_of;
use crate::files::paths::is_inside;
use crate::wide::to_verbatim;

const REPLACED: &str = "wipecheck-replaced-";
const SETTINGS: &str = "Settings";

/// Takes the files that are replaced. They stay on their drive, so moving them costs neither time nor space.
pub struct Aside {
    home: PathBuf,
    /// One folder for every drive, made when the first file comes.
    folders: Mutex<BTreeMap<String, PathBuf>>,
}

impl Aside {
    pub fn new(home: &Path) -> Self {
        Self { home: home.to_owned(), folders: Mutex::default() }
    }

    fn folder_for(&self, drive: String) -> io::Result<PathBuf> {
        let mut folders = self.folders.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(folder) = folders.get(&drive) {
            return Ok(folder.clone());
        }
        let root = PathBuf::from(format!(r"{drive}\"));
        let parent = if is_inside(&self.home, &root) { &self.home } else { &root };
        let folder = create_folder(parent, REPLACED)?;
        folders.insert(drive, folder.clone());
        Ok(folder)
    }

    /// Moves a file or a folder and returns its new place, which repeats the old one. Without the long form of the path
    /// Windows takes `a.` for `a`, and one of them would replace the other.
    pub fn take(&self, path: &Path) -> io::Result<PathBuf> {
        let drive = drive_of(path).ok_or(ErrorKind::InvalidInput)?;
        let inside: PathBuf = path.components().skip(2).collect();
        let place = to_verbatim(&self.folder_for(drive.clone())?.join(drive.trim_end_matches(':')).join(inside));
        fs::create_dir_all(place.parent().unwrap_or(&place))?;
        move_file(path, &place)?;
        Ok(place)
    }

    /// Keeps something that was in no file.
    pub fn keep(&self, name: &str, content: &[u8]) -> io::Result<()> {
        let drive = drive_of(&self.home).ok_or(ErrorKind::InvalidInput)?;
        let folder = self.folder_for(drive)?.join(SETTINGS);
        fs::create_dir_all(&folder)?;
        fs::write(folder.join(name), content)
    }

    /// The folders that got something. An undone move leaves an empty one.
    pub fn into_folders(self) -> Vec<PathBuf> {
        let folders = self.folders.into_inner().unwrap_or_else(PoisonError::into_inner);
        let has_files =
            |folder: &PathBuf| measure_folder(folder, &[], &AtomicBool::new(false)).is_ok_and(|size| size.files > 0);
        folders.into_values().filter(has_files).collect()
    }
}
