use std::path::{Path, PathBuf};

use rayon::prelude::*;

use crate::backup::{ChecksumList, name_in_list, read_checksums};
use crate::files::checksum::Checksum;
use crate::wide::to_verbatim;

/// What the files of the copies looked like when they were saved.
pub struct Checksums(pub Vec<(PathBuf, ChecksumList)>);

impl Checksums {
    pub fn read(copies: &[PathBuf]) -> Self {
        let read = |copy: &PathBuf| Some((to_verbatim(copy), read_checksums(copy)?));
        Self(copies.iter().filter_map(read).collect())
    }

    /// Nothing if the copy has no list.
    pub fn list_of(&self, copy: &Path) -> Option<&ChecksumList> {
        let copy = to_verbatim(copy);
        self.0.iter().find(|(known, _)| *known == copy).map(|(_, list)| list)
    }

    /// Nothing for files that somebody has added to the copy later.
    pub fn of(&self, file: &Path) -> Option<Checksum> {
        let file = to_verbatim(file);
        self.0.iter().find_map(|(copy, list)| list.get(&name_in_list(copy, &file)?).copied())
    }

    /// How many files of a folder the lists name.
    pub fn count_in(&self, folder: &Path) -> usize {
        self.names_in(&to_verbatim(folder)).map_or(0, |names| names.len())
    }

    /// Names in the list that holds the folder, relative to it.
    fn names_in(&self, folder: &Path) -> Option<Vec<&str>> {
        self.0.iter().find_map(|(copy, list)| {
            let start = format!("{}/", name_in_list(copy, folder)?);
            Some(list.par_iter().filter_map(|(name, _)| name.strip_prefix(&start)).collect())
        })
    }

    /// Files that were saved in this folder and are no longer there. Paths are relative to the folder.
    pub fn missing_in(&self, folder: &Path) -> Vec<PathBuf> {
        let folder = to_verbatim(folder);
        let paths = self.names_in(&folder).unwrap_or_default().into_par_iter();
        let paths = paths.map(|name| PathBuf::from(name.replace('/', "\\")));
        paths.filter(|name| !folder.join(name).symlink_metadata().is_ok_and(|found| !found.is_dir())).collect()
    }
}
