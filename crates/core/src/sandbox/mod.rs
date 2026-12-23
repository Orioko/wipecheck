//! A made-up Windows profile for tests, demos and screenshots.

mod fresh_pc;
pub mod repos;
mod settings;
mod winget;

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::cloud::UploadMarks;
use crate::system::{NamedPath, Steam, SystemInfo};
pub use fresh_pc::create_fresh_pc;
use repos::create_repos;
use settings::create_old_settings;
use winget::{create_winget, list_apps};

const DUMMY_KEY: &str = "-----BEGIN OPENSSH PRIVATE KEY-----\nnot-a-real-key\n-----END OPENSSH PRIVATE KEY-----\n";

fn put(file: PathBuf, content: impl AsRef<[u8]>) -> io::Result<()> {
    fs::create_dir_all(file.parent().unwrap_or(&file))?;
    fs::write(file, content)
}

/// Looks large and takes no time to write.
fn put_large(file: &Path, bytes: u64) -> io::Result<()> {
    fs::create_dir_all(file.parent().unwrap_or(file))?;
    File::create(file)?.set_len(bytes)
}

pub fn create_sandbox(root: &Path) -> io::Result<SystemInfo> {
    let home = root.join("home");
    let roaming = home.join(r"AppData\Roaming");
    let local = home.join(r"AppData\Local");
    let one_drive = home.join("OneDrive");
    let new_invoice = one_drive.join(r"Invoices\december.pdf");
    let vault = home.join("Second Brain");
    let chrome = local.join(r"Google\Chrome\User Data\Default");
    let steam = root.join("Steam");
    let edge = local.join(r"Microsoft\Edge\User Data\Default");

    create_repos(&home.join("projects"), &root.join("remotes"))?;
    put(home.join(r".ssh\id_ed25519"), DUMMY_KEY)?;
    put(home.join(r".ssh\id_ed25519.pub"), "demo\n")?;
    put(home.join(".gitconfig"), "demo\n")?;
    put(home.join(r".claude\projects\shop\chat.jsonl"), vec![0; 900_000])?;
    put(home.join(r".ollama\models\blobs\model"), vec![0; 4_000_000])?;
    put(home.join(r"Desktop\tax-2026.pdf"), vec![0; 320_000])?;
    put(home.join(r"Downloads\setup.exe"), vec![0; 2_400_000])?;
    put(home.join(r"Documents\passwords.kdbx"), vec![0; 4_000])?;
    put(home.join(r"Documents\My Games\Skyrim\save1.ess"), vec![0; 1_300_000])?;
    put(home.join(r"Saved Games\Hollow Knight\user1.dat"), vec![0; 80_000])?;
    put(one_drive.join(r"Pictures\trip.jpg"), vec![0; 2_000_000])?;
    put(one_drive.join(r"Invoices\november.pdf"), vec![0; 40_000])?;
    put(new_invoice.clone(), vec![0; 60_000])?;
    put(vault.join("Ideas.md"), "demo\n")?;
    put(roaming.join(r"obsidian\obsidian.json"), json!({ "vaults": { "one": { "path": &vault } } }).to_string())?;
    put(roaming.join(r"Code\User\settings.json"), "{}\n")?;
    put(roaming.join(r"Telegram Desktop\tdata\key_datas"), vec![0; 240_000])?;
    put_large(&roaming.join(r"Telegram Desktop\tdata\user_data\media"), 12_000_000)?;
    put(roaming.join(r"Blender Foundation\Blender\5.0\config\startup.blend"), vec![0; 700_000])?;
    put(local.join(r"Blender Foundation\Blender\Cache\preview"), vec![0; 90_000])?;
    put_large(&roaming.join(r"Blender Foundation\Blender\5.0\scripts\addons\models.zip"), 15_000_000)?;
    put(local.join(r"Packages\5319275A.WhatsAppDesktop_cv1g1gvanyjgm\LocalState\messages.db"), vec![0; 510_000])?;
    put(steam.join(r"userdata\100\632470\remote\save.ntwtf"), vec![0; 620_000])?;
    put(steam.join(r"userdata\100\632470\remotecache.vdf"), "demo\n")?;
    put(steam.join(r"userdata\100\760\remote\632470\screenshots\one.jpg"), vec![0; 900_000])?;
    let bookmarks = json!({ "roots": { "other": { "children": [{ "type": "url" }] } } }).to_string();
    put(chrome.join("Preferences"), "{}")?;
    put(chrome.join("Bookmarks"), &bookmarks)?;
    put(chrome.join("Login Data"), "demo")?;
    let account = json!({ "user_name": "demo@example.com", "is_consented_primary_account": true });
    let state = json!({ "profile": { "info_cache": { "Default": account } } });
    put(edge.with_file_name("Local State"), state.to_string())?;
    put(edge.join("Preferences"), "{}")?;
    put(edge.join("Bookmarks"), &bookmarks)?;

    Ok(SystemInfo {
        installed_at: Some(1),
        folders: vec![
            NamedPath::new("Desktop", home.join("Desktop")),
            NamedPath::new("Documents", home.join("Documents")),
            NamedPath::new("Downloads", home.join("Downloads")),
            NamedPath::new("Pictures", one_drive.join("Pictures")),
        ],
        cloud_roots: vec![NamedPath::new("OneDrive", one_drive)],
        uploads: UploadMarks::Waiting(vec![new_invoice]),
        apps: list_apps(),
        system_drive: root.to_string_lossy().chars().take(2).collect(),
        drives: Vec::new(),
        closed_drives: Vec::new(),
        encrypted_drives: Vec::new(),
        beside_windows: Vec::new(),
        unknown_disks: Vec::new(),
        windows_bytes: None,
        wsl_distros: Vec::new(),
        steam: Some(Steam { folder: steam, games: [("632470".to_owned(), "Disco Elysium".to_owned())].into() }),
        winget: Some(create_winget(root)?),
        program_folders: vec![root.join("Program Files")],
        copy_places: vec![root.join("backup")],
        settings: create_old_settings(root)?,
        home,
        roaming,
        local,
    })
}
