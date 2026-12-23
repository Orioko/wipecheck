use crate::message::{Message, Text};

/// Keys of the registry that belong together. All of them are under `HKEY_CURRENT_USER`.
#[derive(Debug)]
pub struct KnownKeys {
    /// Stands in copies, so it never changes.
    pub id: &'static str,
    pub title: Message,
    pub reason: Message,
    pub sensitive: bool,
    pub keys: &'static [&'static str],
    /// What changes with every use or belongs only to this Windows.
    pub without: &'static [&'static str],
}

pub const VARIABLES: &str = "variables";

/// Windows sets some of these again. The others start a program at every sign-in or in every program for .NET, and
/// that is also how malware stays on a PC.
const VARIABLES_LEFT_OUT: &[&str] = &[
    "TEMP",
    "TMP",
    "OneDrive",
    "OneDriveConsumer",
    "OneDriveCommercial",
    "UserInitMprLogonScript",
    "COR_ENABLE_PROFILING",
    "COR_PROFILER",
    "COR_PROFILER_PATH",
    "COR_PROFILER_PATH_32",
    "COR_PROFILER_PATH_64",
    "CORECLR_ENABLE_PROFILING",
    "CORECLR_PROFILER",
    "CORECLR_PROFILER_PATH",
    "CORECLR_PROFILER_PATH_32",
    "CORECLR_PROFILER_PATH_64",
];

const fn program(
    id: &'static str,
    app: &'static str,
    keys: &'static [&'static str],
    without: &'static [&'static str],
) -> KnownKeys {
    KnownKeys {
        id,
        title: Message::AppSettings { app: Text::Borrowed(app) },
        reason: Message::KeptInRegistry,
        sensitive: false,
        keys,
        without,
    }
}

/// Programs that keep addresses of servers, and often passwords.
const fn connections(
    id: &'static str,
    app: &'static str,
    keys: &'static [&'static str],
    without: &'static [&'static str],
) -> KnownKeys {
    KnownKeys {
        id,
        title: Message::DatabaseConnections { app: Text::Borrowed(app) },
        reason: Message::HoldsServers,
        sensitive: true,
        keys,
        without,
    }
}

pub static KNOWN_KEYS: [KnownKeys; 16] = [
    KnownKeys {
        id: VARIABLES,
        title: Message::EnvironmentVariables,
        reason: Message::HoldsVariables,
        sensitive: true,
        keys: &["Environment"],
        without: VARIABLES_LEFT_OUT,
    },
    KnownKeys {
        id: "networkDrives",
        title: Message::NetworkDrives,
        reason: Message::HoldsNetworkDrives,
        sensitive: false,
        keys: &["Network"],
        without: &[],
    },
    KnownKeys {
        id: "remoteDesktop",
        title: Message::RemoteDesktop,
        reason: Message::HoldsRemotePcs,
        sensitive: false,
        keys: &[
            r"Software\Microsoft\Terminal Server Client\Servers",
            r"Software\Microsoft\Terminal Server Client\Default",
        ],
        without: &[],
    },
    connections("putty", "PuTTY", &[r"Software\SimonTatham\PuTTY"], &["Jumplist"]),
    connections("kitty", "KiTTY", &[r"Software\9bis.com\KiTTY"], &["Jumplist"]),
    connections(
        "winscp",
        "WinSCP",
        &[r"Software\Martin Prikryl\WinSCP 2"],
        &[r"Configuration\History", r"Configuration\Usage"],
    ),
    connections("heidisql", "HeidiSQL", &[r"Software\HeidiSQL"], &[]),
    connections("navicat", "Navicat", &[r"Software\PremiumSoft"], &[]),
    connections("realvnc", "RealVNC", &[r"Software\RealVNC"], &[]),
    connections("tightvnc", "TightVNC", &[r"Software\TightVNC"], &[]),
    program(
        "winrar",
        "WinRAR",
        &[r"Software\WinRAR"],
        &["ArcHistory", "DialogEditHistory", r"General\LastFolder", r"Interface\MainWin"],
    ),
    program(
        "7zip",
        "7-Zip",
        &[r"Software\7-Zip"],
        &[
            r"Compression\ArcHistory",
            r"Extraction\PathHistory",
            r"FM\CopyHistory",
            r"FM\FolderHistory",
            r"FM\PanelPath0",
            r"FM\PanelPath1",
            r"FM\Position",
        ],
    ),
    program("tortoisegit", "TortoiseGit", &[r"Software\TortoiseGit"], &["History"]),
    program("tortoisesvn", "TortoiseSVN", &[r"Software\TortoiseSVN"], &["History"]),
    program("paintnet", "Paint.NET", &[r"Software\paint.net"], &[]),
    program("winmerge", "WinMerge", &[r"Software\Thingamahoochie\WinMerge"], &["Files"]),
];

/// What follows `start` in a path of the registry, where upper and lower case are the same.
pub fn strip_path<'a>(path: &'a str, start: &str) -> Option<&'a str> {
    let (head, rest) = path.split_at_checked(start.len())?;
    if !head.eq_ignore_ascii_case(start) {
        return None;
    }
    if rest.is_empty() { Some(rest) } else { rest.strip_prefix('\\') }
}

impl KnownKeys {
    pub fn is_variables(&self) -> bool {
        self.id == VARIABLES
    }

    /// The path inside the known key. Nothing for keys of others.
    pub fn inside<'a>(&self, path: &'a str) -> Option<&'a str> {
        self.keys.iter().find_map(|key| strip_path(path, key))
    }

    /// Whether a key or a value is worth keeping. `path` starts with one of the known keys.
    pub fn has(&self, path: &str) -> bool {
        let is_kept = |inside: &str| !self.without.iter().any(|left_out| strip_path(inside, left_out).is_some());
        self.inside(path).is_some_and(is_kept)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_id_is_there_once() {
        let ids: BTreeSet<_> = KNOWN_KEYS.iter().map(|known| known.id).collect();
        assert_eq!(ids.len(), KNOWN_KEYS.len());
    }

    #[test]
    fn keys_of_others_and_histories_are_left_out() {
        let winrar = KNOWN_KEYS.iter().find(|known| known.id == "winrar").unwrap();
        assert!(winrar.has(r"software\winrar\General\Toolbar") && winrar.has(r"Software\WinRAR"));
        assert!(!winrar.has(r"Software\WinRAR\archistory\0") && !winrar.has(r"Software\WinRAR\General\LastFolder"));
        assert!(!winrar.has(r"Software\WinRARus\General") && !winrar.has(r"Software\Microsoft\Windows"));
        let variables = KNOWN_KEYS.iter().find(|known| known.is_variables()).unwrap();
        assert!(variables.has(r"Environment\EDITOR") && !variables.has(r"Environment\userinitmprlogonscript"));
        assert_eq!(strip_path("Сеть", "Se"), None);
    }
}
