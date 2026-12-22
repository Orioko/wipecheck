use std::path::PathBuf;

use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::{HKEY, RegKey};

use super::{InstalledApp, NamedPath, Steam};

const UNINSTALL_KEYS: [(HKEY, &str); 3] = [
    (HKEY_LOCAL_MACHINE, r"Software\Microsoft\Windows\CurrentVersion\Uninstall"),
    (HKEY_LOCAL_MACHINE, r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
    (HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Uninstall"),
];

fn subkeys(root: HKEY, path: &str) -> Vec<RegKey> {
    let Ok(key) = RegKey::predef(root).open_subkey_with_flags(path, KEY_READ) else { return Vec::new() };
    key.enum_keys().flatten().filter_map(|name| key.open_subkey_with_flags(name, KEY_READ).ok()).collect()
}

fn text(key: &RegKey, name: &str) -> Option<String> {
    let value: String = key.get_value(name).ok()?;
    let value = value.trim().trim_matches('"');
    (!value.is_empty()).then(|| value.to_owned())
}

fn read_app(key: &RegKey) -> Option<InstalledApp> {
    let is_hidden = key.get_value::<u32, _>("SystemComponent").is_ok_and(|flag| flag == 1);
    if is_hidden || text(key, "ParentKeyName").is_some() {
        return None;
    }
    Some(InstalledApp {
        name: text(key, "DisplayName")?,
        version: text(key, "DisplayVersion").unwrap_or_default(),
        folder: text(key, "InstallLocation").map(PathBuf::from).filter(|folder| folder.parent().is_some()),
    })
}

pub fn installed_apps() -> Vec<InstalledApp> {
    UNINSTALL_KEYS.iter().flat_map(|(root, path)| subkeys(*root, path)).filter_map(|key| read_app(&key)).collect()
}

pub fn windows_installed_at() -> Option<u32> {
    let version =
        RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion").ok()?;
    version.get_value("InstallDate").ok()
}

pub fn wsl_distros() -> Vec<NamedPath> {
    subkeys(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Lxss")
        .iter()
        .filter_map(|key| {
            let folder = text(key, "BasePath")?;
            Some(NamedPath::new(text(key, "DistributionName")?, folder.trim_start_matches(r"\\?\")))
        })
        .collect()
}

fn steam_folder() -> Option<PathBuf> {
    let places = [
        (HKEY_LOCAL_MACHINE, r"Software\WOW6432Node\Valve\Steam", "InstallPath"),
        (HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
    ];
    let read = |(root, path, name): &(HKEY, &str, &str)| text(&RegKey::predef(*root).open_subkey(path).ok()?, name);
    let mut folders = places.iter().filter_map(read).map(|folder| PathBuf::from(folder.replace('/', r"\")));
    folders.find(|folder| folder.is_dir())
}

pub fn read_steam() -> Option<Steam> {
    let games = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam\Apps").ok();
    let read_name =
        |games: &RegKey, number: String| Some((number.clone(), text(&games.open_subkey(number).ok()?, "Name")?));
    let list = |games: &RegKey| games.enum_keys().flatten().filter_map(|number| read_name(games, number)).collect();
    Some(Steam { folder: steam_folder()?, games: games.as_ref().map(list).unwrap_or_default() })
}

pub fn one_drive_roots() -> Vec<NamedPath> {
    subkeys(HKEY_CURRENT_USER, r"Software\Microsoft\OneDrive\Accounts")
        .iter()
        .filter_map(|key| Some(NamedPath::new("OneDrive", text(key, "UserFolder")?)))
        .collect()
}
