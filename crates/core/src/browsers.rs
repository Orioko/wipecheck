use std::path::{Path, PathBuf};

use crate::files::probe::is_locked;
use crate::system::SystemInfo;

#[derive(Clone, Copy)]
enum DataBase {
    Local,
    Roaming,
}

/// Browsers do not let other programs open their settings, so the address is given to the user.
pub struct Browser {
    pub name: &'static str,
    pub program: &'static str,
    base: DataBase,
    data: &'static str,
    pub passwords_page: Option<&'static str>,
    pub sync_page: Option<&'static str>,
}

const fn browser(name: &'static str, program: &'static str, base: DataBase, data: &'static str) -> Browser {
    Browser { name, program, base, data, passwords_page: None, sync_page: None }
}

pub static BROWSERS: [Browser; 6] = [
    Browser {
        passwords_page: Some("chrome://password-manager/settings"),
        sync_page: Some("chrome://settings/syncSetup"),
        ..browser("Chrome", "chrome.exe", DataBase::Local, r"Google\Chrome\User Data")
    },
    Browser {
        passwords_page: Some("edge://wallet/passwords"),
        sync_page: Some("edge://settings/profiles/sync"),
        ..browser("Edge", "msedge.exe", DataBase::Local, r"Microsoft\Edge\User Data")
    },
    Browser {
        passwords_page: Some("brave://password-manager/settings"),
        sync_page: Some("brave://settings/braveSync"),
        ..browser("Brave", "brave.exe", DataBase::Local, r"BraveSoftware\Brave-Browser\User Data")
    },
    browser("Vivaldi", "vivaldi.exe", DataBase::Local, r"Vivaldi\User Data"),
    browser("Yandex Browser", "browser.exe", DataBase::Local, r"Yandex\YandexBrowser\User Data"),
    browser("Opera", "opera.exe", DataBase::Roaming, r"Opera Software\Opera Stable"),
];

impl Browser {
    pub fn data_folder(&self, system: &SystemInfo) -> PathBuf {
        match self.base {
            DataBase::Local => system.local.join(self.data),
            DataBase::Roaming => system.roaming.join(self.data),
        }
    }

    /// Finds the browser that owns a profile, together with the folder that holds all its profiles.
    pub fn of_profile(profile: &Path) -> Option<(&'static Self, &Path)> {
        let is_data = |folder: &Path, browser: &Browser| folder.ends_with(browser.data);
        profile.ancestors().find_map(|folder| {
            BROWSERS.iter().find(|browser| is_data(folder, browser)).map(|browser| (browser, folder))
        })
    }
}

/// All these browsers hold a file in the folder of their data while they run, and delete it at the end.
pub fn is_browser_open(data: &Path) -> bool {
    is_locked(&data.join("lockfile"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_leads_to_its_browser() {
        let data = r"C:\Users\sam\AppData\Local\Google\Chrome\User Data";
        let profile = Path::new(data).join("Profile 1");
        let (browser, folder) = Browser::of_profile(&profile).unwrap();
        assert_eq!((browser.name, folder), ("Chrome", Path::new(data)));
        assert!(Browser::of_profile(Path::new(r"C:\Users\sam\Documents")).is_none());
    }
}
