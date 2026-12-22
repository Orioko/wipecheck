mod bitlocker;
pub mod drives;
mod pc;
mod read;
mod registry;
pub mod this_pc;
mod usb;

use std::path::{Path, PathBuf};

pub use drives::Drive;
pub use pc::Pc;
pub use read::read_system_info;
pub use registry::windows_installed_at;

use serde::{Deserialize, Serialize};

use crate::files::paths::path_key;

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
    pub folders: Vec<NamedPath>,
    pub cloud_roots: Vec<NamedPath>,
    pub apps: Vec<InstalledApp>,
    pub wsl_distros: Vec<NamedPath>,
}

impl SystemInfo {
    pub fn is_windows_drive(&self, root: &Path) -> bool {
        path_key(root) == self.system_drive.to_lowercase()
    }
}
