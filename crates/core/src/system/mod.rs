pub mod drives;
mod read;
mod registry;
mod usb;

use std::path::PathBuf;

pub use drives::Drive;
pub use read::read_system_info;

#[derive(Clone, Debug)]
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
    pub home: PathBuf,
    pub roaming: PathBuf,
    pub local: PathBuf,
    pub system_drive: String,
    pub drives: Vec<Drive>,
    pub folders: Vec<NamedPath>,
    pub cloud_roots: Vec<NamedPath>,
    pub apps: Vec<InstalledApp>,
    pub wsl_distros: Vec<NamedPath>,
}
