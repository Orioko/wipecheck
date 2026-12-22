use std::path::{Path, PathBuf};

use crate::files::paths::{is_inside, is_same_or_inside};
use crate::finding::{CopyPlan, Finding};

/// Folders and drives that the user asked to leave alone.
#[derive(Clone, Debug, Default)]
pub struct SkippedFolders(Vec<PathBuf>);

impl SkippedFolders {
    pub fn new(folders: Vec<PathBuf>) -> Self {
        Self(folders)
    }

    pub fn covers(&self, path: &Path) -> bool {
        self.0.iter().any(|folder| is_same_or_inside(path, folder))
    }

    pub fn inside<'a>(&'a self, folder: &'a Path) -> impl Iterator<Item = &'a PathBuf> {
        self.0.iter().filter(move |skipped| is_inside(skipped, folder))
    }

    pub fn names(&self) -> Vec<String> {
        self.0.iter().map(|folder| folder.to_string_lossy().into_owned()).collect()
    }

    /// Drops a finding from a skipped folder and keeps skipped folders out of the copies of others.
    pub fn apply(&self, mut finding: Finding) -> Option<Finding> {
        if self.covers(Path::new(&finding.item.path)) {
            return None;
        }
        if let Some(CopyPlan::Paths { root, paths, exclude }) = &mut finding.copy {
            paths.retain(|path| !self.covers(path));
            exclude.extend(self.inside(root).cloned());
            if paths.is_empty() {
                return None;
            }
        }
        Some(finding)
    }
}
