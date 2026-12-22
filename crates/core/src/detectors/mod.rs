mod env_files;
mod folder_finding;
mod game_saves;
mod key_files;
mod loose_folders;
mod obsidian_vaults;
mod personal_folders;
mod repos;
mod root_repos;
mod ssh_keys;

use crate::context::Detector;

pub const SPECIFIC_DETECTORS: [Detector; 7] = [
    Detector { label: "SSH keys", detect: ssh_keys::detect },
    Detector { label: ".env files", detect: env_files::detect },
    Detector { label: "Password databases and certificates", detect: key_files::detect },
    Detector { label: "Git repositories", detect: repos::detect },
    Detector { label: "Home folder repository", detect: root_repos::detect },
    Detector { label: "Obsidian vaults", detect: obsidian_vaults::detect },
    Detector { label: "Game saves", detect: game_saves::detect },
];

/// These run last, because they leave out everything the specific detectors have listed.
pub const FOLDER_DETECTORS: [Detector; 2] = [
    Detector { label: "Personal folders", detect: personal_folders::detect },
    Detector { label: "Other folders on your drives", detect: loose_folders::detect },
];
