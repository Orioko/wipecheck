mod bitlocker;
mod bus;
mod device;
mod disks;
pub mod drives;
mod pc;
mod read;
mod registry;
pub mod this_pc;

use std::path::{Path, PathBuf};

pub use drives::Drive;
pub use pc::{HOME, Pc};
pub use read::read_system_info;
pub use registry::windows_installed_at;

use serde::{Deserialize, Serialize};

use crate::cloud::UploadMarks;
use crate::files::paths::path_key;
use crate::settings::SettingsSource;
pub use crate::steam::Steam;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NamedPath {
    pub name: String,
    pub path: PathBuf,
}

impl NamedPath {
    pub fn new(name: impl Into<String>, path: impl Into<PathBuf>) -> Self {
        Self { name: name.into(), path: path.into() }
    }
}

#[derive(Clone, Debug)]
pub struct InstalledApp {
    pub name: String,
    pub version: String,
    pub folder: Option<PathBuf>,
}

/// A drive on the same disk as Windows.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Neighbour {
    /// A letter with a colon.
    pub drive: String,
    /// Nothing if the drive does not open.
    pub total_bytes: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct SystemInfo {
    /// Tells one Windows of a PC from the next one. Seconds since 1970, if Windows says it.
    pub installed_at: Option<u32>,
    pub home: PathBuf,
    pub roaming: PathBuf,
    pub local: PathBuf,
    pub system_drive: String,
    pub drives: Vec<Drive>,
    /// Drives that Windows lists but cannot open.
    pub closed_drives: Vec<PathBuf>,
    pub encrypted_drives: Vec<PathBuf>,
    pub beside_windows: Vec<Neighbour>,
    /// Letters of drives that may be on the same disk as Windows.
    pub unknown_disks: Vec<String>,
    /// The size of the drive with Windows.
    pub windows_bytes: Option<u64>,
    pub folders: Vec<NamedPath>,
    pub cloud_roots: Vec<NamedPath>,
    pub uploads: UploadMarks,
    pub apps: Vec<InstalledApp>,
    pub wsl_distros: Vec<NamedPath>,
    pub steam: Option<Steam>,
    pub winget: Option<PathBuf>,
    /// `C:\Program Files` and the one for older programs.
    pub program_folders: Vec<PathBuf>,
    /// Where to look for earlier copies. None of these is on the drive with Windows.
    pub copy_places: Vec<PathBuf>,
    pub settings: SettingsSource,
}

impl SystemInfo {
    pub fn is_windows_drive(&self, root: &Path) -> bool {
        path_key(root) == self.system_drive.to_lowercase()
    }
}
