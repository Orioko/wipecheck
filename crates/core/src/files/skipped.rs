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

const SYSTEM: [&str; 16] = [
    "amd",
    "config.msi",
    "documents and settings",
    "intel",
    "msocache",
    "nvidia",
    "onedrivetemp",
    "perflogs",
    "program files",
    "program files (x86)",
    "programdata",
    "recovery",
    "system volume information",
    "windows",
    "windows.old",
    "inetpub",
];

const GAME_LIBRARIES: [&str; 7] =
    ["battle.net", "epic games", "gog games", "riot games", "steamlibrary", "windowsapps", "xboxgames"];

fn is_listed(name: &str, list: &[&str]) -> bool {
    list.contains(&name.to_lowercase().as_str())
}

pub fn is_regenerable(name: &str) -> bool {
    is_listed(name, &REGENERABLE)
}

pub fn is_system_folder(name: &str) -> bool {
    name.starts_with('$') || is_listed(name, &SYSTEM)
}

pub fn is_game_library(name: &str) -> bool {
    is_listed(name, &GAME_LIBRARIES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_folders_are_recognised_in_any_case() {
        assert!(is_system_folder("$WINDOWS.~TMP"));
        assert!(is_system_folder("Program Files"));
        assert!(!is_system_folder("Projects"));
        assert!(is_regenerable("Node_Modules"));
        assert!(is_game_library("SteamLibrary"));
    }
}
