//! A copy counts only after the drive has given back the same content.

use std::fs;
use std::io;
use std::path::Path;

use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_NORMAL, SetFileAttributesW};

use super::checksum::{Checksum, checksum, checksum_of, checksum_on_drive};
use super::copy_file::copy_file;
use super::monitor::CopyMonitor;
use crate::message::Message;
use crate::wide::{to_verbatim, to_wide_path};

/// Programs write to their logs at any time, and the next attempt usually fits in between.
pub const ATTEMPTS: u32 = 3;

/// A copy of a read-only file is read-only too.
pub fn delete_file(file: &Path) {
    let path = to_wide_path(file);
    // SAFETY: the path ends with a zero and outlives the call.
    unsafe { SetFileAttributesW(path.as_ptr(), FILE_ATTRIBUTE_NORMAL) };
    let _ = fs::remove_file(to_verbatim(file));
}

/// `is_counted` says whether the monitor counts the file as read.
fn delete_copy(file: &Path, is_counted: bool, monitor: &CopyMonitor) {
    let size = fs::metadata(to_verbatim(file)).map_or(0, |info| info.len());
    monitor.remove(size);
    if is_counted {
        monitor.remove_checked(size);
    }
    delete_file(file);
}

/// Nothing if the copy is not what `find_expected` says. Only a good copy stays on the drive.
fn try_copy(
    source: &Path,
    target: &Path,
    monitor: &CopyMonitor,
    find_expected: impl FnOnce() -> io::Result<Checksum> + Send,
) -> io::Result<Option<Checksum>> {
    copy_file(source, target, monitor)?;
    let (expected, copy) = rayon::join(find_expected, || checksum_on_drive(target, monitor));
    let is_read = copy.is_ok();
    let result = expected.and_then(|expected| Ok(copy?).map(|copy| (copy == expected).then_some(copy)));
    if !matches!(result, Ok(Some(_))) {
        delete_copy(target, is_read, monitor);
    }
    result
}

/// Copies a file that other programs may change at the same time.
pub fn copy_checked(source: &Path, target: &Path, monitor: &CopyMonitor) -> io::Result<Checksum> {
    for _ in 0..ATTEMPTS {
        if let Some(checksum) = try_copy(source, target, monitor, || checksum(source, monitor))? {
            return Ok(checksum);
        }
    }
    Err(io::Error::other(Message::CopyDiffers))
}

/// Writes a text that is in no other file. Half of it must not stay on the drive.
pub fn write_checked(content: &[u8], target: &Path, monitor: &CopyMonitor) -> io::Result<Checksum> {
    let expected = checksum_of(content);
    let written = fs::write(target, content).and_then(|()| checksum_on_drive(target, monitor));
    if written.as_ref().is_ok_and(|written| *written == expected) {
        return Ok(expected);
    }
    delete_file(target);
    written.and_then(|_| Err(io::Error::other(Message::CopyDiffers)))
}

/// Copies a file whose content was known before.
pub fn copy_known(source: &Path, target: &Path, expected: Checksum, monitor: &CopyMonitor) -> io::Result<()> {
    for _ in 0..ATTEMPTS {
        if try_copy(source, target, monitor, || Ok(expected))?.is_some() {
            return Ok(());
        }
        if checksum(source, monitor)? != expected {
            return Err(io::Error::other(Message::DamagedInCopy));
        }
    }
    Err(io::Error::other(Message::CopyDiffers))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;

    struct Lab {
        root: tempfile::TempDir,
        is_cancelled: AtomicBool,
    }

    impl Lab {
        fn new(content: &str) -> Self {
            let root = tempfile::tempdir().unwrap();
            fs::write(root.path().join("original"), content).unwrap();
            Self { root, is_cancelled: AtomicBool::new(false) }
        }

        fn paths(&self) -> [PathBuf; 2] {
            ["original", "copy"].map(|name| self.root.path().join(name))
        }

        fn monitor(&self) -> CopyMonitor<'_> {
            CopyMonitor::new(0, &self.is_cancelled, &|_| {})
        }
    }

    #[test]
    fn a_copy_that_differs_is_deleted_even_if_it_is_read_only() {
        let lab = Lab::new("content");
        let ([original, copy], monitor) = (lab.paths(), lab.monitor());
        let mut permissions = fs::metadata(&original).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&original, permissions).unwrap();
        assert_eq!(try_copy(&original, &copy, &monitor, || Ok(checksum_of(b"other"))).unwrap(), None);
        assert!(!copy.exists());
        assert_eq!(monitor.copied(), 0);
        assert_eq!(copy_checked(&original, &copy, &monitor).unwrap(), checksum_of(b"content"));
        assert_eq!(monitor.copied(), 7);
    }

    #[test]
    fn a_file_that_never_rests_is_not_called_copied() {
        let lab = Lab::new("0");
        let ([original, copy], monitor) = (lab.paths(), lab.monitor());
        let is_over = AtomicBool::new(false);
        let result = std::thread::scope(|scope| {
            scope.spawn(|| {
                let mut number = 0_u64;
                while !is_over.load(Ordering::Relaxed) {
                    number += 1;
                    let _ = fs::write(&original, number.to_string().repeat(100_000));
                }
            });
            let result = copy_checked(&original, &copy, &monitor);
            is_over.store(true, Ordering::Relaxed);
            result
        });
        match result {
            Ok(checksum) => assert_eq!(checksum, checksum_of(&fs::read(&copy).unwrap())),
            Err(_) => assert!(!copy.exists()),
        }
    }

    #[test]
    fn a_damaged_original_is_told_from_a_bad_copy() {
        let lab = Lab::new("dam?ged");
        let ([original, copy], monitor) = (lab.paths(), lab.monitor());
        let error = copy_known(&original, &copy, checksum_of(b"damaged"), &monitor).unwrap_err();
        assert_eq!(Message::from(error), Message::DamagedInCopy);
        assert!(!copy.exists());
        copy_known(&original, &copy, checksum_of(b"dam?ged"), &monitor).unwrap();
        assert!(copy.exists());
    }
}
