use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_SYSTEM;

use crate::context::ScanContext;
use crate::files::paths::{base_name, is_same_path};
use crate::files::probe::{list_files, total_size};
use crate::finding::Finding;
use crate::message::Message;
use crate::model::Category;

fn belongs_to_windows(file: &Path) -> bool {
    let is_registry = base_name(file).to_lowercase().starts_with("ntuser");
    is_registry || fs::metadata(file).is_ok_and(|info| info.file_attributes() & FILE_ATTRIBUTE_SYSTEM != 0)
}

fn to_finding(title: Message, folder: &Path, context: &ScanContext) -> Option<Finding> {
    let is_listed = |file: &PathBuf| context.claimed_paths.iter().any(|claimed| is_same_path(file, claimed));
    let mut files = list_files(folder);
    files.retain(|file| !belongs_to_windows(file) && !is_listed(file));
    if files.is_empty() {
        return None;
    }
    let reason = context.describe_place(Message::LooseFiles { count: files.len() as u64 }, folder);
    Some(
        Finding::new(Category::Files, title, folder, context.fate_of(folder), reason)
            .size(Some(total_size(&files)))
            .copy_files(folder, files),
    )
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let system = context.system;
    let home = to_finding(Message::HomeFiles, &system.home, context);
    let drives = system
        .drives
        .iter()
        .map(|drive| (Message::DriveFiles { path: drive.root.to_string_lossy().into_owned() }, &drive.root));
    home.into_iter().chain(drives.filter_map(|(title, root)| to_finding(title, root, context))).collect()
}
