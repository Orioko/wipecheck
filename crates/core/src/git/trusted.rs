use std::path::{Path, PathBuf};
use std::sync::{PoisonError, RwLock};

use crate::files::paths::is_same_path;

static TRUSTED: RwLock<Vec<PathBuf>> = RwLock::new(Vec::new());

/// Lets Git read a repository of another Windows account until the program closes. The settings of Git stay as they are.
pub fn trust(repo: &Path) {
    TRUSTED.write().unwrap_or_else(PoisonError::into_inner).push(repo.to_owned());
}

pub fn is_trusted(repo: &Path) -> bool {
    TRUSTED.read().unwrap_or_else(PoisonError::into_inner).iter().any(|trusted| is_same_path(trusted, repo))
}
