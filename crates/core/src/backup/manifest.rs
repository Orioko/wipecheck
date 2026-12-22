use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::file_name::to_file_name;
use crate::files::copy::CopyOutcome;
use crate::message::Message;
use crate::model::{FailedFile, ReportItem, SkippedLink};

const MANIFEST: &str = "manifest.json";
const ID_LENGTH: usize = 6;
/// Windows allows 255 characters in the name of a folder.
const TITLE_LENGTH: usize = 80;

#[derive(Serialize)]
struct NotCopied {
    path: String,
    error: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    title: String,
    original_path: String,
    saved_in: PathBuf,
    complete: bool,
    not_copied: Vec<NotCopied>,
    links_not_followed: Vec<SkippedLink>,
}

/// What every version of the program has written about an item.
#[derive(Deserialize)]
struct KnownEntry {
    #[serde(rename = "originalPath")]
    _original_path: String,
    #[serde(rename = "savedIn")]
    _saved_in: PathBuf,
}

/// Browser extensions and web pages have a file with the same name.
pub fn is_manifest_in(folder: &Path) -> bool {
    let entries = fs::read(folder.join(MANIFEST)).ok().and_then(|json| serde_json::from_slice(&json).ok());
    entries.is_some_and(|entries: Vec<KnownEntry>| !entries.is_empty())
}

/// Lists every item from the start, so an interrupted copy still shows what is complete.
pub struct Manifest {
    folder: PathBuf,
    entries: Vec<Entry>,
}

fn folder_for(item: &ReportItem) -> PathBuf {
    let title: String = to_file_name(&item.title.to_string()).chars().take(TITLE_LENGTH).collect();
    Path::new(item.category.name()).join(format!("{} ({})", title.trim_end(), &item.id[..ID_LENGTH]))
}

impl Manifest {
    pub fn start<'a>(folder: &Path, items: impl Iterator<Item = &'a ReportItem>) -> Result<Self, Message> {
        let to_entry = |item: &ReportItem| Entry {
            title: item.title.to_string(),
            original_path: item.path.clone(),
            saved_in: folder_for(item),
            complete: false,
            not_copied: Vec::new(),
            links_not_followed: Vec::new(),
        };
        let manifest = Self { folder: folder.to_owned(), entries: items.map(to_entry).collect() };
        manifest.save()?;
        Ok(manifest)
    }

    /// The folder of an item inside the copy.
    pub fn place(&self, index: usize) -> &Path {
        &self.entries[index].saved_in
    }

    pub fn target(&self, index: usize) -> PathBuf {
        self.folder.join(&self.entries[index].saved_in)
    }

    pub fn finish(&mut self, index: usize, outcome: CopyOutcome) -> Result<(), Message> {
        let entry = &mut self.entries[index];
        entry.complete = outcome.failed.is_empty();
        let to_text = |file: FailedFile| NotCopied { path: file.path, error: file.error.to_string() };
        entry.not_copied = outcome.failed.into_iter().map(to_text).collect();
        entry.links_not_followed = outcome.links;
        self.save()
    }

    fn save(&self) -> Result<(), Message> {
        let draft = self.folder.join("manifest.tmp");
        serde_json::to_vec_pretty(&self.entries)
            .map_err(Into::into)
            .and_then(|json| fs::write(&draft, json))
            .and_then(|()| fs::rename(&draft, self.folder.join(MANIFEST)))
            .map_err(|error: io::Error| Message::CannotWrite {
                path: self.folder.to_string_lossy().into_owned(),
                error: Box::new(error.into()),
            })
    }
}
