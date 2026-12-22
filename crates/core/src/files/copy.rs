use std::fs::{self, DirEntry};
use std::io;
use std::os::windows::fs::FileTypeExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use rayon::prelude::*;

use super::copy_file::copy_file;
use super::excluded::ExcludedFolders;
use super::monitor::CopyMonitor;
use crate::model::FailedFile;

struct CopyTask<'a> {
    excluded: ExcludedFolders,
    monitor: &'a CopyMonitor<'a>,
    failed: Mutex<Vec<FailedFile>>,
}

impl CopyTask<'_> {
    fn fail(&self, path: &Path, error: &io::Error) {
        if !self.monitor.is_cancelled() {
            let failed = FailedFile { path: path.to_string_lossy().into_owned(), error: error.to_string() };
            self.failed.lock().unwrap_or_else(PoisonError::into_inner).push(failed);
        }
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
        if (kind.is_file() || kind.is_symlink_file()) && !is_broken_link {
            self.copy_file(&source, &target);
        } else if kind.is_dir() && !self.excluded.contains(&entry.file_name().to_string_lossy(), &source) {
            self.copy_folder(&source, &target);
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

/// Copies files and folders with their place inside `root`. Returns what could not be copied.
pub fn copy_paths(
    root: &Path,
    paths: &[PathBuf],
    exclude: &[PathBuf],
    target: &Path,
    monitor: &CopyMonitor,
) -> Vec<FailedFile> {
    let task = CopyTask { excluded: ExcludedFolders::new(exclude), monitor, failed: Mutex::new(Vec::new()) };
    for path in paths {
        task.copy_item(path, &target.join(path.strip_prefix(root).unwrap_or(path)));
    }
    let mut failed = task.failed.into_inner().unwrap_or_else(PoisonError::into_inner);
    failed.sort_by(|left, right| left.path.cmp(&right.path));
    failed
}
