use std::fs::{self, DirEntry};
use std::io;
use std::os::windows::fs::FileTypeExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use rayon::prelude::*;

use super::checked_copy::copy_checked;
use super::checksum::Checksum;
use super::excluded::ExcludedFolders;
use super::links::target_outside;
use super::monitor::CopyMonitor;
use super::skipped::is_empty_lock;
use crate::model::{FailedFile, SkippedLink};
use crate::vault::{Key, seal_checked, sealed_folder, sealed_path};
use crate::wide::to_verbatim;

#[derive(Default)]
pub struct CopyOutcome {
    pub failed: Vec<FailedFile>,
    /// Links to folders outside of what was copied. Their content is not in the copy.
    pub links: Vec<SkippedLink>,
    /// The files in the copy, all of them checked.
    pub checksums: Vec<(PathBuf, Checksum)>,
}

struct CopyTask<'a> {
    sources: Vec<PathBuf>,
    excluded: ExcludedFolders,
    key: Option<&'a Key>,
    monitor: &'a CopyMonitor<'a>,
    outcome: Mutex<CopyOutcome>,
}

impl CopyTask<'_> {
    fn fail(&self, path: &Path, error: &io::Error) {
        if !self.monitor.is_cancelled() {
            let failed = FailedFile { path: path.to_string_lossy().into_owned(), error: error.into() };
            self.outcome.lock().unwrap_or_else(PoisonError::into_inner).failed.push(failed);
        }
    }

    fn note_link(&self, link: &DirEntry, path: &Path) {
        let Some(target) = target_outside(link, &self.sources) else { return };
        let target = target.to_string_lossy().into_owned();
        let link = SkippedLink { path: path.to_string_lossy().into_owned(), target };
        self.outcome.lock().unwrap_or_else(PoisonError::into_inner).links.push(link);
    }

    fn copy_file(&self, source: &Path, target: &Path) {
        let copied = match self.key {
            Some(key) => {
                let target = sealed_path(target);
                seal_checked(source, &target, key, self.monitor).map(|checksum| (target, checksum))
            }
            None => copy_checked(source, target, self.monitor).map(|checksum| (target.to_owned(), checksum)),
        };
        match copied {
            Ok(copied) => self.outcome.lock().unwrap_or_else(PoisonError::into_inner).checksums.push(copied),
            Err(_) if is_empty_lock(source) => {}
            Err(error) => self.fail(source, &error),
        }
    }

    /// The place of a folder in the copy. `inside` is its path in the folder of the item.
    fn place_folder(&self, target: &Path, inside: &Path) -> PathBuf {
        target.join(if self.key.is_some() { sealed_folder(inside) } else { inside.to_owned() })
    }

    fn copy_folder(&self, source: &Path, target: &Path) {
        /* Windows drops a dot at the end of a name and would read another folder. */
        let entries = fs::read_dir(to_verbatim(source));
        let entries = entries.and_then(|entries| fs::create_dir_all(to_verbatim(target)).map(|()| entries));
        match entries {
            Ok(entries) => entries.collect::<Vec<_>>().into_par_iter().for_each(|entry| match entry {
                Ok(entry) => self.copy_entry(&entry, source, target),
                Err(error) => self.fail(source, &error),
            }),
            Err(error) => self.fail(source, &error),
        }
    }

    fn copy_entry(&self, entry: &DirEntry, folder: &Path, target: &Path) {
        if self.monitor.is_cancelled() {
            return;
        }
        let name = entry.file_name();
        let source = folder.join(&name);
        let kind = match entry.file_type() {
            Ok(kind) => kind,
            Err(error) => return self.fail(&source, &error),
        };
        let is_broken_link = kind.is_symlink_file() && !source.exists();
        if kind.is_file() || kind.is_symlink_file() {
            if !is_broken_link {
                self.copy_file(&source, &target.join(&name));
            }
            return;
        }
        if self.excluded.contains(&name.to_string_lossy(), &source) {
            return;
        }
        if kind.is_dir() {
            self.copy_folder(&source, &self.place_folder(target, name.as_ref()));
        } else if kind.is_symlink_dir() {
            self.note_link(entry, &source);
        }
    }

    /// `inside` is the path of the source in the folder of the item.
    fn copy_item(&self, source: &Path, target: &Path, inside: &Path) {
        if source.is_dir() {
            return self.copy_folder(source, &self.place_folder(target, inside));
        }
        let folder = self.place_folder(target, inside.parent().unwrap_or(Path::new("")));
        match fs::create_dir_all(&folder) {
            Ok(()) => self.copy_file(source, &folder.join(inside.file_name().unwrap_or_default())),
            Err(error) => self.fail(source, &error),
        }
    }
}

/// Copies files and folders with their place inside `root`, and encrypts them if there is a key.
pub fn copy_paths(
    root: &Path,
    paths: &[PathBuf],
    exclude: &[PathBuf],
    target: &Path,
    key: Option<&Key>,
    monitor: &CopyMonitor,
) -> CopyOutcome {
    let task = CopyTask {
        sources: paths.iter().filter(|path| path.is_dir()).filter_map(|path| fs::canonicalize(path).ok()).collect(),
        excluded: ExcludedFolders::new(exclude),
        key,
        monitor,
        outcome: Mutex::default(),
    };
    paths.par_iter().for_each(|path| task.copy_item(path, target, path.strip_prefix(root).unwrap_or(path)));
    let mut outcome = task.outcome.into_inner().unwrap_or_else(PoisonError::into_inner);
    outcome.failed.sort_by(|left, right| left.path.cmp(&right.path));
    outcome.links.sort_by(|left, right| left.path.cmp(&right.path));
    outcome.checksums.sort();
    outcome
}
