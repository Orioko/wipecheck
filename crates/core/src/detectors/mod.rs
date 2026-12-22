mod env_files;
mod key_files;
mod repos;
mod root_repos;
mod ssh_keys;

use crate::context::Detector;

pub const SPECIFIC_DETECTORS: [Detector; 5] = [
    Detector { label: "SSH keys", detect: ssh_keys::detect },
    Detector { label: ".env files", detect: env_files::detect },
    Detector { label: "Password databases and certificates", detect: key_files::detect },
    Detector { label: "Git repositories", detect: repos::detect },
    Detector { label: "Home folder repository", detect: root_repos::detect },
];

/// These run last, because they leave out everything the specific detectors have listed.
pub const FOLDER_DETECTORS: [Detector; 0] = [];
