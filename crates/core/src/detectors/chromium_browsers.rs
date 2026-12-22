use std::path::{Path, PathBuf};

use serde_json::Value;

use super::profile_names::name_profiles;
use crate::browsers::{BROWSERS, Browser};
use crate::context::ScanContext;
use crate::files::paths::base_name;
use crate::files::probe::{list_folders, read_json};
use crate::files::sqlite::count_rows;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::{Category, Fate};

/// Yandex Browser keeps passwords in a file of its own.
const PASSWORD_FILES: [&str; 2] = ["Login Data", "Ya Passman Data"];
const SAVED_PASSWORDS: &str = "SELECT count(*) FROM logins WHERE blacklisted_by_user = 0";

enum Account {
    None,
    /// The browser knows the account, but what was saved before can still be only on this PC.
    SignedIn,
    Synced,
}

fn list_profiles(folder: &Path) -> Vec<PathBuf> {
    let is_profile = |path: &PathBuf| {
        let name = base_name(path);
        name == "Default" || name.starts_with("Profile ")
    };
    let nested = list_folders(folder).into_iter().filter(is_profile);
    [folder.to_owned()].into_iter().chain(nested).filter(|profile| profile.join("Preferences").is_file()).collect()
}

/// What the browser itself remembers about a profile.
fn read_state(profile: &Path) -> Value {
    let state = profile.parent().and_then(|data| read_json(&data.join("Local State")));
    state.map_or(Value::Null, |state| state["profile"]["info_cache"][base_name(profile).as_str()].clone())
}

fn is_filled(value: &Value) -> bool {
    value.as_str().is_some_and(|text| !text.trim().is_empty())
}

/// An account on a web page is not an account of the browser, so the list of known accounts does not help here.
fn find_account(profile: &Path, state: &Value) -> Account {
    let preferences = read_json(&profile.join("Preferences")).unwrap_or_default();
    let has_sync =
        state["is_consented_primary_account"] == true || preferences["google"]["services"]["consented_to_sync"] == true;
    match is_filled(&state["user_name"]) || is_filled(&state["gaia_id"]) {
        true if has_sync => Account::Synced,
        true => Account::SignedIn,
        false => Account::None,
    }
}

fn has_link(bookmarks: &Value) -> bool {
    match bookmarks {
        Value::Object(fields) => fields.get("type").is_some_and(|kind| kind == "url") || fields.values().any(has_link),
        Value::Array(entries) => entries.iter().any(has_link),
        _ => false,
    }
}

/// Bookmarks that cannot be read may be there.
fn has_bookmarks(file: &Path) -> bool {
    file.is_file() && read_json(file).is_none_or(|bookmarks| has_link(&bookmarks))
}

/// Passwords that cannot be counted may be there. Those of the account are in another file.
fn has_passwords(profile: &Path) -> bool {
    let files = PASSWORD_FILES.map(|name| profile.join(name)).into_iter().filter(|file| file.is_file());
    files.map(|file| count_rows(&file, SAVED_PASSWORDS)).any(|count| count != Some(0))
}

/// The name that the browser itself shows for a profile. The folder is only called `Profile 1`.
fn visible_name(profile: &Path, state: &Value) -> String {
    let name = state["name"].as_str().filter(|name| !name.trim().is_empty());
    name.map_or_else(|| base_name(profile), str::to_owned)
}

fn to_finding(browser: &str, profile: &Path, state: &Value) -> Option<Finding> {
    let bookmarks = profile.join("Bookmarks");
    let has_bookmarks = has_bookmarks(&bookmarks);
    let has_passwords = has_passwords(profile);
    let export = has_passwords.then_some(Message::ExportPasswordsHint);
    let (fate, reason, step) = match find_account(profile, state) {
        Account::None if !has_bookmarks && !has_passwords => return None,
        Account::None => (Fate::Lost, Message::BrowserWithoutAccount, export),
        Account::SignedIn if has_bookmarks || has_passwords => (Fate::Lost, Message::BrowserPartlyInAccount, export),
        _ => (Fate::Cloud, Message::BrowserSignedIn, Some(Message::CheckSyncHint)),
    };
    let finding = Finding::new(Category::Browsers, browser.to_owned(), profile, fate, reason).manual_step(step);
    Some(if has_bookmarks { finding.copy_files(profile, vec![bookmarks]) } else { finding })
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let profiles_of = |browser: &Browser| {
        let profiles = list_profiles(&browser.data_folder(context.system));
        let to_named = |profile: &PathBuf| {
            let state = read_state(profile);
            Some((visible_name(profile, &state), to_finding(browser.name, profile, &state)?))
        };
        name_profiles(browser.name, profiles.iter().filter_map(to_named).collect())
    };
    BROWSERS.iter().flat_map(profiles_of).collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;
    use tempfile::TempDir;

    use super::*;

    struct Lab {
        data: TempDir,
        profile: PathBuf,
    }

    fn lab(state: &Value, bookmarks: &Value) -> Lab {
        let data = tempfile::tempdir().unwrap();
        let profile = data.path().join("Profile 1");
        fs::create_dir(&profile).unwrap();
        let state = json!({ "profile": { "info_cache": { "Profile 1": state } } });
        fs::write(data.path().join("Local State"), state.to_string()).unwrap();
        // Signing in to a web page fills this list too.
        fs::write(profile.join("Preferences"), json!({ "account_info": [{}] }).to_string()).unwrap();
        fs::write(profile.join("Bookmarks"), bookmarks.to_string()).unwrap();
        Lab { data, profile }
    }

    fn check(lab: &Lab) -> Option<Finding> {
        to_finding("Chrome", &lab.profile, &read_state(&lab.profile))
    }

    fn one_bookmark() -> Value {
        json!({ "roots": { "bookmark_bar": { "children": [{ "type": "url" }], "type": "folder" } } })
    }

    #[test]
    fn an_account_on_a_web_page_saves_nothing() {
        let found = check(&lab(&json!({}), &one_bookmark())).unwrap();
        assert_eq!((found.item.fate, found.item.reason), (Fate::Lost, Message::BrowserWithoutAccount));
    }

    #[test]
    fn bookmarks_outside_of_the_account_are_lost() {
        let found = check(&lab(&json!({ "user_name": "sam@example.com" }), &one_bookmark())).unwrap();
        assert_eq!((found.item.fate, found.item.reason), (Fate::Lost, Message::BrowserPartlyInAccount));
        assert!(found.item.can_copy && found.item.manual_step.is_none(), "the copy is enough without passwords");
    }

    #[test]
    fn a_profile_with_sync_only_needs_a_look() {
        let state = json!({ "user_name": "sam@example.com", "is_consented_primary_account": true });
        let found = check(&lab(&state, &one_bookmark())).unwrap();
        assert_eq!((found.item.fate, found.item.manual_step), (Fate::Cloud, Some(Message::CheckSyncHint)));
    }

    #[test]
    fn passwords_that_cannot_be_counted_are_not_ignored() {
        let lab = lab(&json!({}), &json!({}));
        assert!(check(&lab).is_none(), "nothing was saved in this profile");
        fs::write(lab.profile.join("Login Data"), "locked or damaged").unwrap();
        let found = check(&lab).unwrap();
        assert_eq!((found.item.fate, found.item.manual_step), (Fate::Lost, Some(Message::ExportPasswordsHint)));
        assert!(!found.item.can_copy);
    }

    #[test]
    fn a_profile_has_the_name_that_the_browser_shows() {
        let lab = lab(&json!({ "name": "Work" }), &json!({}));
        assert_eq!(visible_name(&lab.profile, &read_state(&lab.profile)), "Work");
        fs::remove_file(lab.data.path().join("Local State")).unwrap();
        assert_eq!(visible_name(&lab.profile, &read_state(&lab.profile)), "Profile 1");
    }
}
