use std::path::{Component, Path, PathBuf};

use super::place::root_of;
use super::saved::SavedItem;
use super::unit::stands_alone;
use crate::files::excluded::is_git_history;
use crate::files::paths::is_same_path;
use crate::vault::Keys;

/// A file that could not be copied the last time, and an earlier copy has it.
#[derive(Clone, Debug)]
pub struct Filler {
    pub source: PathBuf,
    /// The path in the folder of the item.
    pub inside: PathBuf,
}

/// The older versions start with the newest one. Files that are of use only together with others are left out, because
/// the others are of another time.
pub fn find_fillers(chosen: &SavedItem, older: &[SavedItem], keys: &Keys) -> Vec<Filler> {
    let root = root_of(&chosen.entry, &chosen.files);
    let older: Vec<_> = older.iter().filter(|item| is_same_path(&root_of(&item.entry, &item.files), &root)).collect();
    let find = |missing: &str| {
        let inside = Path::new(missing.trim_start_matches(r"\\?\")).strip_prefix(&root).ok()?;
        let is_plain = inside.components().all(|part| matches!(part, Component::Normal(_)));
        let is_whole = |files: &Path| {
            let file = files.join(inside);
            stands_alone(&file, |other| keys.locate(other).exists()) && !file.ancestors().skip(1).any(is_git_history)
        };
        let mut versions = older.iter().map(|item| (&item.files, keys.locate(&item.files.join(inside))));
        let (files, source) = versions.find(|(_, source)| source.is_file())?;
        (is_plain && is_whole(files) && is_whole(&chosen.files)).then(|| Filler { source, inside: inside.to_owned() })
    };
    chosen.entry.not_copied.iter().filter_map(|missing| find(&missing.path)).collect()
}
