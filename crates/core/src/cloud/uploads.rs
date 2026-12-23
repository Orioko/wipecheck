use std::fs::{self, DirEntry, Metadata};
use std::io;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use rayon::prelude::*;
use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_SYSTEM};

use crate::files::skipped::{is_made_by_windows, is_regenerable};
use crate::skip::SkippedFolders;
use crate::wide::to_verbatim;

const HIDDEN_BY_SYSTEM: u32 = FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Uploads {
    /// How many files are in the cloud.
    pub done: u64,
    /// Files that are only on this PC.
    pub waiting: Vec<PathBuf>,
    pub waiting_bytes: u64,
    /// The time of the newest file that waits.
    pub newest_waiting: Option<SystemTime>,
    /// Folders that nobody looked into. Something may wait there too.
    pub unseen: u64,
}

impl Uploads {
    /// Everything was seen, and nothing waits.
    pub fn is_complete(&self) -> bool {
        self.waiting.is_empty() && self.unseen == 0
    }

    fn merge(mut self, other: Self) -> Self {
        self.done += other.done;
        self.waiting.extend(other.waiting);
        self.waiting_bytes += other.waiting_bytes;
        self.newest_waiting = self.newest_waiting.max(other.newest_waiting);
        self.unseen += other.unseen;
        self
    }
}

const UNSEEN: Uploads = Uploads { done: 0, waiting: Vec::new(), waiting_bytes: 0, newest_waiting: None, unseen: 1 };

/// Clouds leave these files out on purpose, and nobody misses them.
fn is_never_uploaded(name: &str, attributes: u32) -> bool {
    let name = name.to_lowercase();
    attributes & HIDDEN_BY_SYSTEM == HIDDEN_BY_SYSTEM
        || is_made_by_windows(&name)
        || name.starts_with("~$")
        || name.ends_with(".lnk")
}

struct Look<'a> {
    is_uploaded: &'a (dyn Fn(&Path) -> bool + Sync),
    copies: &'a [PathBuf],
    skipped: &'a SkippedFolders,
    is_cancelled: &'a AtomicBool,
}

impl Look<'_> {
    fn check_file(&self, entry: &DirEntry, file: PathBuf) -> Uploads {
        let info = entry.metadata().ok();
        let attributes = info.as_ref().map_or(0, Metadata::file_attributes);
        if is_never_uploaded(&entry.file_name().to_string_lossy(), attributes) {
            return Uploads::default();
        }
        if (self.is_uploaded)(&file) {
            return Uploads { done: 1, ..Default::default() };
        }
        Uploads {
            waiting: vec![file],
            waiting_bytes: info.as_ref().map_or(0, Metadata::len),
            newest_waiting: info.and_then(|info| info.modified().ok()),
            ..Default::default()
        }
    }

    fn check_entry(&self, entry: io::Result<DirEntry>, folder: &Path) -> Uploads {
        let Ok((entry, kind)) = entry.and_then(|entry| entry.file_type().map(|kind| (entry, kind))) else {
            return UNSEEN;
        };
        let path = folder.join(entry.file_name());
        if kind.is_file() {
            self.check_file(&entry, path)
        } else if kind.is_dir() && !is_regenerable(&entry.file_name().to_string_lossy()) {
            self.check_folder(&path)
        } else {
            Uploads::default()
        }
    }

    fn check_folder(&self, folder: &Path) -> Uploads {
        if self.copies.iter().any(|copy| copy == folder) {
            return Uploads::default();
        }
        if self.is_cancelled.load(Ordering::Relaxed) || self.skipped.covers(folder) {
            return UNSEEN;
        }
        let Ok(entries) = fs::read_dir(to_verbatim(folder)) else { return UNSEEN };
        let entries: Vec<_> = entries.collect();
        entries.into_par_iter().map(|entry| self.check_entry(entry, folder)).reduce(Uploads::default, Uploads::merge)
    }
}

pub fn look_through(
    root: &Path,
    is_uploaded: &(dyn Fn(&Path) -> bool + Sync),
    copies: &[PathBuf],
    skipped: &SkippedFolders,
    is_cancelled: &AtomicBool,
) -> Uploads {
    let mut uploads = Look { is_uploaded, copies, skipped, is_cancelled }.check_folder(root);
    uploads.waiting.sort();
    uploads
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_files_that_matter_wait_for_the_upload() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        for file in ["sent.txt", "new.txt", "desktop.ini", "~$letter.docx", "Vault.lnk", "a\\b\\deep.txt"] {
            let file = root.join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "text").unwrap();
        }
        fs::create_dir_all(root.join(r"site\node_modules")).unwrap();
        fs::write(root.join(r"site\node_modules\index.js"), "").unwrap();
        fs::create_dir(root.join("skipped")).unwrap();
        fs::write(root.join(r"skipped\new.txt"), "").unwrap();

        fs::create_dir(root.join("copy")).unwrap();
        fs::write(root.join(r"copy\new.txt"), "").unwrap();

        let skipped = SkippedFolders::new(vec![root.join("skipped")]);
        let is_sent = |file: &Path| file.ends_with("sent.txt");
        let uploads = look_through(root, &is_sent, &[root.join("copy")], &skipped, &AtomicBool::new(false));
        let waiting = vec![root.join(r"a\b\deep.txt"), root.join("new.txt")];
        assert!(uploads.newest_waiting.is_some());
        assert_eq!(uploads, Uploads { done: 1, waiting, waiting_bytes: 8, unseen: 1, ..uploads.clone() });
    }
}
