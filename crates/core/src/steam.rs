use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use crate::files::paths::path_key;

/// The name of the folder of Steam among the folders of a PC.
pub const STEAM: &str = "Steam";

#[derive(Clone, Debug, Default)]
pub struct Steam {
    pub folder: PathBuf,
    /// Names of games by their numbers, also of some that are no longer installed.
    pub games: HashMap<String, String>,
}

/// Takes a line such as `"path"  "D:\\SteamLibrary"`.
fn read_path(line: &str) -> Option<PathBuf> {
    let mut parts = line.split('"').skip(1);
    (parts.next()? == "path").then_some(())?;
    Some(parts.nth(1)?.replace(r"\\", r"\").into())
}

impl Steam {
    pub fn at(folder: PathBuf) -> Self {
        Self { folder, games: HashMap::new() }
    }

    /// Folders with games, on all drives. One of them is that of Steam itself.
    pub fn list_libraries(&self) -> Vec<PathBuf> {
        let list = fs::read(self.folder.join(r"steamapps\libraryfolders.vdf")).unwrap_or_default();
        let list = String::from_utf8_lossy(&list);
        let mut libraries: Vec<_> = list.lines().filter_map(read_path).chain([self.folder.clone()]).collect();
        libraries.sort_by_key(|library| path_key(library));
        libraries.dedup_by_key(|library| path_key(library));
        libraries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_paths_of_libraries_are_read() {
        let line = "\t\t\"path\"\t\t\"D:\\\\Games\\\\Steam\"";
        assert_eq!(read_path(line), Some(PathBuf::from(r"D:\Games\Steam")));
        for other in ["", "{", "\t\t\"label\"\t\t\"path\"", "\"path\"", "\"path\" damaged"] {
            assert_eq!(read_path(other), None, "{other}");
        }
    }
}
