use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::{self, File, Metadata};
use std::io::{self, Read};
use std::path::Path;

use rayon::prelude::*;

use super::listing::{Saved, list_saved};
use crate::files::monitor::CopyMonitor;
use crate::vault::Keys;

const CHUNK: usize = 1 << 20;

fn has_same_time(left: &Metadata, right: &Metadata) -> bool {
    left.modified().is_ok_and(|left| right.modified().is_ok_and(|right| left == right))
}

pub fn has_same_content(saved: &Path, there: &Path, keys: &Keys, monitor: &CopyMonitor) -> io::Result<bool> {
    let (mut saved, mut there) = (keys.open(saved)?, File::open(there)?);
    let (mut saved_part, mut there_part) = (Vec::new(), Vec::new());
    while !monitor.is_cancelled() {
        saved_part.clear();
        there_part.clear();
        saved.by_ref().take(CHUNK as u64).read_to_end(&mut saved_part)?;
        there.by_ref().take(CHUNK as u64).read_to_end(&mut there_part)?;
        if saved_part != there_part {
            return Ok(false);
        }
        if saved_part.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn names_in(folder: &Path) -> io::Result<HashSet<OsString>> {
    fs::read_dir(folder)?.map(|entry| entry.map(|entry| entry.file_name())).collect()
}

/// The size of a file or a folder of the copy if the PC has the same. Copies keep the time of a file, so the content is
/// read only when the time differs, even by a moment. Nothing if they differ or if it was cancelled.
pub fn size_if_same(saved: &Path, there: &Path, keys: &Keys, monitor: &CopyMonitor) -> io::Result<Option<u64>> {
    let (saved_info, there_info) = (fs::metadata(saved)?, fs::metadata(there)?);
    if saved_info.is_dir() != there_info.is_dir() || monitor.is_cancelled() {
        return Ok(None);
    }
    if saved_info.is_file() {
        let is_same = keys.size_of(saved)? == there_info.len()
            && (has_same_time(&saved_info, &there_info) || has_same_content(saved, there, keys, monitor)?);
        return Ok(is_same.then_some(there_info.len()));
    }
    let entries = list_saved(saved, keys)?;
    if entries.iter().map(|entry| entry.name.clone()).collect::<HashSet<_>>() != names_in(there)? {
        return Ok(None);
    }
    /* An error ends the search as well as a difference, so both travel as errors. */
    let compare = |entry: &Saved| match size_if_same(&entry.path, &there.join(&entry.name), keys, monitor) {
        Ok(Some(size)) => Ok(size),
        Ok(None) => Err(None),
        Err(error) => Err(Some(error)),
    };
    match entries.par_iter().map(compare).try_reduce(|| 0, |one, other| Ok(one + other)) {
        Ok(size) => Ok(Some(size)),
        Err(None) => Ok(None),
        Err(Some(error)) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::AtomicBool;
    use std::time::{Duration, SystemTime};

    use super::*;

    fn compare(left: &Path, right: &Path) -> bool {
        let is_cancelled = AtomicBool::new(false);
        let monitor = CopyMonitor::new(0, &is_cancelled, &|_| {});
        size_if_same(left, right, &Keys::default(), &monitor).unwrap().is_some()
    }

    fn put(file: PathBuf, content: &str, age: u64) -> PathBuf {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, content).unwrap();
        let time = SystemTime::now() - Duration::from_secs(age);
        File::options().write(true).open(&file).unwrap().set_modified(time).unwrap();
        file
    }

    #[test]
    fn a_file_of_the_same_size_is_read_if_its_time_differs() {
        let root = tempfile::tempdir().unwrap();
        let saved = put(root.path().join("saved"), "one", 5000);
        assert!(compare(&saved, &put(root.path().join("later"), "one", 0)));
        assert!(!compare(&saved, &put(root.path().join("other"), "two", 0)));
        assert!(!compare(&saved, &put(root.path().join("longer"), "one more", 5000)));
        assert!(!compare(&saved, &put(root.path().join("nearly"), "two", 5000)));
    }

    #[test]
    fn folders_are_the_same_only_with_the_same_files() {
        let root = tempfile::tempdir().unwrap();
        let [left, right] = ["left", "right"].map(|name| root.path().join(name));
        for folder in [&left, &right] {
            put(folder.join(r"refs\main"), "abc", 100);
        }
        assert!(compare(&left, &right));
        put(right.join(r"refs\new"), "abc", 100);
        assert!(!compare(&left, &right) && !compare(&right, &left));
    }
}
