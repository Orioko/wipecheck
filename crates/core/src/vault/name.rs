use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// The ending that the programs for this format know.
const SEALED: &str = "age";

/// `notes.txt` becomes `notes.txt.age`.
pub fn sealed_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(SEALED);
    name.into()
}

/// Nothing if a file with this name is not encrypted.
pub fn plain_name(name: &OsStr) -> Option<OsString> {
    let path = Path::new(name);
    path.extension().filter(|ending| *ending == SEALED).and(path.file_stem()).map(OsStr::to_owned)
}

pub fn plain_path(path: &Path) -> Option<PathBuf> {
    Some(path.with_file_name(plain_name(path.file_name()?)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_comes_back_as_it_was() {
        for name in ["notes.txt", ".env", "Makefile", "secret.age", "notes.", ".age", "a. b "] {
            let folder = Path::new(r"\\?\D:\files");
            let sealed = sealed_path(&folder.join(name));
            assert_eq!(plain_path(&sealed), Some(folder.join(name)), "{name}");
        }
        for name in ["notes.txt", "age", ".age"] {
            assert_eq!(plain_name(OsStr::new(name)), None, "{name}");
        }
    }
}
