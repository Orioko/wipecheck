mod english;
mod windows_error;

use std::borrow::Cow;

use serde::{Deserialize, Serialize};
use strum::VariantNames;

pub type Text = Cow<'static, str>;

/// Everything that a person reads, without a language. The wording is in `locales`, under the same names.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, VariantNames)]
#[serde(tag = "key", content = "args", rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum Message {
    /// Names, paths and explanations from other programs, shown as they are.
    Plain {
        text: Text,
    },
    List {
        parts: Vec<Message>,
    },
    AndMore {
        names: String,
        count: u64,
    },
    InCloud {
        what: Box<Message>,
        cloud: String,
    },
    NotInCloud {
        what: Box<Message>,
    },
    SettingEntries {
        count: u64,
    },
    CloudFolder {
        cloud: String,
    },
    UploadsDone {
        cloud: String,
    },
    NotUploaded {
        cloud: String,
    },
    WaitingUploads {
        count: u64,
        cloud: String,
    },

    // What the scan is checking.
    CheckDrives,
    CheckFolders,
    CheckSshKeys,
    CheckGpgKeys,
    CheckEnvFiles,
    CheckKeyFiles,
    CheckEncryption,
    CheckRepos,
    CheckHomeRepo,
    CheckObsidian,
    CheckGameSaves,
    CheckUnitySaves,
    CheckSteam,
    CheckSavesInPrograms,
    CheckBrowsers,
    CheckMozilla,
    CheckAppSettings,
    CheckWindowsSettings,
    CheckVirtualDisks,
    CheckModels,
    CheckPrograms,
    CheckPersonalFolders,
    CheckClouds,
    CheckOtherFolders,
    CheckOtherAccounts,
    CheckEarlierCopies,
    CheckLooseFiles,
    CheckHiddenFolders,
    CheckUnknownApps,
    CheckLastCopy,

    // Secrets.
    SshKeys {
        count: u64,
    },
    SshKeysOpenServers,
    GpgKeys,
    GpgKeysSignAndDecrypt,
    EnvFiles {
        count: u64,
    },
    EnvFilesOutOfGit {
        count: u64,
    },
    KeepassDatabase,
    Certificate,
    RecoveryKey {
        drive: String,
    },
    RecoveryKeyNeeded,
    RecoveryKeyHint {
        name: String,
    },

    // Code.
    IgnoredFilesOf {
        name: String,
    },
    HistoryOf {
        path: String,
    },
    NothingCommitted,
    OnlyCopy,
    UnpushedCommits {
        count: u64,
    },
    OtherBranchCommits {
        count: u64,
    },
    TaggedCommits {
        count: u64,
    },
    UncommittedFiles {
        count: u64,
    },
    Stashes {
        count: u64,
    },
    LooksPushed,
    WorktreeState {
        state: Box<Message>,
    },
    RepoInCloud {
        cloud: String,
        state: Box<Message>,
    },
    SubmoduleAtRisk {
        name: String,
        state: Box<Message>,
    },
    SubmodulesAtRisk {
        first: Box<Message>,
        count: u64,
    },
    RepoAndSubmodules {
        state: Box<Message>,
        submodules: Box<Message>,
    },
    RepoNotChecked,
    RepoOfOtherAccount,
    IgnoredData {
        names: Box<Message>,
    },
    IgnoredBuilds {
        names: Box<Message>,
    },
    IgnoredNotOnline,
    OldBranchesHint,
    TrustRepoHint,
    GitMissing,
    GitSilent,
    RepoStartsPrograms,
    GitUnexpectedAnswer,

    // Files and notes.
    Desktop,
    Documents,
    Downloads,
    Pictures,
    Videos,
    Music,
    HomeFiles,
    DriveFiles {
        path: String,
    },
    Files {
        count: u64,
    },
    LooseFiles {
        count: u64,
    },
    ObsidianVault,
    ObsidianSyncHint,
    FolderDenied,
    DriveClosed,
    OtherAccount,
    EarlierCopy,
    MadeByWipecheck,
    UnreadableEntries {
        count: u64,
    },
    LinkedFolders {
        count: u64,
    },

    // Games.
    MinecraftWorlds,
    SteamGame {
        number: String,
    },
    SteamScreenshots,
    SteamRecordings,
    OnlyHereUnlessUploaded,
    GameSaves,
    CloudSavesHint,

    // Browsers and mail.
    BrowserSignedIn,
    BrowserWithoutAccount,
    BrowserPartlyInAccount,
    MozillaSignedIn,
    MozillaWithoutAccount,
    CheckSyncHint,
    ExportPasswordsHint,
    CloseAppHint {
        app: Text,
    },

    // App settings.
    AppConfig {
        app: Text,
    },
    AppCredentials {
        app: Text,
    },
    AppSettings {
        app: Text,
    },
    AppHistory {
        app: Text,
    },
    AppKeyBindings {
        app: Text,
    },
    AppSnippets {
        app: Text,
    },
    ObsScenes,
    AnkiDecks,
    DatabaseConnections {
        app: Text,
    },
    HiddenFolders,
    HoldsGitIdentity,
    MayHoldTokens,
    MayHoldPasswords,
    MayHoldLogins,
    HoldsAccessKeys,
    HoldsClusterAccess,
    HoldsRegistryTokens,
    HoldsChatsAndMemory,
    HoldsChats,
    HoldsEditorSettings,
    HoldsShortcuts,
    HoldsSnippets,
    HoldsTerminalProfiles,
    HoldsDesktopNotes,
    HoldsScenes,
    HoldsDecks,
    HoldsConnections,
    HoldsIdeSettings,
    HoldsToolSettings {
        count: u64,
    },
    UnknownAppData,

    // Settings of Windows.
    WifiNetworks {
        count: u64,
    },
    HoldsWifiPasswords,
    EnvironmentVariables,
    HoldsVariables,
    ScheduledTasks {
        count: u64,
    },
    HoldsTasks,
    HoldsAddresses {
        count: u64,
    },
    NetworkDrives,
    HoldsNetworkDrives,
    RemoteDesktop,
    HoldsRemotePcs,
    HoldsServers,
    KeptInRegistry,

    // Virtual disks, models and programs.
    WslDisk,
    WslExportHint {
        name: String,
    },
    DockerVolumes,
    DockerDisk,
    DockerExportHint,
    AppModels {
        app: Text,
    },
    PublicModels,
    InstalledPrograms {
        count: u64,
    },
    ReinstallPrograms,
    LicencesHint,

    // Copies.
    NotFullPath,
    InsideCopiedFolder {
        path: String,
    },
    DriveNotAvailable {
        path: String,
    },
    NotEnoughSpace,
    CannotWrite {
        path: String,
        error: Box<Message>,
    },
    FilesNotReturned {
        count: u64,
        error: Box<Message>,
    },
    FilesNotCopied {
        count: u64,
        error: Box<Message>,
    },
    NothingSelected,
    NoCopyYet,
    ProgramNotFound {
        app: Text,
    },
    AppStillOpen {
        app: Text,
    },
    WslExportFailed,
    OnWindowsDrive {
        drive: String,
    },
    LeadsToThisPc,

    // Putting a copy back.
    NoCopyHere,
    DriveNotOpen,
    ProfileMissing {
        app: Text,
    },
    SteamMissing,
    WingetMissing,
    WingetTooOld,
    InstallOffline,
    InstallNotInCatalogue,
    InstallInUse,
    InstallAfterRestart,
    InstallDeclined,
    /// The number helps to find the reason on the internet.
    InstallFailed {
        code: String,
    },
    PlaceUnknown,
    TasksByHand,
    HostsByHand,
    NoWifi,
    SettingsNotReturned {
        count: u64,
        error: Box<Message>,
    },
    /// The folder that was chosen for the files is a part of the copy.
    InsideCopy,
    OnCopyDrive {
        drive: String,
    },

    // Why Windows refused.
    UsedByAnotherProgram,
    AccessDenied,
    NoLongerThere,
    DriveFull,
    FileTooLargeForDrive,
    NameTooLong,
    DriveReadOnly,
    DriveDisconnected,
    CopyNotConnected,
    DriveDamaged,
    CopyDiffers,
    DamagedInCopy,
    MissingInCopy,
    WrongPassword,
    KeyDamaged,
    PasswordTooShort {
        count: u64,
    },
    BlockedByAntivirus,
    CloudFileNotDownloaded,

    // The app itself.
    StillRunning,
    HomeUnknown,
}

impl Message {
    pub fn in_cloud(self, cloud: &str) -> Self {
        Self::InCloud { what: Box::new(self), cloud: cloud.to_owned() }
    }

    pub fn not_in_cloud(self) -> Self {
        Self::NotInCloud { what: Box::new(self) }
    }

    /// Shows the first names and counts the rest.
    pub fn names(names: &[String], shown: usize) -> Self {
        let listed = names.iter().take(shown).map(String::as_str).collect::<Vec<_>>().join(", ");
        match names.len().saturating_sub(shown) as u64 {
            0 => listed.into(),
            count => Self::AndMore { names: listed, count },
        }
    }
}

impl From<String> for Message {
    fn from(text: String) -> Self {
        Self::Plain { text: text.into() }
    }
}
