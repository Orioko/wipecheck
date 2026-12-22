use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use tempfile::TempDir;
use wipecheck_core::Finding;
use wipecheck_core::backup::create_backup;

/// Git answers with long paths, while the temporary folder can have a short one such as `RUNNER~1`.
pub fn long_path(root: &TempDir) -> PathBuf {
    let path = fs::canonicalize(root.path()).unwrap().to_string_lossy().into_owned();
    PathBuf::from(path.trim_start_matches(r"\\?\"))
}

/// Copies one finding and returns the folder it was saved to.
pub fn save(finding: &Finding, root: &Path) -> PathBuf {
    let destination = root.join("backup").join(&finding.item.id);
    let destination = destination.to_string_lossy();
    let summary = create_backup(&[finding], &destination, &AtomicBool::new(false), &|_| {}).unwrap();
    assert!(summary.failed.is_empty(), "{:?}", summary.failed);
    let category = Path::new(&summary.folder).join(finding.item.category.name());
    fs::read_dir(category).unwrap().next().unwrap().unwrap().path()
}
