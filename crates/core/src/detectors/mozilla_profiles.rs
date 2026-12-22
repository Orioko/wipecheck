use std::path::{Path, PathBuf};

use super::profile_names::name_profiles;
use crate::context::ScanContext;
use crate::files::probe::list_folders;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::{Category, Fate};
use crate::mozilla::{MOZILLA_APPS, MozillaApp, is_profile_open};

/// Profiles are called `abcd1234.default-release-1796394294845`, and only the middle says something.
fn visible_name(profile: &Path) -> String {
    let name = profile.extension().unwrap_or(profile.as_os_str()).to_string_lossy();
    let readable = name.trim_end_matches(|character: char| character.is_ascii_digit()).trim_end_matches('-');
    if readable.is_empty() { name.into_owned() } else { readable.to_owned() }
}

fn to_finding(app: &MozillaApp, profile: &Path, context: &ScanContext) -> Finding {
    let (fate, reason, step) = if profile.join("signedInUser.json").is_file() {
        (Fate::Cloud, Message::MozillaSignedIn, Some(Message::CheckSyncHint))
    } else {
        let close = is_profile_open(profile).then(|| Message::CloseAppHint { app: app.name.into() });
        (Fate::Lost, Message::MozillaWithoutAccount, close)
    };
    Finding::new(Category::Browsers, app.name.to_owned(), profile, fate, reason)
        .manual_step(step)
        .size(context.measure_folder(profile, &[]).ok().map(|size| size.bytes))
        .sensitive(true)
        .copy_folder(profile, Vec::new())
}

fn detect_app(app: &MozillaApp, context: &ScanContext) -> Vec<Finding> {
    let mut profiles = list_folders(&context.system.roaming.join(app.profiles));
    profiles.retain(|profile| profile.join(app.marker).is_file());
    let to_named = |profile: &PathBuf| (visible_name(profile), to_finding(app, profile, context));
    name_profiles(app.name, profiles.iter().map(to_named).collect())
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    MOZILLA_APPS.iter().flat_map(|app| detect_app(app, context)).collect()
}
