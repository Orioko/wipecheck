use std::path::Path;

use crate::wide::to_verbatim;

const REGENERABLE: [&str; 11] = [
    "node_modules",
    ".venv",
    "venv",
    "__pycache__",
    ".pytest_cache",
    ".next",
    ".nuxt",
    ".turbo",
    ".parcel-cache",
    ".gradle",
    ".pnpm-store",
];

const SYSTEM: [&str; 8] = [
    "config.msi",
    "msocache",
    "program files",
    "program files (x86)",
    "programdata",
    "system volume information",
    "windows",
    "windows.old",
];

/// On other drives these are ordinary names that anyone can give to a folder.
const ON_WINDOWS_DRIVE: [&str; 8] =
    ["amd", "documents and settings", "inetpub", "intel", "nvidia", "onedrivetemp", "perflogs", "recovery"];

const GAME_LIBRARIES: [&str; 7] =
    ["battle.net", "epic games", "gog games", "riot games", "steamlibrary", "windowsapps", "xboxgames"];

/// Folders in the home folder that tools download again. Their few settings files are listed on their own.
const TOOL_CACHES: [&str; 20] = [
    ".android",
    ".bun",
    ".cache",
    ".cargo",
    ".conda",
    ".deno",
    ".dotnet",
    ".expo",
    ".git",
    ".m2",
    ".npm",
    ".nuget",
    ".nvm",
    ".pyenv",
    ".rustup",
    ".storybook",
    ".templateengine",
    ".thumbnails",
    ".vscode",
    ".yarn",
];

fn is_listed(name: &str, list: &[&str]) -> bool {
    list.contains(&name.to_lowercase().as_str())
}

pub fn is_regenerable(name: &str) -> bool {
    is_listed(name, &REGENERABLE)
}

pub fn is_system_folder(name: &str, is_windows_drive: bool) -> bool {
    name.starts_with('$') || is_listed(name, &SYSTEM) || (is_windows_drive && is_listed(name, &ON_WINDOWS_DRIVE))
}

/// Windows puts these files into folders by itself, so a folder with nothing else is empty.
pub fn is_made_by_windows(name: &str) -> bool {
    is_listed(name, &["desktop.ini", "thumbs.db"])
}

/// Programs hold these files while they run, so nobody can read them. Only an empty one has nothing to lose.
pub fn is_empty_lock(file: &Path) -> bool {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    is_listed(&name, &["lock", ".lock", "lockfile", "parent.lock"])
        && to_verbatim(file).metadata().is_ok_and(|info| info.len() == 0)
}

pub fn is_tool_cache(name: &str) -> bool {
    is_listed(name, &TOOL_CACHES)
}

pub fn is_game_library(name: &str) -> bool {
    is_listed(name, &GAME_LIBRARIES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_folders_are_recognised_in_any_case() {
        assert!(is_system_folder("$WINDOWS.~TMP", false));
        assert!(is_system_folder("Program Files", false));
        assert!(is_system_folder("Recovery", true));
        assert!(!is_system_folder("Recovery", false));
        assert!(!is_system_folder("Projects", true));
        assert!(is_regenerable("Node_Modules"));
        assert!(is_game_library("SteamLibrary"));
    }
}
