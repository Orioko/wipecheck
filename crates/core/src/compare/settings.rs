use std::io::Read;
use std::path::{Path, PathBuf};

use crate::settings::{Document, Part, SettingsSource};
use crate::vault::Keys;

fn is_saved(document: &Document, files: &Path, keys: &Keys) -> bool {
    let mut saved = Vec::new();
    let file = keys.locate(files, document.name.as_ref());
    let read = keys.open(&file).and_then(|file| file.take(document.content.len() as u64 + 1).read_to_end(&mut saved));
    read.is_ok() && saved == document.content
}

/// Settings that the copy does not have as they are now. If they cannot be read, nobody knows, so all of them count.
pub fn list_changed(source: &SettingsSource, part: Part, files: &Path, keys: &Keys) -> Vec<PathBuf> {
    match source.read(part) {
        Ok(settings) if settings.count() > 0 => {
            let changed = settings.documents.iter().filter(|document| !is_saved(document, files, keys));
            let changed = changed.map(|document| &document.name);
            changed.chain(settings.failed.iter().map(|failed| &failed.path)).map(PathBuf::from).collect()
        }
        _ => vec![part.id().into()],
    }
}
