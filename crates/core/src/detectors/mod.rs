mod ai_models;
mod app_settings;
mod chromium_browsers;
mod cloud_folders;
mod earlier_copies;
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
mod other_accounts;
mod personal_folders;
mod profile_names;
mod recovery_keys;
mod repo_summary;
mod repos;
mod root_repos;
mod saves_in_programs;
mod ssh_keys;
mod steam_data;
mod unknown_apps;
mod unreal_leftovers;
mod virtual_disks;
mod windows_settings;

use crate::context::Detector;
use crate::message::Message;

pub const SPECIFIC_DETECTORS: [Detector; 20] = [
    Detector { label: Message::CheckSshKeys, detect: ssh_keys::detect },
    Detector { label: Message::CheckGpgKeys, detect: gpg_keys::detect },
    Detector { label: Message::CheckEnvFiles, detect: env_files::detect },
    Detector { label: Message::CheckKeyFiles, detect: key_files::detect },
    Detector { label: Message::CheckEncryption, detect: recovery_keys::detect },
    Detector { label: Message::CheckRepos, detect: repos::detect },
    Detector { label: Message::CheckHomeRepo, detect: root_repos::detect },
    Detector { label: Message::CheckObsidian, detect: obsidian_vaults::detect },
    Detector { label: Message::CheckGameSaves, detect: game_saves::detect },
    Detector { label: Message::CheckUnitySaves, detect: local_low_saves::detect },
    Detector { label: Message::CheckSteam, detect: steam_data::detect },
    Detector { label: Message::CheckSavesInPrograms, detect: saves_in_programs::detect },
    Detector { label: Message::CheckBrowsers, detect: chromium_browsers::detect },
    Detector { label: Message::CheckMozilla, detect: mozilla_profiles::detect },
    Detector { label: Message::CheckAppSettings, detect: app_settings::detect },
    Detector { label: Message::CheckWindowsSettings, detect: windows_settings::detect },
    Detector { label: Message::CheckVirtualDisks, detect: virtual_disks::detect },
    Detector { label: Message::CheckModels, detect: ai_models::detect },
    Detector { label: Message::CheckEarlierCopies, detect: earlier_copies::detect },
    Detector { label: Message::CheckPrograms, detect: installed_apps::detect },
];

/// These run last, because they leave out everything the specific detectors have listed.
pub const FOLDER_DETECTORS: [Detector; 7] = [
    Detector { label: Message::CheckPersonalFolders, detect: personal_folders::detect },
    Detector { label: Message::CheckClouds, detect: cloud_folders::detect },
    Detector { label: Message::CheckOtherFolders, detect: loose_folders::detect },
    Detector { label: Message::CheckOtherAccounts, detect: other_accounts::detect },
    Detector { label: Message::CheckLooseFiles, detect: loose_files::detect },
    Detector { label: Message::CheckHiddenFolders, detect: hidden_folders::detect },
    Detector { label: Message::CheckUnknownApps, detect: unknown_apps::detect },
];
