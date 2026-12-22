use std::path::{Path, PathBuf};

use rayon::prelude::*;

use super::folder_finding::folder_finding;
use crate::context::ScanContext;
use crate::files::paths::{base_name, is_same_or_inside, is_same_path};
use crate::files::probe::{list_folders, list_links};
use crate::files::skipped::{is_game_library, is_regenerable, is_system_folder};
use crate::finding::Finding;
use crate::message::Message;
use crate::system::{Drive, SystemInfo};

/// Windows fills these by itself. The ones where people keep something are listed when they are not empty.
const HOME_SERVICE_FOLDERS: [&str; 4] = ["AppData", "Favorites", "Links", "Searches"];

fn list_candidates(system: &SystemInfo) -> Vec<PathBuf> {
    let folders_on = |drive: &Drive| {
        let is_windows_drive = system.is_windows_drive(&drive.root);
        let mut folders = list_folders(&drive.root);
        folders.retain(|folder| !is_system_folder(&base_name(folder), is_windows_drive));
        folders
    };
    let mut folders: Vec<_> = system.drives.iter().flat_map(folders_on).collect();

    let mut home_folders = list_folders(&system.home);
    home_folders.retain(|folder| {
        let name = base_name(folder);
        !name.starts_with('.') && !HOME_SERVICE_FOLDERS.contains(&name.as_str())
    });
    folders.extend(home_folders);
    folders
}

fn is_covered(folder: &Path, context: &ScanContext) -> bool {
    let system = context.system;
    let name = base_name(folder);
    is_game_library(&name)
        || is_regenerable(&name)
        || is_same_or_inside(&system.home, folder)
        || context.cloud_of(folder).is_some()
        || system.folders.iter().any(|known| is_same_path(&known.path, folder))
        || system.apps.iter().filter_map(|app| app.folder.as_ref()).any(|app| is_same_or_inside(folder, app))
}

/// A link next to these folders is not followed, so it matters whether its target is on the list by itself.
fn report_links(candidates: &[PathBuf], context: &ScanContext) {
    let home = &context.system.home;
    let is_searched = |folder: &&PathBuf| !is_same_or_inside(home, folder);
    let drives = context.system.drives.iter().map(|drive| &drive.root);
    for (link, target) in drives.chain([home]).flat_map(|folder| list_links(folder)) {
        let is_listed = candidates.iter().filter(is_searched).any(|folder| is_same_or_inside(&target, folder));
        if !is_listed && !context.skipped.covers(&link) {
            context.report_problem(&link, Message::LinkedFolders { count: 1 });
        }
    }
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let candidates = list_candidates(context.system);
    report_links(&candidates, context);
    candidates
        .par_iter()
        .filter(|folder| !is_covered(folder, context))
        .filter_map(|folder| folder_finding(folder, base_name(folder).into(), context))
        .map(Finding::private_title)
        .collect()
}
