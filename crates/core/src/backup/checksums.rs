//! The list of checksums in every copy. Other programs can read it too, for example `sha256sum --check`.

use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::files::checksum::Checksum;

pub const CHECKSUMS: &str = "checksums.sha256";
const SEPARATOR: &str = "  ";

/// The names are paths inside the copy with `/` between folders.
pub type ChecksumList = HashMap<String, Checksum>;

fn to_hex(checksum: &Checksum) -> String {
    checksum.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn from_hex(text: &str) -> Option<Checksum> {
    if text.len() != size_of::<Checksum>() * 2 || !text.is_ascii() {
        return None;
    }
    let mut checksum = Checksum::default();
    for (index, byte) in checksum.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).ok()?;
    }
    Some(checksum)
}

/// A name that is no proper text cannot be found again, so it stays out of the list.
pub fn name_in_list(folder: &Path, file: &Path) -> Option<String> {
    Some(file.strip_prefix(folder).ok()?.to_str()?.replace('\\', "/"))
}

/// Writes the lines to the drive before the item counts as complete.
pub fn add_checksums(folder: &Path, files: &[(PathBuf, Checksum)]) -> io::Result<()> {
    if files.is_empty() {
        return Ok(());
    }
    let to_line = |(file, checksum): &(PathBuf, Checksum)| {
        Some(format!("{}{SEPARATOR}{}\n", to_hex(checksum), name_in_list(folder, file)?))
    };
    let lines: String = files.iter().filter_map(to_line).collect();
    let mut list = OpenOptions::new().create(true).append(true).open(folder.join(CHECKSUMS))?;
    list.write_all(lines.as_bytes())?;
    list.sync_all()
}

/// Nothing if the copy has no list, as those of older versions.
pub fn read_checksums(folder: &Path) -> Option<ChecksumList> {
    let list = String::from_utf8_lossy(&fs::read(folder.join(CHECKSUMS)).ok()?).into_owned();
    let read_line = |line: &str| {
        let (checksum, name) = line.split_once(SEPARATOR)?;
        Some((name.to_owned(), from_hex(checksum)?))
    };
    Some(list.lines().filter_map(read_line).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::checksum::checksum_of;

    #[test]
    fn what_was_written_can_be_read_again() {
        let folder = tempfile::tempdir().unwrap();
        assert!(read_checksums(folder.path()).is_none());
        let (first, second) = (checksum_of(b"first"), checksum_of(b"second"));
        let files = |name: &str, checksum| [(folder.path().join(name), checksum)];
        add_checksums(folder.path(), &files(r"files\A  b\ü.txt", first)).unwrap();
        add_checksums(folder.path(), &files("c", second)).unwrap();
        let list = read_checksums(folder.path()).unwrap();
        assert_eq!(list, HashMap::from([("files/A  b/ü.txt".to_owned(), first), ("c".to_owned(), second)]));
    }

    #[test]
    fn damaged_lines_are_left_out() {
        for line in ["", "abc  a.txt", &format!("{}  a.txt", "z".repeat(64)), &format!("{}  a.txt", "é".repeat(32))] {
            assert!(line.split_once(SEPARATOR).is_none_or(|(checksum, _)| from_hex(checksum).is_none()), "{line}");
        }
    }
}
