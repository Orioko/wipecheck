use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::paths::path_key;
use super::skipped::is_regenerable;

pub struct ExcludedFolders(HashSet<String>);

impl ExcludedFolders {
    pub fn new(folders: &[PathBuf]) -> Self {
        Self(folders.iter().map(|folder| path_key(folder)).collect())
    }

    pub fn contains(&self, name: &str, path: &Path) -> bool {
        is_regenerable(name) || (!self.0.is_empty() && self.0.contains(&path_key(path)))
    }
}
