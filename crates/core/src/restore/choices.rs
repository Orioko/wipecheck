use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::place::MovedDrives;
use super::source::{SavedCopy, Source};
use crate::message::Message;
use crate::vault::Keys;

/// What the user has decided about the copies of one PC.
#[derive(Clone, Debug, Default)]
pub struct Choices {
    pub moved: MovedDrives,
    /// Folders for single items by their id. Other files do not mix with those of the item there.
    pub folders: BTreeMap<String, PathBuf>,
    pub(super) keys: Keys,
}

impl Choices {
    /// Opens every copy that the password fits. The others stay locked.
    pub fn unlock(&mut self, source: &Source, password: String) -> Result<(), Message> {
        let locked: Vec<_> = self.locked(source).map(|copy| copy.folder.clone()).collect();
        self.keys.unlock(&locked, password)
    }

    pub(super) fn is_open(&self, copy: &SavedCopy) -> bool {
        !copy.is_encrypted || self.keys.of_copy(&copy.folder).is_some()
    }

    pub(super) fn locked<'a>(&'a self, source: &'a Source) -> impl Iterator<Item = &'a SavedCopy> {
        source.copies.iter().filter(|copy| !self.is_open(copy))
    }

    /// The folder that the user has chosen for an item. `saved_in` is its folder in the copy.
    pub(super) fn folder_for(&self, id: &str, saved_in: &Path) -> Option<PathBuf> {
        Some(self.folders.get(id)?.join(saved_in.file_name()?))
    }
}
