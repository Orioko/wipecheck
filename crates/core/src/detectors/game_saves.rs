use std::path::{Path, PathBuf};

use rayon::prelude::*;

use crate::context::ScanContext;
use crate::files::measure::FolderSize;
use crate::files::paths::base_name;
use crate::files::probe::list_folders;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::Category;
use crate::system::SystemInfo;

struct SaveFolder {
    title: Message,
    path: PathBuf,
}

fn children_of(folder: &Path) -> impl Iterator<Item = SaveFolder> {
    list_folders(folder).into_iter().map(|path| SaveFolder { title: base_name(&path).into(), path })
}

fn unreal_saves(local: &Path) -> impl Iterator<Item = SaveFolder> {
    children_of(local).map(|app| SaveFolder { path: app.path.join("Saved").join("SaveGames"), ..app })
}

fn list_save_folders(system: &SystemInfo) -> Vec<SaveFolder> {
    let mut folders: Vec<_> = children_of(&system.home.join("Saved Games")).collect();
    if let Some(documents) = system.folders.iter().find(|folder| folder.name == "Documents") {
        folders.extend(children_of(&documents.path.join("My Games")));
    }
    folders.extend(unreal_saves(&system.local));
    let minecraft = system.roaming.join(".minecraft").join("saves");
    folders.push(SaveFolder { title: Message::MinecraftWorlds, path: minecraft });
    folders
}

pub fn save_finding(title: Message, folder: &Path, size: &FolderSize, context: &ScanContext) -> Finding {
    let cloud = context.cloud_of(folder);
    let reason = match cloud {
        Some(cloud) => Message::GameSaves.in_cloud(cloud),
        None => Message::GameSaves,
    };
    Finding::new(Category::Games, title, folder, context.fate_of(folder), reason)
        .manual_step(cloud.is_none().then_some(Message::CloudSavesHint))
        .measured(size)
}

fn to_finding(folder: &SaveFolder, context: &ScanContext) -> Option<Finding> {
    let size = context.measure_folder(&folder.path, &[]).ok().filter(|size| size.files > 0)?;
    Some(save_finding(folder.title.clone(), &folder.path, &size, context).copy_folder(&folder.path, Vec::new()))
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    list_save_folders(context.system).par_iter().filter_map(|folder| to_finding(folder, context)).collect()
}
