mod ai_models;
mod app_settings;
mod chromium_browsers;
mod env_files;
mod folder_finding;
mod game_saves;
mod gpg_keys;
mod hidden_folders;
mod installed_apps;
mod key_files;
mod local_low_saves;
mod loose_files;
mod loose_folders;
mod mozilla_profiles;
mod obsidian_vaults;
mod personal_folders;
mod repo_summary;
mod repos;
mod root_repos;
mod ssh_keys;
mod virtual_disks;

use crate::context::Detector;

pub const SPECIFIC_DETECTORS: [Detector; 15] = [
    Detector { label: "SSH keys", detect: ssh_keys::detect },
    Detector { label: "GPG keys", detect: gpg_keys::detect },
    Detector { label: ".env files", detect: env_files::detect },
    Detector { label: "Password databases and certificates", detect: key_files::detect },
    Detector { label: "Git repositories", detect: repos::detect },
    Detector { label: "Home folder repository", detect: root_repos::detect },
    Detector { label: "Obsidian vaults", detect: obsidian_vaults::detect },
    Detector { label: "Game saves", detect: game_saves::detect },
    Detector { label: "Saves of Unity games", detect: local_low_saves::detect },
    Detector { label: "Browsers", detect: chromium_browsers::detect },
    Detector { label: "Firefox and Thunderbird", detect: mozilla_profiles::detect },
    Detector { label: "App settings", detect: app_settings::detect },
    Detector { label: "WSL and Docker", detect: virtual_disks::detect },
    Detector { label: "AI model caches", detect: ai_models::detect },
    Detector { label: "Installed programs", detect: installed_apps::detect },
];

/// These run last, because they leave out everything the specific detectors have listed.
pub const FOLDER_DETECTORS: [Detector; 4] = [
    Detector { label: "Personal folders", detect: personal_folders::detect },
    Detector { label: "Other folders on your drives", detect: loose_folders::detect },
    Detector { label: "Files outside folders", detect: loose_files::detect },
    Detector { label: "Hidden folders", detect: hidden_folders::detect },
];
