use std::path::{Path, PathBuf};

use rayon::prelude::*;

use super::folder_finding::folder_finding;
use crate::context::ScanContext;
use crate::files::paths::{base_name, is_same_or_inside, is_same_path};
use crate::files::probe::list_folders;
use crate::files::skipped::{is_game_library, is_regenerable, is_system_folder};
use crate::finding::Finding;
use crate::system::SystemInfo;

const HOME_SERVICE_FOLDERS: [&str; 7] =
    ["AppData", "Contacts", "Favorites", "Links", "Saved Games", "Searches", "3D Objects"];

fn list_candidates(system: &SystemInfo) -> Vec<PathBuf> {
    let mut folders: Vec<_> = system.drives.iter().flat_map(|drive| list_folders(&drive.root)).collect();
    folders.retain(|folder| !is_system_folder(&base_name(folder)));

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

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    list_candidates(context.system)
        .par_iter()
        .filter(|folder| !is_covered(folder, context))
        .filter_map(|folder| folder_finding(folder, base_name(folder).into(), context))
        .map(Finding::private_title)
        .collect()
}
