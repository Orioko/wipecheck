use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;

use super::fill::{Filler, find_fillers};
use super::source::SavedCopy;
use crate::backup::Entry;
use crate::files::paths::path_key;
use crate::message::Message;
use crate::model::Category;
use crate::vault::Keys;

#[derive(Clone, Debug)]
pub struct SavedItem {
    pub entry: Entry,
    /// The folder in the copy.
    pub files: PathBuf,
    pub made_at: NaiveDateTime,
    pub fillers: Vec<Filler>,
}

pub struct SavedItems {
    pub items: Vec<SavedItem>,
    /// Items without files in any copy, because it was stopped before them or somebody has deleted them.
    pub absent: Vec<Message>,
}

fn has_files(folder: &Path) -> bool {
    fs::read_dir(folder).is_ok_and(|mut entries| entries.next().is_some())
}

pub fn title_of(entry: &Entry) -> Message {
    entry.title_message.clone().unwrap_or_else(|| entry.title.clone().into())
}

/// The same item has the same one in every copy and in every report.
pub type Identity = (Category, String, String);

/// Titles often hold a count that changes from copy to copy. Only a project can have two items with the same path, and
/// damaged items and settings have no path.
pub fn identity_of(entry: &Entry) -> Identity {
    let category = entry.category();
    let is_named = category == Category::Code || !entry.stays_inside();
    let title = if is_named { entry.title.to_lowercase() } else { entry.setting.clone().unwrap_or_default() };
    (category, path_key(entry.original_path.as_ref()), title)
}

/// Every item once, from the newest copy that has got to the end of it. The newest copy comes first.
pub fn choose_newest(copies: &[&SavedCopy], keys: &Keys) -> SavedItems {
    let mut versions: HashMap<_, Vec<SavedItem>> = HashMap::new();
    let mut order = Vec::new();
    for copy in copies {
        for entry in &copy.entries {
            let identity = identity_of(entry);
            if !versions.contains_key(&identity) {
                order.push((identity.clone(), title_of(entry)));
            }
            let files = copy.folder.join(&entry.saved_in);
            let known = versions.entry(identity).or_default();
            if entry.stays_inside() && has_files(&files) {
                known.push(SavedItem { entry: entry.clone(), files, made_at: copy.made_at, fillers: Vec::new() });
            }
        }
    }
    let mut saved = SavedItems { items: Vec::new(), absent: Vec::new() };
    for (identity, title) in order {
        let mut known = versions.remove(&identity).unwrap_or_default();
        if known.is_empty() {
            saved.absent.push(title);
        } else {
            let best = known.iter().position(|item| !item.entry.is_cut_short()).unwrap_or(0);
            let older = known.split_off(best + 1);
            let chosen = known.swap_remove(best);
            saved.items.push(SavedItem { fillers: find_fillers(&chosen, &older, keys), ..chosen });
        }
    }
    saved
}
