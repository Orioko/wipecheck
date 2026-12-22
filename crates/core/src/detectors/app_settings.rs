use std::fs;
use std::path::PathBuf;

use rayon::prelude::*;

use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::finding::Finding;
use crate::message::Message::{self, *};
use crate::message::Text;
use crate::model::{Category, Fate};
use crate::system::SystemInfo;

#[derive(Clone, Copy)]
enum Base {
    Home,
    Roaming,
    Local,
}

struct KnownSetting {
    title: Message,
    base: Base,
    path: &'static str,
    reason: Message,
    sensitive: bool,
}

const fn plain(title: Message, base: Base, path: &'static str, reason: Message) -> KnownSetting {
    KnownSetting { title, base, path, reason, sensitive: false }
}

const fn private(title: Message, base: Base, path: &'static str, reason: Message) -> KnownSetting {
    KnownSetting { title, base, path, reason, sensitive: true }
}

const VS_CODE: Text = Text::Borrowed("VS Code");
const CURSOR: Text = Text::Borrowed("Cursor");

static SETTINGS: [KnownSetting; 21] = [
    plain(AppConfig { app: Text::Borrowed("Git") }, Base::Home, ".gitconfig", HoldsGitIdentity),
    private(AppConfig { app: Text::Borrowed("npm") }, Base::Home, ".npmrc", MayHoldTokens),
    private(AppCredentials { app: Text::Borrowed("AWS") }, Base::Home, ".aws", HoldsAccessKeys),
    private(AppConfig { app: Text::Borrowed("Kubernetes") }, Base::Home, r".kube\config", HoldsClusterAccess),
    private(
        AppCredentials { app: Text::Borrowed("Cargo") },
        Base::Home,
        r".cargo\credentials.toml",
        HoldsRegistryTokens,
    ),
    private(AppSettings { app: Text::Borrowed("Maven") }, Base::Home, r".m2\settings.xml", MayHoldPasswords),
    private(AppConfig { app: Text::Borrowed("Docker") }, Base::Home, r".docker\config.json", MayHoldLogins),
    private(AppHistory { app: Text::Borrowed("Claude Code") }, Base::Home, ".claude", HoldsChatsAndMemory),
    private(AppHistory { app: Text::Borrowed("Codex") }, Base::Home, ".codex", HoldsChats),
    plain(AppSettings { app: VS_CODE }, Base::Roaming, r"Code\User\settings.json", HoldsEditorSettings),
    plain(AppKeyBindings { app: VS_CODE }, Base::Roaming, r"Code\User\keybindings.json", HoldsShortcuts),
    plain(AppSnippets { app: VS_CODE }, Base::Roaming, r"Code\User\snippets", HoldsSnippets),
    plain(AppSettings { app: CURSOR }, Base::Roaming, r"Cursor\User\settings.json", HoldsEditorSettings),
    plain(AppKeyBindings { app: CURSOR }, Base::Roaming, r"Cursor\User\keybindings.json", HoldsShortcuts),
    plain(AppSnippets { app: CURSOR }, Base::Roaming, r"Cursor\User\snippets", HoldsSnippets),
    plain(
        Plain { text: Text::Borrowed("Windows Terminal") },
        Base::Local,
        r"Packages\Microsoft.WindowsTerminal_8wekyb3d8bbwe\LocalState\settings.json",
        HoldsTerminalProfiles,
    ),
    plain(
        Plain { text: Text::Borrowed("Sticky Notes") },
        Base::Local,
        r"Packages\Microsoft.MicrosoftStickyNotes_8wekyb3d8bbwe\LocalState\plum.sqlite",
        HoldsDesktopNotes,
    ),
    private(ObsScenes, Base::Roaming, r"obs-studio\basic", HoldsScenes),
    plain(AnkiDecks, Base::Roaming, "Anki2", HoldsDecks),
    private(DatabaseConnections { app: Text::Borrowed("DBeaver") }, Base::Roaming, "DBeaverData", HoldsConnections),
    plain(AppSettings { app: Text::Borrowed("JetBrains") }, Base::Roaming, "JetBrains", HoldsIdeSettings),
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
    let finding = Finding::new(Category::Settings, setting.title.clone(), &target, Fate::Lost, setting.reason.clone())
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
