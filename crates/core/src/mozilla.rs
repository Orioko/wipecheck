use std::fs::OpenOptions;
use std::path::Path;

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

/// A running app keeps the lock file of its profile open and lets nobody else write to it.
pub fn is_profile_open(profile: &Path) -> bool {
    let lock = profile.join("parent.lock");
    lock.is_file() && OpenOptions::new().write(true).open(lock).is_err()
}

#[cfg(test)]
mod tests {
    use std::fs;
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
