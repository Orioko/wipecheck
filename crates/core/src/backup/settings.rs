//! Settings that are in no file until the copy gets them.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::files::checked_copy::write_checked;
use crate::files::checksum::Checksum;
use crate::files::copy::CopyOutcome;
use crate::files::monitor::CopyMonitor;
use crate::message::Message;
use crate::model::FailedFile;
use crate::settings::{Document, Part, SettingsSource};
use crate::vault::{Key, seal_content, sealed_path};

/// With a key the content never gets to the drive as it is.
fn save_document(
    document: &Document,
    target: &Path,
    key: Option<&Key>,
    monitor: &CopyMonitor,
) -> io::Result<(PathBuf, Checksum)> {
    let file = target.join(&document.name);
    fs::create_dir_all(target)?;
    let (file, checksum) = match key {
        Some(key) => {
            let file = sealed_path(&file);
            let checksum = seal_content(&document.content, &file, key, monitor);
            (file, checksum)
        }
        None => {
            let checksum = write_checked(&document.content, &file, monitor);
            (file, checksum)
        }
    };
    checksum.map(|checksum| (file, checksum))
}

pub fn save_settings(
    source: &SettingsSource,
    part: Part,
    target: &Path,
    key: Option<&Key>,
    monitor: &CopyMonitor,
) -> CopyOutcome {
    let mut outcome = CopyOutcome::default();
    let fail = |error| FailedFile { path: part.id().to_owned(), error };
    let settings = match source.read(part) {
        Ok(settings) => settings,
        Err(error) => {
            outcome.failed.push(fail((&error).into()));
            return outcome;
        }
    };
    /* The scan has seen some, so an empty answer is no copy of them. */
    if settings.count() == 0 {
        outcome.failed.push(fail(if part == Part::Networks { Message::NoWifi } else { Message::NoLongerThere }));
    }
    outcome.failed.extend(settings.failed);
    for document in settings.documents {
        match save_document(&document, target, key, monitor) {
            Ok(saved) => outcome.checksums.push(saved),
            Err(error) => outcome.failed.push(FailedFile { path: document.name, error: (&error).into() }),
        }
    }
    outcome
}
