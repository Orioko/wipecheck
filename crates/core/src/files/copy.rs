use std::fs::{self, DirEntry};
use std::io;
use std::os::windows::fs::{FileTypeExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use rayon::prelude::*;

use super::copy_file::copy_file;
use super::excluded::ExcludedFolders;
use super::monitor::CopyMonitor;
use super::paths::is_same_or_inside;
use crate::model::{FailedFile, SkippedLink};

/// Old programs look for `My Music` and the like through hidden links that Windows makes itself.
const HIDDEN_SYSTEM: u32 = 0x2 | 0x4;

#[derive(Default)]
pub struct CopyOutcome {
    pub failed: Vec<FailedFile>,
    /// Links to folders outside of what was copied. Their content is not in the copy.
    pub links: Vec<SkippedLink>,
}

struct CopyTask<'a> {
    sources: Vec<PathBuf>,
    excluded: ExcludedFolders,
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

    fn note_link(&self, link: &DirEntry) {
        let is_made_by_windows =
            link.metadata().is_ok_and(|info| info.file_attributes() & HIDDEN_SYSTEM == HIDDEN_SYSTEM);
        let Ok(target) = fs::canonicalize(link.path()) else { return };
        if is_made_by_windows || self.sources.iter().any(|source| is_same_or_inside(&target, source)) {
            return;
        }
        let target = target.to_string_lossy().trim_start_matches(r"\\?\").to_owned();
        let link = SkippedLink { path: link.path().to_string_lossy().into_owned(), target };
        self.outcome.lock().unwrap_or_else(PoisonError::into_inner).links.push(link);
    }

    fn copy_file(&self, source: &Path, target: &Path) {
        if let Err(error) = copy_file(source, target, self.monitor) {
            self.fail(source, &error);
        }
    }

    fn copy_folder(&self, source: &Path, target: &Path) {
        let entries = fs::read_dir(source).and_then(|entries| fs::create_dir_all(target).map(|()| entries));
        match entries {
            Ok(entries) => entries.collect::<Vec<_>>().into_par_iter().for_each(|entry| match entry {
                Ok(entry) => self.copy_entry(&entry, target),
                Err(error) => self.fail(source, &error),
            }),
            Err(error) => self.fail(source, &error),
        }
    }

    fn copy_entry(&self, entry: &DirEntry, target: &Path) {
        if self.monitor.is_cancelled() {
            return;
        }
        let source = entry.path();
        let target = target.join(entry.file_name());
        let kind = match entry.file_type() {
            Ok(kind) => kind,
            Err(error) => return self.fail(&source, &error),
        };
        let is_broken_link = kind.is_symlink_file() && !source.exists();
        if kind.is_file() || kind.is_symlink_file() {
            if !is_broken_link {
                self.copy_file(&source, &target);
            }
            return;
        }
        if self.excluded.contains(&entry.file_name().to_string_lossy(), &source) {
            return;
        }
        if kind.is_dir() {
            self.copy_folder(&source, &target);
        } else if kind.is_symlink_dir() {
            self.note_link(entry);
        }
    }

    fn copy_item(&self, source: &Path, target: &Path) {
        if source.is_dir() {
            return self.copy_folder(source, target);
        }
        match fs::create_dir_all(target.parent().unwrap_or(target)) {
            Ok(()) => self.copy_file(source, target),
            Err(error) => self.fail(source, &error),
        }
    }
}

/// Copies files and folders with their place inside `root`.
pub fn copy_paths(
    root: &Path,
    paths: &[PathBuf],
    exclude: &[PathBuf],
    target: &Path,
    monitor: &CopyMonitor,
) -> CopyOutcome {
    let task = CopyTask {
        sources: paths.iter().filter_map(|path| fs::canonicalize(path).ok()).collect(),
        excluded: ExcludedFolders::new(exclude),
        monitor,
        outcome: Mutex::default(),
    };
    for path in paths {
        task.copy_item(path, &target.join(path.strip_prefix(root).unwrap_or(path)));
    }
    let mut outcome = task.outcome.into_inner().unwrap_or_else(PoisonError::into_inner);
    outcome.failed.sort_by(|left, right| left.path.cmp(&right.path));
    outcome.links.sort_by(|left, right| left.path.cmp(&right.path));
    outcome
}
