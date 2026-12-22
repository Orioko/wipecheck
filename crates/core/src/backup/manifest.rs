use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::model::{FailedFile, ReportItem};

const FILE_NAME: &str = "manifest.json";
const FORBIDDEN_CHARACTERS: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
const ID_LENGTH: usize = 6;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    title: String,
    original_path: String,
    saved_in: PathBuf,
    complete: bool,
    not_copied: Vec<FailedFile>,
}

/// Lists every item from the start, so an interrupted copy still shows what is complete.
pub struct Manifest {
    folder: PathBuf,
    entries: Vec<Entry>,
}

fn folder_for(item: &ReportItem) -> PathBuf {
    let title = item.title.replace(FORBIDDEN_CHARACTERS, "");
    Path::new(item.category.name()).join(format!("{} ({})", title.trim(), &item.id[..ID_LENGTH]))
}

impl Manifest {
    pub fn start<'a>(folder: &Path, items: impl Iterator<Item = &'a ReportItem>) -> Result<Self, String> {
        let to_entry = |item: &ReportItem| Entry {
            title: item.title.clone(),
            original_path: item.path.clone(),
            saved_in: folder_for(item),
            complete: false,
            not_copied: Vec::new(),
        };
        let manifest = Self { folder: folder.to_owned(), entries: items.map(to_entry).collect() };
        manifest.save()?;
        Ok(manifest)
    }

    pub fn target(&self, index: usize) -> PathBuf {
        self.folder.join(&self.entries[index].saved_in)
    }

    pub fn finish(&mut self, index: usize, not_copied: Vec<FailedFile>) -> Result<(), String> {
        let entry = &mut self.entries[index];
        entry.complete = not_copied.is_empty();
        entry.not_copied = not_copied;
        self.save()
    }

    pub fn complete_count(&self) -> usize {
        self.entries.iter().filter(|entry| entry.complete).count()
    }

    fn save(&self) -> Result<(), String> {
        let draft = self.folder.join("manifest.tmp");
        serde_json::to_vec_pretty(&self.entries)
            .map_err(Into::into)
            .and_then(|json| fs::write(&draft, json))
            .and_then(|()| fs::rename(&draft, self.folder.join(FILE_NAME)))
            .map_err(|error| format!("Could not write to {}: {error}", self.folder.display()))
    }
}
