use std::path::{Component, Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::file_name::to_file_name;
use crate::finding::{CopyPlan, Finding};
use crate::message::Message;
use crate::model::{Category, SkippedLink};

const ID_LENGTH: usize = 6;
/// Windows allows 255 characters in the name of a folder.
const TITLE_LENGTH: usize = 80;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NotCopied {
    pub path: String,
    pub error: String,
}

/// One item of a copy. Copies stay for years, so whatever older versions did not write has to be optional.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// In English, for people who read the file.
    pub title: String,
    pub original_path: String,
    pub saved_in: PathBuf,
    #[serde(default)]
    pub complete: bool,
    #[serde(default)]
    pub not_copied: Vec<NotCopied>,
    #[serde(default)]
    pub links_not_followed: Vec<SkippedLink>,
    #[serde(default, deserialize_with = "if_known")]
    pub title_message: Option<Message>,
    #[serde(default = "yes")]
    pub title_is_private: bool,
    #[serde(default)]
    pub sensitive: bool,
    #[serde(default)]
    pub size_bytes: Option<u64>,
    /// The folder that the saved files belong to. A list that was written for the copy has none.
    #[serde(default)]
    pub root: Option<String>,
    /// How many files have a line in the list of checksums. A shorter list has lost something.
    #[serde(default)]
    pub checked_files: Option<usize>,
    /// The part of the settings of Windows that the files hold.
    #[serde(default)]
    pub setting: Option<String>,
    /// The files open only with the password of the copy.
    #[serde(default)]
    pub is_encrypted: bool,
}

fn yes() -> bool {
    true
}

/// A newer version may have written something that this one has never heard of.
fn if_known<'de, D: Deserializer<'de>, T: DeserializeOwned>(deserializer: D) -> Result<Option<T>, D::Error> {
    Value::deserialize(deserializer).map(|value| serde_json::from_value(value).ok())
}

impl Entry {
    /// `has_password` says whether the copy has one.
    pub fn of(finding: &Finding, has_password: bool) -> Self {
        let item = &finding.item;
        let title: String = to_file_name(&item.title.to_string()).chars().take(TITLE_LENGTH).collect();
        let folder = format!("{} ({})", title.trim_end(), &item.id[..ID_LENGTH]);
        let root = match &finding.copy {
            Some(CopyPlan::Paths { root, .. }) => Some(root.to_string_lossy().into_owned()),
            _ => None,
        };
        let setting = match &finding.copy {
            Some(CopyPlan::Settings { part, .. }) => Some(part.id().to_owned()),
            _ => None,
        };
        Self {
            title: item.title.to_string(),
            original_path: item.path.clone(),
            saved_in: Path::new(item.category.name()).join(folder),
            complete: false,
            not_copied: Vec::new(),
            links_not_followed: Vec::new(),
            title_message: Some(item.title.clone()),
            title_is_private: item.title_is_private,
            sensitive: item.sensitive,
            size_bytes: None,
            is_encrypted: has_password && (root.is_some() || setting.is_some()),
            root,
            setting,
            checked_files: None,
        }
    }

    /// One damaged item must not hide the others, so it stays in the list as an item without files.
    pub fn read(value: Value) -> Self {
        let name = ["title", "savedIn"].iter().find_map(|key| value[key].as_str()).unwrap_or("?").to_owned();
        serde_json::from_value(value).unwrap_or(Self { title: name, title_is_private: true, ..Self::default() })
    }

    pub fn category(&self) -> Category {
        let folder = self.saved_in.iter().next().map(|name| Value::from(name.to_string_lossy()));
        folder.and_then(|name| serde_json::from_value(name).ok()).unwrap_or(Category::Files)
    }

    /// The copy was stopped before it finished with this item.
    pub fn is_cut_short(&self) -> bool {
        !self.complete && self.not_copied.is_empty()
    }

    /// Anyone can edit the file, and nothing outside of the copy may be read because of it.
    pub fn stays_inside(&self) -> bool {
        let mut parts = self.saved_in.components().peekable();
        parts.peek().is_some() && parts.all(|part| matches!(part, Component::Normal(_)))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn read(extra: Value) -> Entry {
        let mut entry =
            json!({ "title": "Desktop", "originalPath": r"C:\Users\sam\Desktop", "savedIn": r"files\Desktop" });
        entry.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        serde_json::from_value(entry).unwrap()
    }

    #[test]
    fn copies_of_older_and_newer_versions_can_be_read() {
        let old = read(json!({ "complete": true, "notCopied": [], "linksNotFollowed": [] }));
        assert_eq!((old.category(), old.title_message, old.root), (Category::Files, None, None));
        assert!(old.complete && old.title_is_private);
        let newer = read(json!({ "titleMessage": { "key": "holograms" }, "moods": [1] }));
        assert_eq!(newer.title_message, None);
        let current = read(json!({ "titleMessage": { "key": "sshKeys", "args": { "count": 2 } } }));
        assert_eq!(current.title_message, Some(Message::SshKeys { count: 2 }));
    }

    #[test]
    fn a_changed_file_cannot_lead_out_of_the_copy() {
        for place in [r"..\..\secrets", r"C:\Windows", r"\\nas\share", r"\Windows", "C:files", ""] {
            assert!(!read(json!({ "savedIn": place })).stays_inside(), "{place}");
        }
        assert!(read(json!({})).stays_inside());
    }
}
