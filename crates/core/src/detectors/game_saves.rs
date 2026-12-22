use std::path::Path;

use rayon::prelude::*;

use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::files::paths::base_name;
use crate::files::probe::list_folders;
use crate::finding::Finding;
use crate::model::Category;
use crate::system::{NamedPath, SystemInfo};

const CLOUD_HINT: &str = "Some stores sync saves. Check cloud saves in the game or its launcher.";

fn children_of(folder: &Path) -> Vec<NamedPath> {
    list_folders(folder).into_iter().map(|path| NamedPath::new(base_name(&path), path)).collect()
}

fn unreal_saves(local: &Path) -> impl Iterator<Item = NamedPath> {
    children_of(local).into_iter().map(|app| NamedPath::new(app.name, app.path.join("Saved").join("SaveGames")))
}

fn list_save_folders(system: &SystemInfo) -> Vec<NamedPath> {
    let mut folders = children_of(&system.home.join("Saved Games"));
    if let Some(documents) = system.folders.iter().find(|folder| folder.name == "Documents") {
        folders.extend(children_of(&documents.path.join("My Games")));
    }
    folders.extend(unreal_saves(&system.local));
    folders.push(NamedPath::new("Minecraft worlds", system.roaming.join(".minecraft").join("saves")));
    folders
}

pub fn save_finding(title: &str, folder: &Path, bytes: u64, context: &ScanContext) -> Finding {
    let cloud = context.cloud_of(folder);
    let reason = match cloud {
        Some(cloud) => format!("Game saves or settings, in {cloud}"),
        None => "Game saves or settings on this disk".to_owned(),
    };
    Finding::new(Category::Games, title, folder, context.fate_of(folder), reason)
        .manual_step(cloud.is_none().then_some(CLOUD_HINT))
        .size(Some(bytes))
}

fn to_finding(folder: &NamedPath, context: &ScanContext) -> Option<Finding> {
    let size = measure_folder(&folder.path, &[]).ok().filter(|size| size.files > 0)?;
    Some(save_finding(&folder.name, &folder.path, size.bytes, context).copy_folder(&folder.path, Vec::new()))
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    list_save_folders(context.system).par_iter().filter_map(|folder| to_finding(folder, context)).collect()
}
