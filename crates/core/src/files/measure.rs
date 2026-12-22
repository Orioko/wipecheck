use std::fs::{self, ReadDir};
use std::io;
use std::ops::Add;
use std::os::windows::fs::FileTypeExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use rayon::prelude::*;

use super::excluded::ExcludedFolders;
use super::links::target_outside;
use super::skipped::is_made_by_windows;
use crate::wide::to_verbatim;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FolderSize {
    pub files: u64,
    pub bytes: u64,
    pub linked_bytes: u64,
    pub unreadable: u64,
    /// Links to folders in other places, which are not followed.
    pub links: u64,
    /// The time of the newest file.
    pub changed: Option<SystemTime>,
}

impl Add for FolderSize {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            files: self.files + other.files,
            bytes: self.bytes + other.bytes,
            linked_bytes: self.linked_bytes + other.linked_bytes,
            unreadable: self.unreadable + other.unreadable,
            links: self.links + other.links,
            changed: self.changed.max(other.changed),
        }
    }
}

const UNREADABLE: FolderSize =
    FolderSize { files: 0, bytes: 0, linked_bytes: 0, unreadable: 1, links: 0, changed: None };

/// Sizes come from folder listings, so files are never opened and cloud files are not downloaded.
/// Links to files count with the size of their target, because a copy stores the content.
/// A cancelled measuring returns a part of the size, which nobody should use.
pub fn measure_folder(folder: &Path, exclude: &[PathBuf], is_cancelled: &AtomicBool) -> io::Result<FolderSize> {
    let entries = fs::read_dir(to_verbatim(folder))?;
    let root = fs::canonicalize(folder).unwrap_or_else(|_| folder.to_owned());
    Ok(Measuring { roots: &[root], excluded: &ExcludedFolders::new(exclude), is_cancelled }.measure(folder, entries))
}

/// Files that disappeared since they were listed count as unreadable.
pub fn measure_paths(paths: &[PathBuf], exclude: &[PathBuf], is_cancelled: &AtomicBool) -> FolderSize {
    let measure = |path: &PathBuf| match fs::metadata(path) {
        Ok(info) if info.is_file() => {
            FolderSize { files: 1, bytes: info.len(), changed: info.modified().ok(), ..FolderSize::default() }
        }
        Ok(_) => measure_folder(path, exclude, is_cancelled).unwrap_or(UNREADABLE),
        Err(_) => UNREADABLE,
    };
    paths.par_iter().map(measure).reduce(FolderSize::default, Add::add)
}

struct Measuring<'a> {
    roots: &'a [PathBuf],
    excluded: &'a ExcludedFolders,
    is_cancelled: &'a AtomicBool,
}

impl Measuring<'_> {
    fn measure(&self, folder: &Path, entries: ReadDir) -> FolderSize {
        let mut size = FolderSize::default();
        let mut folders = Vec::new();
        if self.is_cancelled.load(Ordering::Relaxed) {
            return size;
        }
        for entry in entries {
            let Ok((entry, kind)) = entry.and_then(|entry| entry.file_type().map(|kind| (entry, kind))) else {
                size = size + UNREADABLE;
                continue;
            };
            let path = folder.join(entry.file_name());
            if kind.is_file() {
                if is_made_by_windows(&entry.file_name().to_string_lossy()) {
                    continue;
                }
                size.files += 1;
                if let Ok(info) = entry.metadata() {
                    size.bytes += info.len();
                    size.changed = size.changed.max(info.modified().ok());
                }
            } else if kind.is_symlink_file() {
                if let Ok(target) = fs::metadata(&path) {
                    size.files += 1;
                    size.bytes += target.len();
                    size.linked_bytes += target.len();
                }
            } else if self.excluded.contains(&entry.file_name().to_string_lossy(), &path) {
                continue;
            } else if kind.is_dir() {
                folders.push(path);
            } else if kind.is_symlink_dir() && target_outside(&entry, self.roots).is_some() {
                size.links += 1;
            }
        }
        let nested = folders
            .par_iter()
            .map(|folder| fs::read_dir(to_verbatim(folder)).map_or(UNREADABLE, |entries| self.measure(folder, entries)))
            .reduce(FolderSize::default, Add::add);
        size + nested
    }
}
