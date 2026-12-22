use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Fate {
    Lost,
    Redownload,
    Cloud,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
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
    pub title: String,
    pub title_is_private: bool,
    pub path: String,
    pub fate: Fate,
    pub reason: String,
    pub detail: Option<String>,
    pub manual_step: Option<String>,
    pub size_bytes: Option<u64>,
    pub sensitive: bool,
    pub can_copy: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Problem {
    pub path: String,
    pub message: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub created_at: String,
    pub duration_ms: u64,
    pub system_drive: String,
    pub suggested_destination: String,
    pub items: Vec<ReportItem>,
    pub problems: Vec<Problem>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Progress {
    pub label: String,
    pub done: usize,
    pub total: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupProgress {
    pub label: String,
    pub done: usize,
    pub total: usize,
    pub copied_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct FailedFile {
    pub path: String,
    pub error: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedCopy {
    pub title: String,
    pub message: String,
    pub files: Vec<String>,
    pub file_count: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct BackupSummary {
    pub folder: String,
    pub copied: usize,
    pub failed: Vec<FailedCopy>,
    pub cancelled: bool,
}
