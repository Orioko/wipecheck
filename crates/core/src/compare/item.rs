use std::collections::BTreeMap;
use std::fs::{self, DirEntry};
use std::io;
use std::os::windows::fs::FileTypeExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use rayon::prelude::*;

use super::version::{Listing, Version};
use crate::files::excluded::ExcludedFolders;
use crate::files::links::target_outside;
use crate::files::skipped::{is_empty_lock, is_made_by_windows};
use crate::model::SkippedLink;
use crate::wide::to_verbatim;

/// What a copy would do with an item now.
#[derive(Default)]
pub struct Differences {
    /// Files that are new or not the same as in the last copy.
    pub files: Vec<PathBuf>,
    /// Links to folders outside of the item. Their content is in no copy.
    pub links: Vec<SkippedLink>,
}

/// Goes through the same files as a copy would and notes those that the last copy does not have.
struct Walk<'a> {
    version: &'a Version<'a>,
    sources: Vec<PathBuf>,
    excluded: ExcludedFolders,
    is_cancelled: &'a AtomicBool,
    found: Mutex<Differences>,
}

impl Walk<'_> {
    fn note(&self, path: &Path) {
        self.found.lock().unwrap_or_else(PoisonError::into_inner).files.push(path.to_owned());
    }

    fn note_link(&self, link: &DirEntry, path: &Path) {
        if let Some(target) = target_outside(link, &self.sources) {
            let [path, target] = [path, &target].map(|path| path.to_string_lossy().into_owned());
            self.found.lock().unwrap_or_else(PoisonError::into_inner).links.push(SkippedLink { path, target });
        }
    }

    /// `around` is the folder that holds this one, unless the item starts here.
    fn visit_folder(&self, folder: &Path, around: Option<&Listing>) {
        let Ok(entries) = fs::read_dir(to_verbatim(folder)) else { return self.note(folder) };
        let listing = self.version.list(folder, around);
        entries.collect::<Vec<_>>().into_par_iter().for_each(|entry| self.visit_entry(entry, folder, &listing));
    }

    fn visit_entry(&self, entry: io::Result<DirEntry>, folder: &Path, listing: &Listing) {
        if self.is_cancelled.load(Ordering::Relaxed) {
            return;
        }
        let Ok((entry, kind)) = entry.and_then(|entry| entry.file_type().map(|kind| (entry, kind))) else {
            return self.note(folder);
        };
        let name = entry.file_name();
        let (path, text) = (folder.join(&name), name.to_string_lossy());
        if kind.is_file() || kind.is_symlink_file() {
            let is_broken_link = kind.is_symlink_file() && !path.exists();
            let is_worthless = is_broken_link || is_made_by_windows(&text) || is_empty_lock(&path);
            if !is_worthless && !self.version.has(&path, listing) {
                self.note(&path);
            }
            return;
        }
        if self.excluded.contains(&text, &path) {
            return;
        }
        if kind.is_dir() {
            self.visit_folder(&path, Some(listing));
        } else if kind.is_symlink_dir() {
            self.note_link(&entry, &path);
        }
    }

    /// Files of one folder. There can be thousands of them, and the folder is listed only once.
    fn visit_files(&self, folder: &Path, files: &[&PathBuf]) {
        let listing = self.version.list(folder, None);
        files.par_iter().filter(|file| !self.version.has(file, &listing)).for_each(|file| self.note(file));
    }
}

pub fn find_differences(
    paths: &[PathBuf],
    exclude: &[PathBuf],
    version: &Version,
    is_cancelled: &AtomicBool,
) -> Differences {
    let (folders, files): (Vec<_>, Vec<_>) = paths.iter().partition(|path| path.is_dir());
    let mut neighbours: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for file in files {
        neighbours.entry(file.parent().unwrap_or(Path::new(""))).or_default().push(file);
    }
    let walk = Walk {
        version,
        sources: folders.iter().filter_map(|folder| fs::canonicalize(folder).ok()).collect(),
        excluded: ExcludedFolders::new(exclude),
        is_cancelled,
        found: Mutex::default(),
    };
    folders.par_iter().for_each(|folder| walk.visit_folder(folder, None));
    neighbours.par_iter().for_each(|(folder, files)| walk.visit_files(folder, files));
    let mut found = walk.found.into_inner().unwrap_or_else(PoisonError::into_inner);
    found.files.sort();
    found.links.sort_by(|one, other| one.path.cmp(&other.path));
    found
}
