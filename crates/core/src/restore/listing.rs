use std::ffi::OsString;
use std::fs::{self, FileType};
use std::io;
use std::path::{Path, PathBuf};

use crate::vault::Keys;

/// A file or a folder in a copy.
pub struct Saved {
    /// The name on the PC.
    pub name: OsString,
    pub path: PathBuf,
    pub kind: FileType,
}

/// What a folder of the copy holds. In an encrypted copy a file that is not encrypted was put there later, by the user or
/// by a stranger.
pub fn list_saved(folder: &Path, keys: &Keys) -> io::Result<Vec<Saved>> {
    let read = |entry: io::Result<fs::DirEntry>| {
        let entry = entry?;
        let (path, kind) = (entry.path(), entry.file_type()?);
        let name = if kind.is_dir() { keys.folder_name_of(&path) } else { keys.name_of(&path) };
        Ok(Saved { name, path, kind })
    };
    let mut saved = fs::read_dir(folder)?.map(read).collect::<io::Result<Vec<_>>>()?;
    if keys.of_copy(folder).is_some() {
        saved.retain(|saved| saved.kind.is_dir() || keys.of(&saved.path).is_some());
    }
    Ok(saved)
}
