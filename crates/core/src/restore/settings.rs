//! Settings go back to Windows itself and not to a folder.

use std::fs;
use std::io::{self, Read};
use std::path::Path;

use super::aside::Aside;
use super::bring::Bringing;
use super::listing::{Saved, list_saved};
use super::put::{PutOutcome, find_missing};
use crate::files::checksum::checksum_of;
use crate::message::Message;
use crate::model::FailedFile;
use crate::settings::{Document, Homes, Part, SettingsSource};
use crate::wide::to_verbatim;

/// Where the settings of this PC are and what has another name here.
pub struct SettingsPlace {
    pub source: SettingsSource,
    pub homes: Homes,
}

/// The content stays in memory, because it can hold passwords. Every copy with settings has a list of checksums, so a
/// file that is not in it is not what was saved.
fn read_document(saved: &Saved, bringing: &Bringing) -> io::Result<Document> {
    let mut content = fs::read(&saved.path)?;
    let size = content.len() as u64;
    if bringing.checksums.of(&saved.path) != Some(checksum_of(&content)) {
        return Err(io::Error::other(Message::DamagedInCopy));
    }
    if let Some(key) = bringing.keys.of(&saved.path) {
        let mut plain = Vec::new();
        key.open(content.as_slice())?.read_to_end(&mut plain)?;
        content = plain;
    }
    bringing.monitor.add(size);
    bringing.monitor.add_checked(size);
    Ok(Document { name: saved.name.to_string_lossy().into_owned(), content })
}

/// Adds the settings that this PC lacks. Those that differ stay, or their old state goes to a file in `aside`.
pub fn put_settings(
    part: Part,
    files: &Path,
    place: &SettingsPlace,
    aside: Option<&Aside>,
    bringing: &Bringing,
) -> PutOutcome {
    let mut outcome = find_missing(files, Path::new(""), bringing.checksums, bringing.keys);
    let mut documents = Vec::new();
    match list_saved(&to_verbatim(files), bringing.keys) {
        Ok(saved) => {
            for file in saved.iter().filter(|saved| saved.kind.is_file()) {
                match read_document(file, bringing) {
                    Ok(document) => documents.push(document),
                    Err(error) => {
                        let path = file.name.to_string_lossy().into_owned();
                        outcome.failed.push(FailedFile { path, error: (&error).into() });
                    }
                }
            }
        }
        Err(error) => outcome.failed.push(FailedFile { path: part.id().to_owned(), error: (&error).into() }),
    }
    if bringing.monitor.is_cancelled() {
        return outcome;
    }
    let keep = |document: &Document| aside.map_or(Ok(()), |aside| aside.keep(&document.name, &document.content));
    let put = place.source.put(part, &documents, &place.homes, aside.is_some().then_some(&keep));
    outcome.failed.extend(put.failed);
    outcome.different.extend(put.different);
    outcome
}
