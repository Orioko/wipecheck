//! SHA-256 of files, which tells a damaged copy from a good one.

use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind, Read};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;

use sha2::{Digest, Sha256};
use windows_sys::Win32::Foundation::ERROR_INVALID_PARAMETER;
use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_NO_BUFFERING;

use super::monitor::CopyMonitor;
use crate::wide::to_verbatim;

pub type Checksum = [u8; 32];

const CHUNK: u64 = 1 << 20;
/// Without the memory of Windows in between, a drive takes only whole blocks at addresses that fit them.
const BLOCK: usize = 4096;

pub fn checksum_of(content: &[u8]) -> Checksum {
    Sha256::digest(content).into()
}

/// Hands over the content part by part. A file that grows in the meantime is read to its old end.
fn read_parts(mut file: File, mut take: impl FnMut(&[u8]) -> io::Result<()>) -> io::Result<()> {
    let length = file.metadata()?.len();
    let size = (length.clamp(1, CHUNK) as usize).next_multiple_of(BLOCK);
    let mut memory = vec![0; size + BLOCK];
    let start = memory.as_ptr().align_offset(BLOCK);
    let buffer = &mut memory[start..start + size];
    let mut done = 0;
    while done < length {
        let count = file.read(buffer)?;
        if count == 0 {
            return Err(ErrorKind::UnexpectedEof.into());
        }
        take(&buffer[..count])?;
        done += count as u64;
    }
    Ok(())
}

fn read_checksum(file: File, monitor: &CopyMonitor, on_part: impl Fn(u64)) -> io::Result<Checksum> {
    let mut hasher = Sha256::new();
    read_parts(file, |part| {
        if monitor.is_cancelled() {
            return Err(ErrorKind::Interrupted.into());
        }
        hasher.update(part);
        on_part(part.len() as u64);
        Ok(())
    })?;
    Ok(hasher.finalize().into())
}

pub fn checksum(file: &Path, monitor: &CopyMonitor) -> io::Result<Checksum> {
    read_checksum(File::open(to_verbatim(file))?, monitor, |_| {})
}

/// Reads what the drive has, not what Windows still remembers from writing it.
pub fn checksum_on_drive(file: &Path, monitor: &CopyMonitor) -> io::Result<Checksum> {
    let path = to_verbatim(file);
    let counted = std::cell::Cell::new(0);
    let count = |bytes| {
        counted.set(counted.get() + bytes);
        monitor.add_checked(bytes);
    };
    let read = |flags| read_checksum(OpenOptions::new().read(true).custom_flags(flags).open(&path)?, monitor, count);
    let result = read(FILE_FLAG_NO_BUFFERING).or_else(|error| {
        /* Some network and virtual drives cannot do without the memory. */
        let is_unsupported = error.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32);
        if !is_unsupported {
            return Err(error);
        }
        monitor.remove_checked(counted.take());
        read(0)
    });
    if result.is_err() {
        monitor.remove_checked(counted.get());
    }
    result
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::AtomicBool;

    use super::*;

    #[test]
    fn both_ways_of_reading_give_the_same() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("video.");
        let is_cancelled = AtomicBool::new(false);
        for length in [0, 1, BLOCK, BLOCK + 1, CHUNK as usize, CHUNK as usize + BLOCK, 3_000_001] {
            let content: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
            fs::write(to_verbatim(&file), &content).unwrap();
            let monitor = CopyMonitor::new(0, &is_cancelled, &|_| {});
            assert_eq!(checksum_on_drive(&file, &monitor).unwrap(), checksum_of(&content), "{length}");
            assert_eq!(checksum(&file, &monitor).unwrap(), checksum_of(&content), "{length}");
        }
        fs::remove_file(to_verbatim(&file)).unwrap();
    }
}
