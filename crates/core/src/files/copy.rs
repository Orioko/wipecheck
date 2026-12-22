use std::fs::{self, ReadDir};
use std::io;
use std::os::windows::fs::FileTypeExt;
use std::path::{Path, PathBuf};

use rayon::prelude::*;

use super::excluded::ExcludedFolders;

/// Returns how many files and folders could not be copied.
pub fn copy_folder(source: &Path, target: &Path, exclude: &[PathBuf]) -> io::Result<u64> {
    let entries = fs::read_dir(source)?;
    fs::create_dir_all(target)?;
    Ok(copy_entries(entries, target, &ExcludedFolders::new(exclude)))
}

fn copy_entries(entries: ReadDir, target: &Path, excluded: &ExcludedFolders) -> u64 {
    let entries: Vec<_> = entries.collect();
    entries
        .into_par_iter()
        .map(|entry| {
            let Ok((entry, kind)) = entry.and_then(|entry| entry.file_type().map(|kind| (entry, kind))) else {
                return 1;
            };
            let source = entry.path();
            let copy = target.join(entry.file_name());
            let is_broken_link = kind.is_symlink_file() && !source.exists();
            if (kind.is_file() || kind.is_symlink_file()) && !is_broken_link {
                u64::from(fs::copy(source, copy).is_err())
            } else if kind.is_dir() && !excluded.contains(&entry.file_name().to_string_lossy(), &source) {
                copy_nested(&source, &copy, excluded)
            } else {
                0
            }
        })
        .sum()
}

fn copy_nested(source: &Path, target: &Path, excluded: &ExcludedFolders) -> u64 {
    match fs::read_dir(source).and_then(|entries| fs::create_dir(target).map(|()| entries)) {
        Ok(entries) => copy_entries(entries, target, excluded),
        Err(_) => 1,
    }
}

pub fn copy_files(root: &Path, files: &[PathBuf], target: &Path) -> io::Result<()> {
    for file in files {
        let copy = target.join(file.strip_prefix(root).map_err(io::Error::other)?);
        fs::create_dir_all(copy.parent().unwrap_or(target))?;
        fs::copy(file, copy)?;
    }
    Ok(())
}
