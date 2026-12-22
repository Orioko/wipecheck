use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_SYSTEM;

use crate::context::ScanContext;
use crate::files::paths::{base_name, is_same_path};
use crate::files::probe::{list_files, total_size};
use crate::finding::Finding;
use crate::model::Category;
use crate::text::plural;

fn belongs_to_windows(file: &Path) -> bool {
    let is_registry = base_name(file).to_lowercase().starts_with("ntuser");
    is_registry || fs::metadata(file).is_ok_and(|info| info.file_attributes() & FILE_ATTRIBUTE_SYSTEM != 0)
}

fn to_finding(title: String, folder: &Path, context: &ScanContext) -> Option<Finding> {
    let is_listed = |file: &PathBuf| context.claimed_paths.iter().any(|claimed| is_same_path(file, claimed));
    let mut files = list_files(folder);
    files.retain(|file| !belongs_to_windows(file) && !is_listed(file));
    if files.is_empty() {
        return None;
    }
    let place = match context.cloud_of(folder) {
        Some(cloud) => format!("in {cloud}"),
        None => "not in a cloud folder or git".to_owned(),
    };
    let reason = format!("{} outside any folder, {place}", plural(files.len() as u64, "file"));
    Some(
        Finding::new(Category::Files, title, folder, context.fate_of(folder), reason)
            .size(Some(total_size(&files)))
            .copy_files(folder, files),
    )
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let system = context.system;
    let home = to_finding("Files in your home folder".to_owned(), &system.home, context);
    let drives = system.drives.iter().map(|drive| (format!("Files on {}", drive.root.display()), &drive.root));
    home.into_iter().chain(drives.filter_map(|(title, root)| to_finding(title, root, context))).collect()
}
