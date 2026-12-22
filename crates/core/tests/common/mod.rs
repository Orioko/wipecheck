mod long_path;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

pub use long_path::long_path;
use wipecheck_core::Finding;
use wipecheck_core::backup::create_backup;
use wipecheck_core::system::Pc;

/// Copies one finding and returns the folder it was saved to.
pub fn save(finding: &Finding, root: &Path) -> PathBuf {
    let destination = root.join("backup").join(&finding.item.id);
    let destination = destination.to_string_lossy();
    let summary =
        create_backup(&[finding], &Pc::default(), &destination, None, &AtomicBool::new(false), &|_| {}).unwrap();
    assert!(summary.failed.is_empty(), "{:?}", summary.failed);
    let category = Path::new(&summary.folder).join(finding.item.category.name());
    fs::read_dir(category).unwrap().next().unwrap().unwrap().path()
}
