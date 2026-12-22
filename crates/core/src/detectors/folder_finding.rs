use std::path::{Path, PathBuf};

use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::files::paths::{is_inside, is_same_or_inside};
use crate::finding::Finding;
use crate::message::Message;
use crate::model::Category;

fn listed_elsewhere(folder: &Path, context: &ScanContext) -> Vec<PathBuf> {
    let system = context.system;
    let is_in_cloud = context.cloud_of(folder).is_some();
    let cloud_roots = system.cloud_roots.iter().filter(|_| !is_in_cloud).map(|root| &root.path);
    let app_folders = system.apps.iter().filter_map(|app| app.folder.as_ref());
    let mut listed: Vec<PathBuf> = context
        .claimed_paths
        .iter()
        .chain(cloud_roots)
        .chain(app_folders)
        .chain(context.skipped.inside(folder))
        .filter(|path| is_inside(path, folder))
        .cloned()
        .collect();
    listed.sort();
    listed.dedup();
    listed
}

/// Reports what is left in a folder without the items that other detectors have listed.
pub fn folder_finding(folder: &Path, title: Message, context: &ScanContext) -> Option<Finding> {
    if context.skipped.covers(folder) || context.claimed_paths.iter().any(|claimed| is_same_or_inside(folder, claimed))
    {
        return None;
    }
    let exclude = listed_elsewhere(folder, context);
    let size = match measure_folder(folder, &exclude) {
        Ok(size) => size,
        Err(_) => {
            context.report_problem(folder, Message::FolderDenied);
            return None;
        }
    };
    if size.unreadable > 0 {
        context.report_problem(folder, Message::UnreadableEntries { count: size.unreadable });
    }
    if size.files == 0 {
        return None;
    }
    let reason = context.describe_place(Message::Files { count: size.files }, folder);
    Some(
        Finding::new(Category::Files, title, folder, context.fate_of(folder), reason)
            .size(Some(size.bytes))
            .copy_folder(folder, exclude),
    )
}
