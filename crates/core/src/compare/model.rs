use serde::Serialize;

use crate::model::SkippedLink;

/// What the copies of this Windows have of the report.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Comparison {
    /// When the last copy was made. Local time without a zone.
    pub created_at: String,
    /// The folder around it.
    pub folder: String,
    /// The copies that hold the saved items.
    pub folders: Vec<ComparedFolder>,
    /// Items that are completely in a copy, and nothing in them has changed since.
    pub saved: Vec<String>,
    /// Links in the saved items that lead to folders outside of them. What is there is in no copy.
    pub links: Vec<SkippedLink>,
    /// Those of the saved items whose files in the copy were found damaged or gone.
    pub damaged: Vec<String>,
    /// Items that a copy has in another state.
    pub changed: Vec<ChangedItem>,
    /// Without its password an encrypted copy can only show names, sizes and times.
    pub is_locked: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparedFolder {
    pub path: String,
    pub destination: String,
    pub is_encrypted: bool,
    /// There is a page in it that says how to put the files back.
    pub has_guide: bool,
    /// The program itself lies next to it.
    pub has_program: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangedItem {
    pub id: String,
    /// The first of them.
    pub files: Vec<String>,
    /// Files that are new or not the same as in the copy.
    pub file_count: usize,
}

/// What came out of reading every file of the copies again.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyCheck {
    pub file_count: usize,
    /// The first files that are damaged or gone.
    pub bad_files: Vec<String>,
    pub bad_count: usize,
    /// Items of the report that no longer count as saved, also because of earlier checks.
    pub bad_items: Vec<String>,
    /// Copies of older versions, which cannot tell a damaged file from a good one.
    pub unknown_copies: usize,
    pub cancelled: bool,
}
