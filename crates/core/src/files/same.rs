use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::{self, File, Metadata};
use std::io::{self, Read};
use std::path::Path;

use rayon::prelude::*;

use super::monitor::CopyMonitor;

const CHUNK: usize = 1 << 20;

fn has_same_time(left: &Metadata, right: &Metadata) -> bool {
    left.modified().is_ok_and(|left| right.modified().is_ok_and(|right| left == right))
}

fn has_same_content(left: &Path, right: &Path, monitor: &CopyMonitor) -> io::Result<bool> {
    let (mut left, mut right) = (File::open(left)?, File::open(right)?);
    let (mut left_part, mut right_part) = (Vec::new(), Vec::new());
    while !monitor.is_cancelled() {
        left_part.clear();
        right_part.clear();
        left.by_ref().take(CHUNK as u64).read_to_end(&mut left_part)?;
        right.by_ref().take(CHUNK as u64).read_to_end(&mut right_part)?;
        if left_part != right_part {
            return Ok(false);
        }
        if left_part.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn names_in(folder: &Path) -> io::Result<HashSet<OsString>> {
    fs::read_dir(folder)?.map(|entry| entry.map(|entry| entry.file_name())).collect()
}

/// The size of a file or a folder if the other one is the same. Copies keep the time of a file, so the content is read
/// only when the time differs, even by a moment. Nothing if they differ or if it was cancelled.
pub fn size_if_same(left: &Path, right: &Path, monitor: &CopyMonitor) -> io::Result<Option<u64>> {
    let (left_info, right_info) = (fs::metadata(left)?, fs::metadata(right)?);
    if left_info.is_dir() != right_info.is_dir() || monitor.is_cancelled() {
        return Ok(None);
    }
    if left_info.is_file() {
        let is_same = left_info.len() == right_info.len()
            && (has_same_time(&left_info, &right_info) || has_same_content(left, right, monitor)?);
        return Ok(is_same.then_some(left_info.len()));
    }
    let names = names_in(left)?;
    if names != names_in(right)? {
        return Ok(None);
    }
    /* An error ends the search as well as a difference, so both travel as errors. */
    let sizes = names.par_iter().map(|name| match size_if_same(&left.join(name), &right.join(name), monitor) {
        Ok(Some(size)) => Ok(size),
        Ok(None) => Err(None),
        Err(error) => Err(Some(error)),
    });
    match sizes.try_reduce(|| 0, |one, other| Ok(one + other)) {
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
        size_if_same(left, right, &CopyMonitor::new(0, &AtomicBool::new(false), &|_| {})).unwrap().is_some()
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
