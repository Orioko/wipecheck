use std::path::Path;

use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::files::probe::list_folders;
use crate::finding::Finding;
use crate::model::{Category, Fate};

struct MozillaApp {
    title: &'static str,
    folder: &'static str,
    marker: &'static str,
    manual_step: &'static str,
}

const APPS: [MozillaApp; 2] = [
    MozillaApp {
        title: "Firefox",
        folder: r"Mozilla\Firefox\Profiles",
        marker: "places.sqlite",
        manual_step: "Close Firefox before copying the profile.",
    },
    MozillaApp {
        title: "Thunderbird",
        folder: r"Thunderbird\Profiles",
        marker: "prefs.js",
        manual_step: "Close Thunderbird before copying the profile.",
    },
];

fn to_finding(app: &MozillaApp, title: String, profile: &Path) -> Finding {
    let (fate, reason) = if profile.join("signedInUser.json").is_file() {
        (Fate::Cloud, "Signed in to a Mozilla account, which does not prove that sync is on")
    } else {
        (Fate::Lost, "The full profile with passwords exists only here")
    };
    Finding::new(Category::Browsers, title, profile, fate, reason)
        .manual_step(Some(app.manual_step))
        .size(measure_folder(profile, &[]).ok().map(|size| size.bytes))
        .sensitive(true)
        .copy_folder(profile, Vec::new())
}

fn detect_app(app: &MozillaApp, roaming: &Path) -> Vec<Finding> {
    let mut profiles = list_folders(&roaming.join(app.folder));
    profiles.retain(|profile| profile.join(app.marker).is_file());
    let has_many = profiles.len() > 1;
    let title_of = |profile: &Path| match profile.extension() {
        Some(name) if has_many => format!("{} ({})", app.title, name.to_string_lossy()),
        _ => app.title.to_owned(),
    };
    profiles.iter().map(|profile| to_finding(app, title_of(profile), profile)).collect()
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    APPS.iter().flat_map(|app| detect_app(app, &context.system.roaming)).collect()
}
