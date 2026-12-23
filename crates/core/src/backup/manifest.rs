use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::checksums::add_checksums;
use super::entry::{Entry, NotCopied};
use crate::files::copy::CopyOutcome;
use crate::files::monitor::CopyMonitor;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::FailedFile;
use crate::system::Pc;
use crate::vault::LockedKey;

const MANIFEST: &str = "manifest.json";
/// Version 0.4 would put encrypted files back as they are and call them returned, so it must not find their list.
const MANIFEST_OF_ENCRYPTED: &str = "manifest-encrypted.json";
/// Written before the first file of the user.
pub const PC: &str = "pc.json";
/// Some editors put it before the text.
const BYTE_ORDER_MARK: &[u8] = b"\xef\xbb\xbf";

fn read_json<T: DeserializeOwned>(file: &Path) -> Option<T> {
    let content = fs::read(file).ok()?;
    serde_json::from_slice(content.strip_prefix(BYTE_ORDER_MARK).unwrap_or(&content)).ok()
}

pub fn find_manifest(folder: &Path) -> Option<PathBuf> {
    [MANIFEST, MANIFEST_OF_ENCRYPTED].iter().map(|name| folder.join(name)).find(|file| file.is_file())
}

/// Nothing if there is no list of files in the folder. Browser extensions and web pages have a file with the same name.
pub fn read_manifest(folder: &Path) -> Option<Vec<Entry>> {
    let list: Vec<Value> = read_json(&find_manifest(folder)?)?;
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
    /// The key gets into the copy before the first file that needs it. A list of programs alone needs none.
    pub fn start<'a>(
        folder: &Path,
        pc: &Pc,
        lock: Option<&LockedKey>,
        findings: impl Iterator<Item = &'a Finding>,
    ) -> Result<Self, Message> {
        let entries = findings.map(|finding| Entry::of(finding, lock.is_some())).collect();
        let manifest = Self { folder: folder.to_owned(), entries };
        if let Some(lock) = lock.filter(|_| manifest.is_encrypted()) {
            let is_cancelled = AtomicBool::new(false);
            let monitor = CopyMonitor::new(0, &is_cancelled, &|_| {});
            let files = lock.save(folder, &monitor)?;
            add_checksums(folder, &files).map_err(|error| cannot_write(folder, error))?;
        }
        save_json(folder, PC, pc)?;
        manifest.save()?;
        Ok(manifest)
    }

    pub fn is_encrypted(&self) -> bool {
        self.entries.iter().any(|entry| entry.is_encrypted)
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
        let name = if self.is_encrypted() { MANIFEST_OF_ENCRYPTED } else { MANIFEST };
        save_json(&self.folder, name, &self.entries)
    }
}
