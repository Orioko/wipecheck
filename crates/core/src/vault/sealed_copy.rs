//! Encrypted copies count only after the drive has given back the same content, as all others.

use std::fs::File;
use std::io::{self, BufReader, BufWriter, IntoInnerError, Write};
use std::path::Path;

use super::key::{Key, damage, is_damage};
use crate::files::block_reader::open_on_drive;
use crate::files::checked_copy::{ATTEMPTS, delete_file};
use crate::files::checksum::{Checksum, checksum, checksum_of, checksum_on_drive};
use crate::files::hashing::Hashing;
use crate::files::monitor::CopyMonitor;
use crate::files::properties::copy_properties;
use crate::files::transfer::{PART, transfer};
use crate::message::Message;
use crate::wide::to_verbatim;

/// Checksums of an encrypted file and of what is in it.
struct Checksums {
    sealed: Checksum,
    plain: Checksum,
}

/// Returns the size of the content.
fn seal(source: &Path, target: &Path, key: &Key, monitor: &CopyMonitor) -> io::Result<u64> {
    monitor
        .count_copied(|count| {
            let input = File::open(to_verbatim(source))?;
            let output = BufWriter::with_capacity(PART, File::create(to_verbatim(target))?);
            let mut sealed = key.seal(output)?;
            transfer(&input, &mut sealed, monitor, count)?;
            let output = sealed.finish()?.into_inner().map_err(IntoInnerError::into_error)?;
            copy_properties(&input, &output);
            Ok(())
        })
        .map(|((), size)| size)
}

/// Nothing if the drive gives back something that cannot be opened.
fn read_sealed(file: &Path, key: &Key, monitor: &CopyMonitor) -> io::Result<Option<Checksums>> {
    let read = monitor.count_checked(|count| {
        let mut sealed = Hashing::new(open_on_drive(file)?);
        let mut plain = Hashing::new(io::sink());
        transfer(key.open(&mut sealed)?, &mut plain, monitor, count)?;
        Ok(Checksums { sealed: sealed.finish(), plain: plain.finish() })
    });
    match read {
        Err(error) if is_damage(&error) => Ok(None),
        read => read.map(|(checksums, _)| Some(checksums)),
    }
}

/// Nothing if the original has changed in the meantime or the drive gives back something else.
fn try_seal(source: &Path, target: &Path, key: &Key, monitor: &CopyMonitor) -> io::Result<Option<Checksum>> {
    let size = seal(source, target, key, monitor)?;
    let (original, copy) = rayon::join(|| checksum(source, monitor), || read_sealed(target, key, monitor));
    let is_read = matches!(copy, Ok(Some(_)));
    let result = original.and_then(|original| Ok(copy?.filter(|copy| copy.plain == original)));
    if !matches!(result, Ok(Some(_))) {
        monitor.remove(size);
        monitor.remove_checked(if is_read { size } else { 0 });
    }
    result.map(|copy| copy.map(|copy| copy.sealed))
}

/// Nothing if the drive gives back something else than what was in the copy. An encrypted file proves only that it was
/// made with the key, and `expected` tells it from the other files of the copy.
fn try_open(
    source: &Path,
    target: &Path,
    expected: Option<Checksum>,
    key: &Key,
    monitor: &CopyMonitor,
) -> io::Result<Option<()>> {
    let (content, size) = monitor.count_copied(|count| {
        let input = File::open(to_verbatim(source))?;
        let output = File::create(to_verbatim(target))?;
        let mut sealed = Hashing::new(BufReader::with_capacity(PART, &input));
        let mut plain = Hashing::new(&output);
        transfer(key.open(&mut sealed)?, &mut plain, monitor, count)?;
        if expected.is_some_and(|expected| expected != sealed.finish()) {
            return Err(damage());
        }
        copy_properties(&input, &output);
        Ok(plain.finish())
    })?;
    let there = checksum_on_drive(target, monitor);
    let is_same = matches!(there, Ok(there) if there == content);
    if !is_same {
        monitor.remove(size);
        monitor.remove_checked(if there.is_ok() { size } else { 0 });
    }
    there.map(|_| is_same.then_some(()))
}

/// Tries again if the copy is not the same as the original, and leaves nothing behind if it never is.
fn repeat<T>(target: &Path, attempt: impl Fn() -> io::Result<Option<T>>) -> io::Result<T> {
    for _ in 0..ATTEMPTS {
        let result = attempt();
        if !matches!(result, Ok(Some(_))) {
            delete_file(target);
        }
        if let Some(done) = result? {
            return Ok(done);
        }
    }
    Err(io::Error::other(Message::CopyDiffers))
}

/// Encrypts a file that other programs may change at the same time. Returns the checksum of the encrypted file.
pub fn seal_checked(source: &Path, target: &Path, key: &Key, monitor: &CopyMonitor) -> io::Result<Checksum> {
    repeat(target, || try_seal(source, target, key, monitor))
}

/// Encrypts a content that is in no file.
pub fn seal_content(content: &[u8], target: &Path, key: &Key, monitor: &CopyMonitor) -> io::Result<Checksum> {
    let expected = checksum_of(content);
    repeat(target, || {
        let mut sealed = key.seal(File::create(to_verbatim(target))?)?;
        sealed.write_all(content)?;
        sealed.finish()?;
        let copy = read_sealed(target, key, monitor)?;
        Ok(copy.filter(|copy| copy.plain == expected).map(|copy| copy.sealed))
    })
}

/// Decrypts a file of a copy.
pub fn open_checked(
    source: &Path,
    target: &Path,
    expected: Option<Checksum>,
    key: &Key,
    monitor: &CopyMonitor,
) -> io::Result<()> {
    repeat(target, || try_open(source, target, expected, key, monitor))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::AtomicBool;

    use super::*;

    #[test]
    fn a_file_comes_back_as_it_was() {
        let folder = tempfile::tempdir().unwrap();
        let [original, sealed, back] = ["original", "sealed", "back"].map(|name| folder.path().join(name));
        let is_cancelled = AtomicBool::new(false);
        let key = Key::generate();
        for size in [0, 5, PART + 7] {
            let monitor = CopyMonitor::new(0, &is_cancelled, &|_| {});
            let content: Vec<u8> = (0..size).map(|index| (index % 251) as u8).collect();
            fs::write(&original, &content).unwrap();
            let checksum = seal_checked(&original, &sealed, &key, &monitor).unwrap();
            let encrypted = fs::read(&sealed).unwrap();
            assert_eq!(checksum, checksum_of(&encrypted));
            assert!(size == 0 || !encrypted.windows(5).any(|part| part == &content[..5]));
            open_checked(&sealed, &back, Some(checksum), &key, &monitor).unwrap();
            assert_eq!(fs::read(&back).unwrap(), content);
            assert_eq!(monitor.copied(), 2 * size as u64);
            let modified = |file| fs::metadata(file).unwrap().modified().unwrap();
            assert_eq!(modified(&back), modified(&original));
        }
    }

    #[test]
    fn a_damaged_or_swapped_file_never_gets_to_the_pc() {
        let folder = tempfile::tempdir().unwrap();
        let [original, sealed, back] = ["original", "sealed", "back"].map(|name| folder.path().join(name));
        let is_cancelled = AtomicBool::new(false);
        let monitor = CopyMonitor::new(0, &is_cancelled, &|_| {});
        let key = Key::generate();
        fs::write(&original, vec![7; 100_000]).unwrap();
        let checksum = seal_checked(&original, &sealed, &key, &monitor).unwrap();
        let mut attempts = vec![(Some(checksum_of(b"other")), key.clone()), (Some(checksum), Key::generate())];
        let mut encrypted = fs::read(&sealed).unwrap();
        *encrypted.last_mut().unwrap() ^= 1;
        attempts.push((None, key));
        for (index, (expected, key)) in attempts.iter().enumerate() {
            if index == 2 {
                fs::write(&sealed, &encrypted).unwrap();
            }
            let error = open_checked(&sealed, &back, *expected, key, &monitor).unwrap_err();
            assert_eq!(Message::from(error), Message::DamagedInCopy, "{index}");
            assert!(!back.exists());
        }
        assert_eq!(monitor.copied(), 100_000);
    }
}
