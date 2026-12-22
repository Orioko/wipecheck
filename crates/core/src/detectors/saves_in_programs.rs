//! Some games keep their saves next to the game itself, in folders that a scan otherwise leaves out as downloads.

use std::path::{Path, PathBuf};

use rayon::prelude::*;

use super::game_saves::save_finding;
use crate::context::ScanContext;
use crate::files::paths::{base_name, is_same_path, path_key};
use crate::files::probe::list_folders;
use crate::finding::Finding;
use crate::system::Steam;

const GAMES_OF_STEAM: &str = r"steamapps\common";
/// As in `Game\Engine\Saved\SaveGames`.
const DEPTH: usize = 5;
const SAVES: [&str; 9] =
    ["save", "saves", "savedata", "savedgame", "savedgames", "savefile", "savefiles", "savegame", "savegames"];

fn has_name_of_saves(folder: &Path) -> bool {
    let name = base_name(folder).to_lowercase().replace([' ', '_', '-'], "");
    SAVES.contains(&name.as_str())
}

fn find_saves(folder: &Path, depth: usize) -> Vec<PathBuf> {
    let (mut saves, others): (Vec<_>, Vec<_>) =
        list_folders(folder).into_iter().partition(|inner| has_name_of_saves(inner));
    if depth > 1 {
        saves.par_extend(others.par_iter().flat_map_iter(|inner| find_saves(inner, depth - 1)));
    }
    saves
}

/// Folders that have a folder for every program.
fn list_shelves(context: &ScanContext) -> Vec<PathBuf> {
    let system = context.system;
    let of_steam = system.steam.iter().flat_map(Steam::list_libraries).map(|library| library.join(GAMES_OF_STEAM));
    let on_drives = context.tree.game_libraries.iter().map(|library| {
        let of_steam = library.join(GAMES_OF_STEAM);
        if of_steam.is_dir() { of_steam } else { library.clone() }
    });
    let mut shelves: Vec<_> = of_steam.chain(on_drives).chain(system.program_folders.iter().cloned()).collect();
    shelves.sort_by_key(|shelf| path_key(shelf));
    shelves.dedup_by_key(|shelf| path_key(shelf));
    shelves
}

fn list_findings(program: &Path, context: &ScanContext) -> Vec<Finding> {
    let to_finding = |folder: PathBuf| {
        let size = context.measure_or_report(&folder, &[]).filter(|size| size.files > 0)?;
        Some(save_finding(base_name(program).into(), &folder, size.bytes, context).copy_folder(&folder, Vec::new()))
    };
    find_saves(program, DEPTH).into_iter().filter_map(to_finding).collect()
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let is_steam =
        |folder: &PathBuf| context.system.steam.as_ref().is_some_and(|steam| is_same_path(&steam.folder, folder));
    let programs: Vec<_> = list_shelves(context).iter().flat_map(|shelf| list_folders(shelf)).collect();
    let programs = programs.par_iter().filter(|program| !is_steam(program) && !context.skipped.covers(program));
    programs.flat_map_iter(|program| list_findings(program, context)).collect()
}
