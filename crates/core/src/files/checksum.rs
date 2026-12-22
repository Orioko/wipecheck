//! SHA-256 of files, which tells a damaged copy from a good one.

use std::fs::File;
use std::io;
use std::path::Path;

use sha2::{Digest, Sha256};

use super::block_reader::{BlockReader, open_on_drive};
use super::hashing::Hashing;
use super::monitor::CopyMonitor;
use super::transfer::transfer;
use crate::wide::to_verbatim;

pub type Checksum = [u8; 32];

pub fn checksum_of(content: &[u8]) -> Checksum {
    Sha256::digest(content).into()
}

fn read_checksum(file: BlockReader, monitor: &CopyMonitor, count: impl Fn(u64)) -> io::Result<Checksum> {
    let mut content = Hashing::new(io::sink());
    transfer(file, &mut content, monitor, count)?;
    Ok(content.finish())
}

pub fn checksum(file: &Path, monitor: &CopyMonitor) -> io::Result<Checksum> {
    read_checksum(BlockReader::new(File::open(to_verbatim(file))?)?, monitor, |_| {})
}

/// Reads what the drive has, not what Windows still remembers from writing it.
pub fn checksum_on_drive(file: &Path, monitor: &CopyMonitor) -> io::Result<Checksum> {
    let read = monitor.count_checked(|count| read_checksum(open_on_drive(file)?, monitor, count));
    read.map(|(checksum, _)| checksum)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::AtomicBool;

    use super::super::block_reader::{BLOCK, CHUNK};
    use super::*;

    #[test]
    fn both_ways_of_reading_give_the_same() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("video.");
        let is_cancelled = AtomicBool::new(false);
        for length in [0, 1, BLOCK, BLOCK + 1, CHUNK, CHUNK + BLOCK, 3_000_001] {
            let content: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
            fs::write(to_verbatim(&file), &content).unwrap();
            let monitor = CopyMonitor::new(0, &is_cancelled, &|_| {});
            assert_eq!(checksum_on_drive(&file, &monitor).unwrap(), checksum_of(&content), "{length}");
            assert_eq!(checksum(&file, &monitor).unwrap(), checksum_of(&content), "{length}");
        }
        fs::remove_file(to_verbatim(&file)).unwrap();
    }
}
