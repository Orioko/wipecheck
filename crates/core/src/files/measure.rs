use std::fs::{self, ReadDir};
use std::io;
use std::ops::Add;
use std::os::windows::fs::FileTypeExt;
use std::path::{Path, PathBuf};

use rayon::prelude::*;

use super::excluded::ExcludedFolders;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FolderSize {
    pub files: u64,
    pub bytes: u64,
    pub linked_bytes: u64,
    pub unreadable: u64,
}

impl Add for FolderSize {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            files: self.files + other.files,
            bytes: self.bytes + other.bytes,
            linked_bytes: self.linked_bytes + other.linked_bytes,
            unreadable: self.unreadable + other.unreadable,
        }
    }
}

const UNREADABLE: FolderSize = FolderSize { files: 0, bytes: 0, linked_bytes: 0, unreadable: 1 };

/// Sizes come from folder listings, so files are never opened and cloud files are not downloaded.
/// Links to files count with the size of their target, because a copy stores the content.
pub fn measure_folder(folder: &Path, exclude: &[PathBuf]) -> io::Result<FolderSize> {
    Ok(measure_entries(fs::read_dir(folder)?, &ExcludedFolders::new(exclude)))
}

/// Files that disappeared since they were listed count as unreadable.
pub fn measure_paths(paths: &[PathBuf], exclude: &[PathBuf]) -> FolderSize {
    let measure = |path: &PathBuf| match fs::metadata(path) {
        Ok(info) if info.is_file() => FolderSize { files: 1, bytes: info.len(), ..FolderSize::default() },
        Ok(_) => measure_folder(path, exclude).unwrap_or(UNREADABLE),
        Err(_) => UNREADABLE,
    };
    paths.par_iter().map(measure).reduce(FolderSize::default, Add::add)
}

fn measure_entries(entries: ReadDir, excluded: &ExcludedFolders) -> FolderSize {
    let mut size = FolderSize::default();
    let mut folders = Vec::new();
    for entry in entries {
        let Ok((entry, kind)) = entry.and_then(|entry| entry.file_type().map(|kind| (entry, kind))) else {
            size = size + UNREADABLE;
            continue;
        };
        if kind.is_file() {
            size.files += 1;
            size.bytes += entry.metadata().map_or(0, |info| info.len());
        } else if kind.is_symlink_file() {
            if let Ok(target) = fs::metadata(entry.path()) {
                size.files += 1;
                size.bytes += target.len();
                size.linked_bytes += target.len();
            }
        } else if kind.is_dir() {
            let path = entry.path();
            if !excluded.contains(&entry.file_name().to_string_lossy(), &path) {
                folders.push(path);
            }
        }
    }
    let nested = folders
        .par_iter()
        .map(|folder| fs::read_dir(folder).map_or(UNREADABLE, |entries| measure_entries(entries, excluded)))
        .reduce(FolderSize::default, Add::add);
    size + nested
}
