use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::checksums::add_checksums;
use super::entry::{Entry, NotCopied};
use crate::files::copy::CopyOutcome;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::FailedFile;
use crate::system::Pc;

pub const MANIFEST: &str = "manifest.json";
const PC: &str = "pc.json";
/// Some editors put it before the text.
const BYTE_ORDER_MARK: &[u8] = b"\xef\xbb\xbf";

fn read_json<T: DeserializeOwned>(file: &Path) -> Option<T> {
    let content = fs::read(file).ok()?;
    serde_json::from_slice(content.strip_prefix(BYTE_ORDER_MARK).unwrap_or(&content)).ok()
}

/// Nothing if there is no list of files in the folder. Browser extensions and web pages have a file with the same name.
pub fn read_manifest(folder: &Path) -> Option<Vec<Entry>> {
    let list: Vec<Value> = read_json(&folder.join(MANIFEST))?;
    let entries: Vec<_> = list.into_iter().map(Entry::read).collect();
    entries.iter().any(Entry::stays_inside).then_some(entries)
}

/// Copies made before version 0.3 do not have it.
pub fn read_pc(folder: &Path) -> Option<Pc> {
    read_json(&folder.join(PC))
}

fn cannot_write(folder: &Path, error: io::Error) -> Message {
    Message::CannotWrite { path: folder.to_string_lossy().into_owned(), error: Box::new(error.into()) }
}

fn save_json(folder: &Path, name: &str, content: &impl Serialize) -> Result<(), Message> {
    let draft = folder.join("manifest.tmp");
    serde_json::to_vec_pretty(content)
        .map_err(Into::into)
        .and_then(|json| {
            let mut file = File::create(&draft)?;
            file.write_all(&json)?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(&draft, folder.join(name)))
        .map_err(|error| cannot_write(folder, error))
}

/// Lists every item from the start, so an interrupted copy still shows what is complete.
pub struct Manifest {
    folder: PathBuf,
    entries: Vec<Entry>,
}

impl Manifest {
    pub fn start<'a>(folder: &Path, pc: &Pc, findings: impl Iterator<Item = &'a Finding>) -> Result<Self, Message> {
        let manifest = Self { folder: folder.to_owned(), entries: findings.map(Entry::of).collect() };
        save_json(folder, PC, pc)?;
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

    pub fn finish(&mut self, index: usize, outcome: CopyOutcome, bytes: u64) -> Result<(), Message> {
        add_checksums(&self.folder, &outcome.checksums).map_err(|error| cannot_write(&self.folder, error))?;
        let entry = &mut self.entries[index];
        entry.complete = outcome.failed.is_empty();
        let to_text = |file: FailedFile| NotCopied { path: file.path, error: file.error.to_string() };
        entry.not_copied = outcome.failed.into_iter().map(to_text).collect();
        entry.links_not_followed = outcome.links;
        entry.size_bytes = Some(bytes);
        entry.checked_files = Some(outcome.checksums.len());
        self.save()
    }

    fn save(&self) -> Result<(), Message> {
        save_json(&self.folder, MANIFEST, &self.entries)
    }
}
