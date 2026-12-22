use std::path::Path;

use crate::files::probe::is_locked;

pub struct MozillaApp {
    pub name: &'static str,
    pub program: &'static str,
    pub profiles: &'static str,
    pub marker: &'static str,
}

pub static MOZILLA_APPS: [MozillaApp; 2] = [
    MozillaApp {
        name: "Firefox",
        program: "firefox.exe",
        profiles: r"Mozilla\Firefox\Profiles",
        marker: "places.sqlite",
    },
    MozillaApp {
        name: "Thunderbird",
        program: "thunderbird.exe",
        profiles: r"Thunderbird\Profiles",
        marker: "prefs.js",
    },
];

impl MozillaApp {
    pub fn of_profile(profile: &Path) -> Option<&'static Self> {
        let parent = profile.parent()?;
        MOZILLA_APPS.iter().find(|app| parent.ends_with(app.profiles))
    }
}

/// Profiles are called `abcd1234.default-release-1796394294845`, and only the middle says something.
pub fn visible_name(profile: &Path) -> String {
    let name = profile.extension().unwrap_or(profile.as_os_str()).to_string_lossy();
    let readable = name.trim_end_matches(|character: char| character.is_ascii_digit()).trim_end_matches('-');
    if readable.is_empty() { name.into_owned() } else { readable.to_owned() }
}

/// A running app keeps the lock file of its profile open and lets nobody else write to it.
pub fn is_profile_open(profile: &Path) -> bool {
    is_locked(&profile.join("parent.lock"))
}

#[cfg(test)]
mod tests {
    use std::fs::{self, OpenOptions};
    use std::os::windows::fs::OpenOptionsExt;

    use super::*;

    #[test]
    fn a_running_app_is_noticed_by_its_lock() {
        let profile = tempfile::tempdir().unwrap();
        assert!(!is_profile_open(profile.path()));
        let lock = profile.path().join("parent.lock");
        fs::write(&lock, "").unwrap();
        assert!(!is_profile_open(profile.path()));
        let _held = OpenOptions::new().write(true).share_mode(0).open(&lock).unwrap();
        assert!(is_profile_open(profile.path()));
    }
}
