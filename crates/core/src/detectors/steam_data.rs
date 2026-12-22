//! Steam keeps saves, screenshots and recordings of every account in `userdata\<account>\<number of the game>`.

use std::collections::HashMap;
use std::path::Path;

use rayon::prelude::*;

use super::game_saves::save_finding;
use crate::context::ScanContext;
use crate::files::paths::base_name;
use crate::files::probe::{list_files, list_folders};
use crate::finding::Finding;
use crate::message::Message;
use crate::model::{Category, Fate};

/// Settings of Steam itself, which come back with the account.
const STEAM_ITSELF: &str = "7";
const SCREENSHOTS: &str = "760";
const RECORDINGS: &str = "gamerecordings";
/// What Steam notes about its cloud. A game that has nothing else has no saves here.
const CLOUD_NOTES: &str = "remotecache.vdf";

fn is_game(name: &str) -> bool {
    name != STEAM_ITSELF && name.chars().all(|character| character.is_ascii_digit())
}

fn pictures_finding(title: Message, folder: &Path, context: &ScanContext) -> Option<Finding> {
    let size = context.measure_or_report(folder, &[]).filter(|size| size.files > 0)?;
    let finding = Finding::new(Category::Games, title, folder, Fate::Lost, Message::OnlyHereUnlessUploaded);
    Some(finding.size(Some(size.bytes)).copy_folder(folder, Vec::new()))
}

/// Next to the folders is the list of the recordings. Steam makes it also when there are none, but does not find them
/// without it.
fn recordings_finding(folder: &Path, context: &ScanContext) -> Option<Finding> {
    let recordings = context.measure_paths(&list_folders(folder), &[]);
    (recordings.files > 0).then(|| pictures_finding(Message::SteamRecordings, folder, context))?
}

fn game_finding(folder: &Path, names: &HashMap<String, String>, context: &ScanContext) -> Option<Finding> {
    let notes = list_files(folder).iter().filter(|file| base_name(file) == CLOUD_NOTES).count() as u64;
    let size = context.measure_or_report(folder, &[]).filter(|size| size.files > notes)?;
    let number = base_name(folder);
    let title = names.get(&number).cloned().map_or(Message::SteamGame { number }, Message::from);
    Some(save_finding(title, folder, size.bytes, context).copy_folder(folder, Vec::new()))
}

fn to_finding(folder: &Path, names: &HashMap<String, String>, context: &ScanContext) -> Option<Finding> {
    match base_name(folder).as_str() {
        SCREENSHOTS => pictures_finding(Message::SteamScreenshots, folder, context),
        RECORDINGS => recordings_finding(folder, context),
        name if is_game(name) => game_finding(folder, names, context),
        _ => None,
    }
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let Some(steam) = &context.system.steam else { return Vec::new() };
    let folders: Vec<_> =
        list_folders(&steam.folder.join("userdata")).iter().flat_map(|account| list_folders(account)).collect();
    folders.par_iter().filter_map(|folder| to_finding(folder, &steam.games, context)).collect()
}
