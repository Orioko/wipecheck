use std::io;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::put;
use crate::system::InstalledApp;

const PROGRAM: &str = include_str!("winget.cmd");
/// The name, the version and the ID in the catalogue.
const PROGRAMS: [(&str, &str, Option<&str>); 9] = [
    ("Blender", "5.0", Some("BlenderFoundation.Blender")),
    ("Epson Scan 2", "6.7", None),
    ("Firefox", "150.0", Some("Mozilla.Firefox")),
    ("Microsoft Visual C++ v14 Redistributable (x64)", "14.51", Some("Microsoft.VCRedist.2015+.x64")),
    ("Obsidian", "1.9", Some("Obsidian.Obsidian")),
    ("Python 3.13.5 (64-bit)", "3.13.5", Some("Python.Python.3.13")),
    ("Steam", "", Some("Valve.Steam")),
    ("Telegram Desktop", "6.2", Some("Telegram.TelegramDesktop")),
    ("Wacom Tablet", "6.4", None),
];

pub fn list_apps() -> Vec<InstalledApp> {
    let to_app = |(name, version, _): (&str, &str, _)| InstalledApp {
        name: name.to_owned(),
        version: version.to_owned(),
        folder: None,
    };
    PROGRAMS.map(to_app).to_vec()
}

/// A script that answers like winget.
pub fn create_winget(root: &Path) -> io::Result<PathBuf> {
    let folder = root.join("winget");
    let known = PROGRAMS.iter().filter_map(|(name, version, id)| Some((name, version, (*id)?)));
    let packages: Vec<_> = known.clone().map(|(.., id)| json!({ "PackageIdentifier": id })).collect();
    let table: String = known.map(|(name, version, id)| format!("{name:<50} {id:<40} {version} \r\n")).collect();
    put(folder.join("export.json"), json!({ "Sources": [{ "Packages": packages }] }).to_string())?;
    put(folder.join("list.txt"), table)?;
    put(folder.join("winget.cmd"), PROGRAM)?;
    Ok(folder.join("winget.cmd"))
}
