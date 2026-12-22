use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use rayon::prelude::*;

use crate::backup::is_copy;
use crate::files::paths::is_same_path;
use crate::files::skipped::{is_game_library, is_regenerable, is_system_folder, is_tool_cache};
use crate::skip::SkippedFolders;
use crate::system::SystemInfo;

const ENV_TEMPLATES: [&str; 6] = [".example", ".sample", ".template", ".dist", ".default", ".defaults"];
const KEY_EXTENSIONS: [&str; 5] = [".kdbx", ".pfx", ".p12", ".jks", ".keystore"];

#[derive(Clone, Debug)]
pub struct RepoLocation {
    pub path: PathBuf,
    pub is_linked: bool,
}

#[derive(Debug, Default)]
pub struct TreeFindings {
    pub repos: Vec<RepoLocation>,
    pub root_repos: Vec<RepoLocation>,
    pub env_files: Vec<PathBuf>,
    pub key_files: Vec<PathBuf>,
    /// Folders with games of a store. Only their saves are of interest.
    pub game_libraries: Vec<PathBuf>,
    /// Copies that Wipecheck made earlier. Nothing inside them is listed on its own.
    pub copies: Vec<PathBuf>,
}

impl TreeFindings {
    pub fn is_root_repo(&self, path: &Path) -> bool {
        self.root_repos.iter().any(|repo| is_same_path(&repo.path, path))
    }

    fn merge(mut self, other: Self) -> Self {
        self.repos.extend(other.repos);
        self.root_repos.extend(other.root_repos);
        self.env_files.extend(other.env_files);
        self.key_files.extend(other.key_files);
        self.game_libraries.extend(other.game_libraries);
        self.copies.extend(other.copies);
        self
    }
}

pub fn is_env_file(name: &str) -> bool {
    let name = name.to_lowercase();
    let is_env = name == ".env" || name.strip_prefix(".env.").is_some_and(|rest| !rest.is_empty());
    is_env && !ENV_TEMPLATES.iter().any(|template| name.ends_with(template))
}

pub fn is_key_file(name: &str) -> bool {
    let name = name.to_lowercase();
    let is_generated = name == "debug.keystore" || name.ends_with("_temporarykey.pfx");
    !is_generated && KEY_EXTENSIONS.iter().any(|extension| name.ends_with(extension))
}

fn is_drive_root(folder: &Path) -> bool {
    folder.parent().is_none()
}

fn should_skip(name: &str, parent: &Path, system: &SystemInfo) -> bool {
    if is_regenerable(name) {
        return true;
    }
    if is_drive_root(parent) {
        return is_system_folder(name, system.is_windows_drive(parent));
    }
    is_same_path(parent, &system.home) && (is_tool_cache(name) || name == "AppData")
}

fn points_to_repo(git_file: &Path) -> bool {
    fs::read_to_string(git_file).is_ok_and(|content| content.starts_with("gitdir:"))
}

/// Walks through all folders at once and stops soon after it was cancelled.
struct Walk<'a> {
    system: &'a SystemInfo,
    skipped: &'a SkippedFolders,
    is_cancelled: &'a AtomicBool,
}

impl Walk<'_> {
    fn visit(&self, folder: &Path) -> TreeFindings {
        let mut found = TreeFindings::default();
        if self.is_cancelled.load(Ordering::Relaxed) {
            return found;
        }
        let mut nested = Vec::new();
        let skipped_here: Vec<_> = self.skipped.inside(folder).collect();
        let Ok(entries) = fs::read_dir(folder) else { return found };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else { continue };
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            if name == ".git" {
                let is_linked = kind.is_file();
                if kind.is_dir() || points_to_repo(&path) {
                    let spans_everything = is_drive_root(folder) || is_same_path(folder, &self.system.home);
                    let repos = if spans_everything { &mut found.root_repos } else { &mut found.repos };
                    repos.push(RepoLocation { path: folder.to_owned(), is_linked });
                }
            } else if kind.is_dir() && is_copy(&path) {
                found.copies.push(path);
            } else if kind.is_dir() {
                let is_unwanted = skipped_here.iter().any(|skipped| is_same_path(skipped, &path));
                if is_unwanted {
                    continue;
                }
                if is_game_library(&name) {
                    found.game_libraries.push(path);
                } else if !should_skip(&name, folder, self.system) {
                    nested.push(path);
                }
            } else if kind.is_file() {
                if is_env_file(&name) {
                    found.env_files.push(path);
                } else if is_key_file(&name) {
                    found.key_files.push(path);
                }
            }
        }
        found.merge(self.visit_all(&nested))
    }

    fn visit_all(&self, folders: &[PathBuf]) -> TreeFindings {
        folders.par_iter().map(|folder| self.visit(folder)).reduce(TreeFindings::default, TreeFindings::merge)
    }
}

pub fn find_in_tree(
    roots: &[PathBuf],
    system: &SystemInfo,
    skipped: &SkippedFolders,
    is_cancelled: &AtomicBool,
) -> TreeFindings {
    Walk { system, skipped, is_cancelled }.visit_all(roots)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_templates_are_not_secrets() {
        assert!(is_env_file(".env"));
        assert!(is_env_file(".env.production"));
        assert!(!is_env_file(".env.example"));
        assert!(!is_env_file(".env.local.sample"));
        assert!(!is_env_file(".environment"));
    }

    #[test]
    fn generated_keys_are_ignored() {
        assert!(is_key_file("Vault.kdbx"));
        assert!(!is_key_file("debug.keystore"));
        assert!(!is_key_file("Windows_TemporaryKey.pfx"));
    }
}
