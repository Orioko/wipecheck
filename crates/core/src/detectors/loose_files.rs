use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_SYSTEM;

use crate::context::ScanContext;
use crate::files::paths::{base_name, is_same_path};
use crate::files::probe::{list_files, total_size};
use crate::files::skipped::is_made_by_windows;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::Category;

fn belongs_to_windows(file: &Path) -> bool {
    let name = base_name(file).to_lowercase();
    name.starts_with("ntuser")
        || is_made_by_windows(&name)
        || fs::metadata(file).is_ok_and(|info| info.file_attributes() & FILE_ATTRIBUTE_SYSTEM != 0)
}

/// Programs write to `.name` files in the folder of the user all the time, so their time says nothing about new work.
fn find_newest(files: &[PathBuf]) -> Option<SystemTime> {
    let own = files.iter().filter(|file| !base_name(file).starts_with('.'));
    own.filter_map(|file| fs::metadata(file).ok()?.modified().ok()).max()
}

pub fn loose_finding(title: Message, folder: &Path, context: &ScanContext) -> Option<Finding> {
    let is_listed = |file: &PathBuf| {
        context.skipped.covers(file) || context.claimed_paths.iter().any(|claimed| is_same_path(file, claimed))
    };
    let mut files = list_files(folder);
    files.retain(|file| !belongs_to_windows(file) && !is_listed(file));
    if files.is_empty() {
        return None;
    }
    let reason = context.describe_place(Message::LooseFiles { count: files.len() as u64 }, folder);
    Some(
        Finding::new(Category::Files, title, folder, context.fate_of(folder), reason)
            .size(Some(total_size(&files)))
            .changed(find_newest(&files))
            .copy_files(folder, files),
    )
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let system = context.system;
    let home = loose_finding(Message::HomeFiles, &system.home, context);
    let drives = system
        .drives
        .iter()
        .map(|drive| (Message::DriveFiles { path: drive.root.to_string_lossy().into_owned() }, &drive.root));
    home.into_iter().chain(drives.filter_map(|(title, root)| loose_finding(title, root, context))).collect()
}
