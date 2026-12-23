use serde::Serialize;

use crate::message::Message;
use crate::model::{Category, FailedCopy};
use crate::winget::ProgramsReport;

/// A copy to choose from.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundCopy {
    pub id: String,
    pub folder: String,
    /// Empty in copies made before version 0.3.
    pub pc_name: String,
    /// Local time without a zone, as in all other fields with a time here.
    pub created_at: String,
    pub item_count: usize,
    /// Windows was installed again after this copy, or it is a copy of another PC.
    pub is_from_other_windows: bool,
    pub password: PasswordNeed,
}

/// What of a copy cannot be read without a password.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PasswordNeed {
    Nothing,
    Some,
    All,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreItem {
    pub id: String,
    pub category: Category,
    pub title: Message,
    pub title_is_private: bool,
    pub sensitive: bool,
    pub size_bytes: u64,
    /// Where it was.
    pub old_path: String,
    /// Where it goes on this PC.
    pub path: String,
    pub copied_at: String,
    /// What has to be done before it can be put back.
    pub obstacle: Option<Message>,
    /// The program that has to be closed first, because it would write over the files.
    pub open_app: Option<String>,
    /// Everything of it is in the copies.
    pub is_complete: bool,
    /// Without this program nobody can open the files in the copy.
    pub is_encrypted: bool,
    /// How many files come from an earlier copy, because the last one lacks them.
    pub older_files: usize,
    /// It goes to Windows itself and not to a folder.
    pub is_setting: bool,
}

/// A drive that this PC does not have, and the folder that takes its files.
#[derive(Clone, Debug, Serialize)]
pub struct MovedDrive {
    pub drive: String,
    pub folder: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreReport {
    pub copy: FoundCopy,
    pub items: Vec<RestoreItem>,
    pub drives: Vec<MovedDrive>,
    /// Named in the copy, but their files are not there.
    pub absent: Vec<Message>,
    /// Folders with files that were replaced before the copy was opened again.
    pub replaced: Vec<String>,
    pub has_program_list: bool,
    /// Nothing if the copy has only the names of the programs.
    pub programs: Option<ProgramsReport>,
    /// The copy can tell of every file whether it is still intact.
    pub has_checksums: bool,
    /// How many of the copies need another password. What is in them is not in this report.
    pub locked_copies: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DifferentFiles {
    pub id: String,
    pub files: Vec<String>,
    pub file_count: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedItem {
    pub id: String,
    /// The copy itself has lost these files, so another attempt cannot help.
    pub is_final: bool,
    #[serde(flatten)]
    pub failure: FailedCopy,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct RestoreSummary {
    /// Every file of these items is in its place now and is the same as in the copy.
    pub returned: Vec<String>,
    /// The PC had other files with the same names, and they are still there.
    pub different: Vec<DifferentFiles>,
    pub failed: Vec<FailedItem>,
    /// Folders with the files that were replaced.
    pub replaced: Vec<String>,
    pub cancelled: bool,
}
