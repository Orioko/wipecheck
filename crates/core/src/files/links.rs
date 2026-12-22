//! A link to a folder is not followed, so what it leads to is neither counted nor copied.

use std::fs::{self, DirEntry};
use std::os::windows::fs::MetadataExt;
use std::path::PathBuf;

use super::paths::is_same_or_inside;

/// Old programs look for `My Music` and the like through hidden links that Windows makes itself.
const HIDDEN_SYSTEM: u32 = 0x2 | 0x4;

fn is_made_by_windows(link: &DirEntry) -> bool {
    link.metadata().is_ok_and(|info| info.file_attributes() & HIDDEN_SYSTEM == HIDDEN_SYSTEM)
}

/// Where a link leads if that is outside of `roots`, which have to be resolved. The place may not exist right now.
pub fn target_outside(link: &DirEntry, roots: &[PathBuf]) -> Option<PathBuf> {
    if is_made_by_windows(link) {
        return None;
    }
    let path = link.path();
    let target = fs::canonicalize(&path).or_else(|_| fs::read_link(&path)).unwrap_or(path);
    if roots.iter().any(|root| is_same_or_inside(&target, root)) {
        return None;
    }
    Some(target.to_string_lossy().trim_start_matches(r"\\?\").into())
}
