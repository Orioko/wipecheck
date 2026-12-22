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

/// Windows does not tell `x.age` from `x.AGE`.
fn looks_encrypted(name: &OsStr) -> bool {
    Path::new(name).extension().is_some_and(|ending| ending.eq_ignore_ascii_case(SEALED))
}

/// A folder keeps its name. Only a folder `notes.age` gets the ending once more, because `notes.age` can be what became
/// of a file `notes` next to it.
pub fn sealed_folder(folder: &Path) -> PathBuf {
    let rename = |name: &OsStr| if looks_encrypted(name) { sealed_path(Path::new(name)) } else { name.into() };
    folder.iter().map(rename).collect()
}

pub fn plain_folder_name(name: &OsStr) -> OsString {
    plain_name(name).filter(|plain| looks_encrypted(plain)).unwrap_or_else(|| name.to_owned())
}

/// The place of a file in an encrypted copy. `inside` is its path in the folder of the item.
pub fn sealed_inside(inside: &Path) -> PathBuf {
    let folder = sealed_folder(inside.parent().unwrap_or(Path::new("")));
    sealed_path(&folder.join(inside.file_name().unwrap_or_default()))
}

/// The opposite of `sealed_inside`.
pub fn plain_inside(inside: &Path) -> PathBuf {
    let folder: PathBuf = inside.parent().into_iter().flat_map(Path::iter).map(plain_folder_name).collect();
    let name = inside.file_name().unwrap_or_default();
    folder.join(plain_name(name).unwrap_or_else(|| name.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_comes_back_as_it_was() {
        for name in ["notes.txt", ".env", "Makefile", "secret.age", "notes.", ".age", "a. b "] {
            for folder in ["", "docs", r"old.age\deep", "x.AGE", "x.age.age", ".age"] {
                let file = Path::new(folder).join(name);
                assert_eq!(plain_inside(&sealed_inside(&file)), file);
            }
        }
        for name in ["notes.txt", "age", ".age"] {
            assert_eq!(plain_name(OsStr::new(name)), None, "{name}");
        }
    }

    #[test]
    fn a_folder_never_gets_the_name_of_an_encrypted_file() {
        for folder in ["notes.age", "notes.AGE", "notes.age.age"] {
            let (name, file) = (sealed_folder(Path::new(folder)), Path::new(folder).with_extension(""));
            assert_ne!(name.to_string_lossy().to_lowercase(), sealed_path(&file).to_string_lossy().to_lowercase());
            assert_eq!(plain_folder_name(name.as_os_str()), folder);
        }
        assert_eq!(sealed_folder(Path::new("notes")), Path::new("notes"));
    }
}
