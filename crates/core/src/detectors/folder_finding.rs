use std::path::{Path, PathBuf};

use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::files::paths::{is_inside, is_same_or_inside};
use crate::finding::Finding;
use crate::model::Category;
use crate::text::{plural, plural_as};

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
        .filter(|path| is_inside(path, folder))
        .cloned()
        .collect();
    listed.sort();
    listed.dedup();
    listed
}

/// Reports what is left in a folder without the items that other detectors have listed.
pub fn folder_finding(folder: &Path, title: String, context: &ScanContext) -> Option<Finding> {
    if context.claimed_paths.iter().any(|claimed| is_same_or_inside(folder, claimed)) {
        return None;
    }
    let exclude = listed_elsewhere(folder, context);
    let size = match measure_folder(folder, &exclude) {
        Ok(size) => size,
        Err(_) => {
            context.report_problem(folder, "Windows did not allow reading this folder");
            return None;
        }
    };
    if size.unreadable > 0 {
        let count = plural_as(size.unreadable, "file or folder", "files or folders");
        context.report_problem(folder, format!("{count} could not be read"));
    }
    if size.files == 0 {
        return None;
    }
    let place = match context.cloud_of(folder) {
        Some(cloud) => format!("in {cloud}"),
        None => "not in a cloud folder or git".to_owned(),
    };
    let reason = format!("{}, {place}", plural(size.files, "file"));
    Some(
        Finding::new(Category::Files, title, folder, context.fate_of(folder), reason)
            .size(Some(size.bytes))
            .copy_folder(folder, exclude),
    )
}
