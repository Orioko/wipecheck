use std::fs;
use std::path::PathBuf;

use rayon::prelude::*;

use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::finding::Finding;
use crate::model::{Category, Fate};
use crate::system::SystemInfo;

#[derive(Clone, Copy)]
enum Base {
    Home,
    Roaming,
    Local,
}

struct KnownSetting {
    title: &'static str,
    base: Base,
    path: &'static str,
    reason: &'static str,
    sensitive: bool,
}

const fn plain(title: &'static str, base: Base, path: &'static str, reason: &'static str) -> KnownSetting {
    KnownSetting { title, base, path, reason, sensitive: false }
}

const fn private(title: &'static str, base: Base, path: &'static str, reason: &'static str) -> KnownSetting {
    KnownSetting { title, base, path, reason, sensitive: true }
}

const SETTINGS: [KnownSetting; 21] = [
    plain("Git config", Base::Home, ".gitconfig", "Name, aliases and signing setup"),
    private("npm config", Base::Home, ".npmrc", "May hold registry tokens"),
    private("AWS credentials", Base::Home, ".aws", "Profiles and access keys"),
    private("Kubernetes config", Base::Home, r".kube\config", "Cluster access"),
    private("Cargo credentials", Base::Home, r".cargo\credentials.toml", "Tokens for package registries"),
    private("Maven settings", Base::Home, r".m2\settings.xml", "May hold repository passwords"),
    private("Docker config", Base::Home, r".docker\config.json", "May hold registry logins"),
    private("Claude Code history", Base::Home, ".claude", "Chats, memory, skills and settings"),
    private("Codex history", Base::Home, ".codex", "Chats and settings"),
    plain("Code settings", Base::Roaming, r"Code\User\settings.json", "Editor preferences"),
    plain("Code key bindings", Base::Roaming, r"Code\User\keybindings.json", "Custom shortcuts"),
    plain("Code snippets", Base::Roaming, r"Code\User\snippets", "Your own snippets"),
    plain("Cursor settings", Base::Roaming, r"Cursor\User\settings.json", "Editor preferences"),
    plain("Cursor key bindings", Base::Roaming, r"Cursor\User\keybindings.json", "Custom shortcuts"),
    plain("Cursor snippets", Base::Roaming, r"Cursor\User\snippets", "Your own snippets"),
    plain(
        "Windows Terminal",
        Base::Local,
        r"Packages\Microsoft.WindowsTerminal_8wekyb3d8bbwe\LocalState\settings.json",
        "Profiles and colours",
    ),
    plain(
        "Sticky Notes",
        Base::Local,
        r"Packages\Microsoft.MicrosoftStickyNotes_8wekyb3d8bbwe\LocalState\plum.sqlite",
        "Notes from the Windows desktop",
    ),
    private("OBS Studio scenes", Base::Roaming, r"obs-studio\basic", "Scenes and stream profiles"),
    plain("Anki decks", Base::Roaming, "Anki2", "Decks and review history"),
    private("DBeaver connections", Base::Roaming, "DBeaverData", "Saved databases and scripts"),
    plain("JetBrains settings", Base::Roaming, "JetBrains", "IDE preferences and scratch files"),
];

fn locate(setting: &KnownSetting, system: &SystemInfo) -> PathBuf {
    let base = match setting.base {
        Base::Home => &system.home,
        Base::Roaming => &system.roaming,
        Base::Local => &system.local,
    };
    base.join(setting.path)
}

fn to_finding(setting: &KnownSetting, system: &SystemInfo) -> Option<Finding> {
    let target = locate(setting, system);
    let info = fs::metadata(&target).ok()?;
    let finding = Finding::new(Category::Settings, setting.title, &target, Fate::Lost, setting.reason)
        .sensitive(setting.sensitive);
    if info.is_file() {
        return Some(finding.size(Some(info.len())).copy_files(target.parent()?, vec![target.clone()]));
    }
    let size = measure_folder(&target, &[]).ok().filter(|size| size.files > 0)?;
    Some(finding.size(Some(size.bytes)).copy_folder(&target, Vec::new()))
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    SETTINGS.par_iter().filter_map(|setting| to_finding(setting, context.system)).collect()
}
