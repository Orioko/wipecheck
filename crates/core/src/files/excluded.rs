use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::paths::path_key;
use super::skipped::is_regenerable;
use crate::vault::sealed_path;

pub struct ExcludedFolders(HashSet<String>);

/// `target` is a common name, so only the folders that Cargo marked as a cache are left out.
fn is_cargo_output(name: &str, path: &Path) -> bool {
    name == "target" && path.join("CACHEDIR.TAG").is_file()
}

/// Also in a copy with a password.
pub fn is_git_history(folder: &Path) -> bool {
    let head = folder.join("HEAD");
    (head.is_file() || sealed_path(&head).is_file()) && folder.join("refs").is_dir()
}

/// Branches are folders there, so `venv/upgrade` makes a folder `venv` that nobody can restore.
fn is_in_git_history(path: &Path) -> bool {
    path.ancestors().skip(1).any(is_git_history)
}

impl ExcludedFolders {
    pub fn new(folders: &[PathBuf]) -> Self {
        Self(folders.iter().map(|folder| path_key(folder)).collect())
    }

    pub fn contains(&self, name: &str, path: &Path) -> bool {
        (is_regenerable(name) && !is_in_git_history(path))
            || is_cargo_output(name, path)
            || (!self.0.is_empty() && self.0.contains(&path_key(path)))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn only_a_marked_target_folder_is_left_out() {
        let project = tempfile::tempdir().unwrap();
        let target = project.path().join("target");
        fs::create_dir(&target).unwrap();
        let excluded = ExcludedFolders::new(&[]);
        assert!(!excluded.contains("target", &target));
        fs::write(target.join("CACHEDIR.TAG"), "Signature: 8a477f597d28d172789f06886806bc55").unwrap();
        assert!(excluded.contains("target", &target));
    }
}
