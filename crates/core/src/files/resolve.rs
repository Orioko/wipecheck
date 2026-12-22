use std::fs;
use std::path::{Path, PathBuf};

/// Follows links and other ways to write a path. The part that does not exist yet stays as it is.
pub fn resolve(path: &Path) -> PathBuf {
    let find = |folder: &Path| Some(fs::canonicalize(folder).ok()?.join(path.strip_prefix(folder).ok()?));
    path.ancestors().find_map(find).unwrap_or_else(|| path.to_owned())
}
