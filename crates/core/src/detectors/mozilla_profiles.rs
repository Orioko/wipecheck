use std::path::Path;

use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::files::probe::list_folders;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::{Category, Fate};
use crate::mozilla::{MOZILLA_APPS, MozillaApp, is_profile_open};

fn to_finding(app: &MozillaApp, title: String, profile: &Path) -> Finding {
    let (fate, reason, step) = if profile.join("signedInUser.json").is_file() {
        (Fate::Cloud, Message::MozillaSignedIn, Some(Message::CheckSyncHint))
    } else {
        let close = is_profile_open(profile).then(|| Message::CloseAppHint { app: app.name.into() });
        (Fate::Lost, Message::MozillaWithoutAccount, close)
    };
    Finding::new(Category::Browsers, title, profile, fate, reason)
        .manual_step(step)
        .size(measure_folder(profile, &[]).ok().map(|size| size.bytes))
        .sensitive(true)
        .copy_folder(profile, Vec::new())
}

fn detect_app(app: &MozillaApp, roaming: &Path) -> Vec<Finding> {
    let mut profiles = list_folders(&roaming.join(app.profiles));
    profiles.retain(|profile| profile.join(app.marker).is_file());
    let has_many = profiles.len() > 1;
    let title_of = |profile: &Path| match profile.extension() {
        Some(name) if has_many => format!("{} ({})", app.name, name.to_string_lossy()),
        _ => app.name.to_owned(),
    };
    profiles.iter().map(|profile| to_finding(app, title_of(profile), profile)).collect()
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    MOZILLA_APPS.iter().flat_map(|app| detect_app(app, &context.system.roaming)).collect()
}
