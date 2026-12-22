use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

pub fn file_size(file: &Path) -> u64 {
    fs::metadata(file).map_or(0, |info| if info.is_file() { info.len() } else { 0 })
}

pub fn total_size(files: &[PathBuf]) -> u64 {
    files.iter().map(|file| file_size(file)).sum()
}

fn list(folder: &Path, wants_folders: bool) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else { return Vec::new() };
    entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| if wants_folders { kind.is_dir() } else { kind.is_file() }))
        .map(|entry| entry.path())
        .collect()
}

pub fn list_folders(folder: &Path) -> Vec<PathBuf> {
    list(folder, true)
}

pub fn list_files(folder: &Path) -> Vec<PathBuf> {
    list(folder, false)
}

pub fn read_json(file: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(file).ok()?).ok()
}
