use std::path::{Path, PathBuf};

use crate::context::ScanContext;
use crate::files::paths::base_name;
use crate::files::probe::{file_size, list_folders, read_json};
use crate::finding::{CopyPlan, Finding};
use crate::model::{Category, Fate};
use crate::system::{NamedPath, SystemInfo};

const EMPTY_LOGIN_DB_BYTES: u64 = 64 * 1024;

fn list_browsers(system: &SystemInfo) -> [NamedPath; 6] {
    let SystemInfo { local, roaming, .. } = system;
    [
        NamedPath::new("Chrome", local.join(r"Google\Chrome\User Data")),
        NamedPath::new("Edge", local.join(r"Microsoft\Edge\User Data")),
        NamedPath::new("Brave", local.join(r"BraveSoftware\Brave-Browser\User Data")),
        NamedPath::new("Vivaldi", local.join(r"Vivaldi\User Data")),
        NamedPath::new("Yandex Browser", local.join(r"Yandex\YandexBrowser\User Data")),
        NamedPath::new("Opera", roaming.join(r"Opera Software\Opera Stable")),
    ]
}

fn list_profiles(folder: &Path) -> Vec<PathBuf> {
    let is_profile = |path: &PathBuf| {
        let name = base_name(path);
        name == "Default" || name.starts_with("Profile ")
    };
    let nested = list_folders(folder).into_iter().filter(is_profile);
    [folder.to_owned()].into_iter().chain(nested).filter(|profile| profile.join("Preferences").is_file()).collect()
}

fn is_signed_in(profile: &Path) -> bool {
    let preferences = read_json(&profile.join("Preferences"));
    let accounts = preferences.as_ref().and_then(|preferences| preferences["account_info"].as_array());
    accounts.is_some_and(|accounts| !accounts.is_empty())
}

fn to_finding(browser: &str, profile: PathBuf) -> Option<Finding> {
    let bookmarks = profile.join("Bookmarks");
    let has_bookmarks = bookmarks.is_file();
    let is_signed_in = is_signed_in(&profile);
    let has_passwords = file_size(&profile.join("Login Data")) > EMPTY_LOGIN_DB_BYTES;
    if !is_signed_in && !has_bookmarks && !has_passwords {
        return None;
    }
    let (fate, reason, step) = if is_signed_in {
        (
            Fate::Cloud,
            "Signed in to an account, which does not prove that sync is on",
            "Open sync settings and confirm that passwords and bookmarks are included.",
        )
    } else {
        (
            Fate::Lost,
            "No account: bookmarks, passwords and open tabs exist only here",
            "Export passwords from the browser. They are encrypted for this Windows install.",
        )
    };
    let name = base_name(&profile);
    let title = if name.starts_with("Profile ") { format!("{browser} ({name})") } else { browser.to_owned() };
    let finding = Finding::new(Category::Browsers, title, &profile, fate, reason).manual_step(Some(step));
    Some(if has_bookmarks { finding.copy(CopyPlan::Files { root: profile, paths: vec![bookmarks] }) } else { finding })
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let profiles_of = |browser: &NamedPath| {
        let profiles = list_profiles(&browser.path);
        profiles.into_iter().filter_map(|profile| to_finding(&browser.name, profile)).collect::<Vec<_>>()
    };
    list_browsers(context.system).iter().flat_map(profiles_of).collect()
}
