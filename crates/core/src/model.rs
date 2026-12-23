use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::compare::Comparison;
use crate::message::Message;
use crate::system::Neighbour;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Fate {
    Lost,
    Redownload,
    Cloud,
    /// Wipecheck does not know what it is, so the user has to look.
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Secrets,
    Code,
    Notes,
    Files,
    Games,
    Browsers,
    Settings,
    Virtual,
    Models,
    Apps,
}

impl Category {
    pub fn name(self) -> &'static str {
        match self {
            Self::Secrets => "secrets",
            Self::Code => "code",
            Self::Notes => "notes",
            Self::Files => "files",
            Self::Games => "games",
            Self::Browsers => "browsers",
            Self::Settings => "settings",
            Self::Virtual => "virtual",
            Self::Models => "models",
            Self::Apps => "apps",
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportItem {
    pub id: String,
    pub category: Category,
    pub title: Message,
    pub title_is_private: bool,
    pub path: String,
    pub fate: Fate,
    pub reason: Message,
    pub detail: Option<Message>,
    pub manual_step: Option<Message>,
    pub size_bytes: Option<u64>,
    /// Local time without a zone, if it helps to decide.
    pub changed_at: Option<String>,
    pub sensitive: bool,
    pub can_copy: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Problem {
    pub path: String,
    pub message: Message,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub created_at: String,
    pub duration_ms: u64,
    pub system_drive: String,
    pub beside_windows: Vec<Neighbour>,
    /// Drives that may be on the same disk as Windows. Their letters.
    pub unknown_disks: Vec<String>,
    /// The size of the drive with Windows, if it is known.
    pub windows_bytes: Option<u64>,
    pub items: Vec<ReportItem>,
    pub problems: Vec<Problem>,
    pub skipped: Vec<String>,
    /// Nothing without an earlier copy of this Windows.
    pub comparison: Option<Comparison>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Progress {
    pub label: Message,
    pub done: usize,
    pub total: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupProgress {
    pub label: Message,
    pub done: usize,
    pub total: usize,
    pub copied_bytes: u64,
    /// The part of `copied_bytes` that was in place already, so it says nothing about the speed.
    pub kept_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct FailedFile {
    pub path: String,
    pub error: Message,
}

/// A link to a folder that the copy does not contain.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SkippedLink {
    pub path: String,
    pub target: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedCopy {
    pub title: Message,
    pub message: Message,
    pub files: Vec<String>,
    pub file_count: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupSummary {
    pub folder: String,
    /// Items that were copied completely.
    pub saved: Vec<String>,
    pub failed: Vec<FailedCopy>,
    /// Where the files of every item are inside the folder, also if some of them are missing.
    pub places: BTreeMap<String, PathBuf>,
    pub links: Vec<SkippedLink>,
    /// The files open only with a password.
    pub is_encrypted: bool,
    /// The program itself lies next to the copy.
    pub has_program: bool,
    pub cancelled: bool,
}
