use std::fs;
use std::path::PathBuf;

use rayon::prelude::*;

use crate::context::ScanContext;
use crate::files::probe::total_size;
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

static SETTINGS: [KnownSetting; 25] = [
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
    private(
        AppCredentials { app: Text::Borrowed("Maven") },
        Base::Home,
        r".m2\settings-security.xml",
        MayHoldPasswords,
    ),
    private(AppSettings { app: Text::Borrowed("Gradle") }, Base::Home, r".gradle\gradle.properties", MayHoldPasswords),
    private(AppConfig { app: Text::Borrowed("Cargo") }, Base::Home, r".cargo\config.toml", MayHoldTokens),
    private(AppConfig { app: Text::Borrowed("NuGet") }, Base::Roaming, r"NuGet\NuGet.Config", MayHoldTokens),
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

/// SQLite keeps the newest changes in files next to the database.
fn with_companions(file: PathBuf) -> Vec<PathBuf> {
    let companions = ["-wal", "-shm"].map(|ending| PathBuf::from(format!("{}{ending}", file.display())));
    [file].into_iter().chain(companions.into_iter().filter(|companion| companion.is_file())).collect()
}

fn to_finding(setting: &KnownSetting, context: &ScanContext) -> Option<Finding> {
    let target = locate(setting, context.system);
    let info = fs::metadata(&target).ok()?;
    let finding = Finding::new(Category::Settings, setting.title.clone(), &target, Fate::Lost, setting.reason.clone())
        .sensitive(setting.sensitive);
    if info.is_file() {
        let folder = target.parent()?.to_owned();
        let files = with_companions(target);
        return Some(finding.size(Some(total_size(&files))).copy_files(&folder, files));
    }
    let size = context.measure_folder(&target, &[]).ok().filter(|size| size.files > 0)?;
    Some(finding.size(Some(size.bytes)).copy_folder(&target, Vec::new()))
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    SETTINGS.par_iter().filter_map(|setting| to_finding(setting, context)).collect()
}
