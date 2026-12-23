//! What a cloud still has to upload.

mod marks;
mod uploads;

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

pub use uploads::Uploads;
use uploads::look_through;

use crate::skip::SkippedFolders;

/// Clouds that mark every file of theirs. Others keep some files without a mark, so nobody can tell what is missing.
const MARKING: &str = "OneDrive";

/// Who knows which files have been uploaded.
#[derive(Clone, Debug)]
pub enum UploadMarks {
    Windows,
    /// Files of a made-up profile that are not uploaded.
    Waiting(Vec<PathBuf>),
}

impl UploadMarks {
    /// Nothing if it is not known. `copies` are folders that Wipecheck has made itself.
    pub fn look_through(
        &self,
        cloud: &str,
        root: &Path,
        copies: &[PathBuf],
        skipped: &SkippedFolders,
        is_cancelled: &AtomicBool,
    ) -> Option<Uploads> {
        if cloud != MARKING {
            return None;
        }
        match self {
            /* Before the first upload all files are only here, and a folder without its cloud is no marked one. */
            Self::Windows if marks::is_marked_folder(root) => {
                Some(look_through(root, &marks::is_uploaded, copies, skipped, is_cancelled))
            }
            Self::Windows => None,
            Self::Waiting(files) => {
                let is_uploaded = |file: &Path| !files.iter().any(|other| other == file);
                Some(look_through(root, &is_uploaded, copies, skipped, is_cancelled))
            }
        }
    }
}
