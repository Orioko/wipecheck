//! Games made with Unreal put logs and settings of the screen next to their saves, and the saves have an item of their own.

use std::path::{Path, PathBuf};

use crate::files::paths::base_name;
use crate::files::probe::{list_files, list_folders};

const LEFTOVERS: [&str; 4] = ["config", "imgui", "logs", "persistentdownloaddir"];
/// A number follows, as in `webcache_4430`.
const WEB_CACHE: &str = "webcache";
const SHADERS: &str = "upipelinecache";

/// Nothing for other programs.
pub fn list_leftovers(app: &Path) -> Vec<PathBuf> {
    let saved = app.join("Saved");
    if !saved.join("SaveGames").is_dir() {
        return Vec::new();
    }
    let is_leftover = |folder: &PathBuf| {
        let name = base_name(folder).to_lowercase();
        LEFTOVERS.contains(&name.as_str()) || name.starts_with(WEB_CACHE)
    };
    let folders = list_folders(&saved).into_iter().filter(is_leftover);
    let shaders = list_files(&saved).into_iter().filter(|file| file.extension().is_some_and(|kind| kind == SHADERS));
    folders.chain(shaders).collect()
}
