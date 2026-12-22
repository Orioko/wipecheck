//! Unity and some other engines keep saves in `AppData\LocalLow\<studio>\<game>`.

use std::path::{Path, PathBuf};

use rayon::prelude::*;

use super::game_saves::save_finding;
use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::files::paths::base_name;
use crate::files::probe::{list_files, list_folders};
use crate::finding::Finding;

const OTHER_VENDORS: [&str; 12] =
    ["adobe", "amd", "apple", "google", "intel", "microsoft", "mozilla", "nvidia", "oracle", "sun", "temp", "unity"];
const SERVICE_FOLDERS: [&str; 9] =
    ["analytics", "backtrace", "cache", "crashes", "ebwebview", "logs", "sentry", "shadercache", "unity"];

fn is_named(path: &Path, names: &[&str]) -> bool {
    names.contains(&base_name(path).to_lowercase().as_str())
}

fn is_log(file: &Path) -> bool {
    let name = base_name(file).to_lowercase();
    name.ends_with(".log") || name == "output_log.txt"
}

fn list_games(local_low: &Path) -> Vec<PathBuf> {
    let studios = list_folders(local_low).into_iter().filter(|studio| !is_named(studio, &OTHER_VENDORS));
    studios.flat_map(|studio| list_folders(&studio)).filter(|game| !is_named(game, &SERVICE_FOLDERS)).collect()
}

fn to_finding(game: &Path, context: &ScanContext) -> Option<Finding> {
    let service: Vec<_> = list_folders(game).into_iter().filter(|folder| is_named(folder, &SERVICE_FOLDERS)).collect();
    let logs = list_files(game).iter().filter(|file| is_log(file)).count() as u64;
    let size = measure_folder(game, &service).ok().filter(|size| size.files > logs)?;
    Some(save_finding(base_name(game).into(), game, size.bytes, context).copy_folder(game, service))
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let games = list_games(&context.system.local.with_file_name("LocalLow"));
    games.par_iter().filter_map(|game| to_finding(game, context)).collect()
}
