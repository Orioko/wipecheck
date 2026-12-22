//! Browsers and mail programs find only the profiles that they have made themselves, and overwrite files while they run.

use std::fs;
use std::path::{Path, PathBuf};

use crate::browsers::{Browser, is_browser_open};
use crate::files::probe::list_folders;
use crate::message::Message;
use crate::mozilla::{MozillaApp, is_profile_open, visible_name};

/// The new installation has given another name to the folder of the same profile.
fn find_mozilla_profile(app: &MozillaApp, profile: &Path) -> Option<PathBuf> {
    let is_profile = |folder: &PathBuf| folder.join(app.marker).is_file();
    let old = Some(profile.to_owned()).filter(is_profile);
    old.or_else(|| {
        let mut profiles = list_folders(profile.parent()?);
        profiles.retain(|folder| is_profile(folder) && visible_name(folder) == visible_name(profile));
        profiles
            .into_iter()
            .max_by_key(|folder| fs::metadata(folder.join(app.marker)).and_then(|info| info.modified()).ok())
    })
}

/// The profile on this PC that takes the files of the saved one.
pub fn find_profile(saved: PathBuf) -> Result<PathBuf, Message> {
    if let Some(app) = MozillaApp::of_profile(&saved) {
        return find_mozilla_profile(app, &saved).ok_or(Message::ProfileMissing { app: app.name.into() });
    }
    match Browser::of_profile(&saved) {
        Some((browser, _)) if !saved.is_dir() => Err(Message::ProfileMissing { app: browser.name.into() }),
        _ => Ok(saved),
    }
}

/// A profile of these programs works only as a whole.
pub fn is_whole_profile(profile: &Path) -> bool {
    MozillaApp::of_profile(profile).is_some()
}

/// The program that uses a profile right now.
pub fn find_open_app(profile: &Path) -> Option<&'static str> {
    if let Some(app) = MozillaApp::of_profile(profile) {
        return is_profile_open(profile).then_some(app.name);
    }
    let (browser, data) = Browser::of_profile(profile)?;
    is_browser_open(data).then_some(browser.name)
}
