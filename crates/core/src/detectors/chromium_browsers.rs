use std::path::{Path, PathBuf};

use crate::browsers::{BROWSERS, Browser};
use crate::context::ScanContext;
use crate::files::paths::base_name;
use crate::files::probe::{file_size, list_folders, read_json};
use crate::finding::Finding;
use crate::message::Message;
use crate::model::{Category, Fate};

const EMPTY_LOGIN_DB_BYTES: u64 = 64 * 1024;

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

fn to_finding(browser: &str, profile: &Path) -> Option<Finding> {
    let bookmarks = profile.join("Bookmarks");
    let has_bookmarks = bookmarks.is_file();
    let is_signed_in = is_signed_in(profile);
    let has_passwords = file_size(&profile.join("Login Data")) > EMPTY_LOGIN_DB_BYTES;
    if !is_signed_in && !has_bookmarks && !has_passwords {
        return None;
    }
    let (fate, reason, step) = if is_signed_in {
        (Fate::Cloud, Message::BrowserSignedIn, Message::CheckSyncHint)
    } else {
        (Fate::Lost, Message::BrowserWithoutAccount, Message::ExportPasswordsHint)
    };
    let name = base_name(profile);
    let title = if name.starts_with("Profile ") { format!("{browser} ({name})") } else { browser.to_owned() };
    let finding = Finding::new(Category::Browsers, title, profile, fate, reason).manual_step(Some(step));
    Some(if has_bookmarks { finding.copy_files(profile, vec![bookmarks]) } else { finding })
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let profiles_of = |browser: &Browser| {
        let profiles = list_profiles(&browser.data_folder(context.system));
        profiles.iter().filter_map(|profile| to_finding(browser.name, profile)).collect::<Vec<_>>()
    };
    BROWSERS.iter().flat_map(profiles_of).collect()
}
