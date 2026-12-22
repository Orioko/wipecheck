use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

/// Git answers with long paths, while the temporary folder can have a short one such as `RUNNER~1`.
pub fn long_path(root: &TempDir) -> PathBuf {
    let path = fs::canonicalize(root.path()).unwrap().to_string_lossy().into_owned();
    PathBuf::from(path.trim_start_matches(r"\\?\"))
}
