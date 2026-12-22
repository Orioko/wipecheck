use std::path::{Path, PathBuf};

use super::profile_names::name_profiles;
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

/// The name that the browser itself shows for a profile. The folder is only called `Profile 1`.
fn visible_name(profile: &Path) -> String {
    let folder = base_name(profile);
    let state = profile.parent().and_then(|data| read_json(&data.join("Local State")));
    let name = state.as_ref().and_then(|state| state["profile"]["info_cache"][folder.as_str()]["name"].as_str());
    name.filter(|name| !name.trim().is_empty()).map_or(folder.clone(), str::to_owned)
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
    let finding = Finding::new(Category::Browsers, browser.to_owned(), profile, fate, reason).manual_step(Some(step));
    Some(if has_bookmarks { finding.copy_files(profile, vec![bookmarks]) } else { finding })
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let profiles_of = |browser: &Browser| {
        let profiles = list_profiles(&browser.data_folder(context.system));
        let to_named = |profile: &PathBuf| Some((visible_name(profile), to_finding(browser.name, profile)?));
        name_profiles(browser.name, profiles.iter().filter_map(to_named).collect())
    };
    BROWSERS.iter().flat_map(profiles_of).collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_profile_has_the_name_that_the_browser_shows() {
        let data = tempfile::tempdir().unwrap();
        let profile = data.path().join("Profile 1");
        assert_eq!(visible_name(&profile), "Profile 1");
        fs::write(data.path().join("Local State"), r#"{"profile":{"info_cache":{"Profile 1":{"name":"Work"}}}}"#)
            .unwrap();
        assert_eq!(visible_name(&profile), "Work");
    }
}
