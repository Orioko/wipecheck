use std::env;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{NamedPath, SystemInfo};
use crate::files::paths::is_same_or_inside;
use crate::steam::STEAM;

/// The folder of the user.
pub const HOME: &str = "Home";
/// Folders with a fixed place inside the folder of a user, unless that user has moved them.
const USUAL_FOLDERS: [(&str, &str); 8] = [
    ("Roaming", r"AppData\Roaming"),
    ("Local", r"AppData\Local"),
    ("Desktop", "Desktop"),
    ("Documents", "Documents"),
    ("Downloads", "Downloads"),
    ("Pictures", "Pictures"),
    ("Videos", "Videos"),
    ("Music", "Music"),
];

/// The name of a PC and its folders that can be elsewhere after Windows was installed again.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pc {
    pub name: String,
    /// See `SystemInfo`.
    #[serde(default)]
    pub installed_at: Option<u32>,
    pub folders: Vec<NamedPath>,
}

impl Pc {
    /// Nothing is known but the folder of the user, so the others are where Windows puts them.
    pub fn with_home(home: &Path) -> Self {
        let usual = USUAL_FOLDERS.iter().map(|(name, folder)| NamedPath::new(*name, home.join(folder)));
        Self { folders: usual.chain([NamedPath::new(HOME, home)]).collect(), ..Self::default() }
    }

    pub fn folder(&self, name: &str) -> Option<&Path> {
        self.folders.iter().find(|folder| folder.name == name).map(|folder| folder.path.as_path())
    }

    /// The closest folder that contains a path.
    pub fn folder_of(&self, path: &Path) -> Option<&NamedPath> {
        let around = self.folders.iter().filter(|folder| is_same_or_inside(path, &folder.path));
        around.max_by_key(|folder| folder.path.as_os_str().len())
    }
}

impl SystemInfo {
    pub fn pc(&self) -> Pc {
        let own = [(HOME, &self.home), ("Roaming", &self.roaming), ("Local", &self.local)];
        let own = own.into_iter().chain(self.steam.iter().map(|steam| (STEAM, &steam.folder)));
        let own = own.map(|(name, path)| NamedPath::new(name, path));
        let name = env::var("COMPUTERNAME").unwrap_or_default();
        Pc { name, installed_at: self.installed_at, folders: own.chain(self.folders.iter().cloned()).collect() }
    }
}
