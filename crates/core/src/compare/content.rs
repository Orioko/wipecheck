use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, PoisonError};

use crate::files::monitor::CopyMonitor;
use crate::files::state::FileState;
use crate::restore::has_same_content;
use crate::vault::Keys;
use crate::wide::to_verbatim;

/// The whole scan has to end soon, even after an update of Windows that has touched every file.
const MOST_BYTES: u64 = 2 << 30;
/// Finding a file on a hard drive takes about as long as reading this much.
const SEARCH: u64 = 1 << 20;

const SECTOR: u64 = 512;
const SMALLEST_CONTAINER: u64 = 256 << 10;
const SAMPLE: u64 = 4 << 10;
/// Noise has every byte about 16 times in a sample. Any other kind of file has some of them far more often.
const MOST_REPEATS: usize = 64;

fn starts_with_noise(file: &Path) -> bool {
    let mut sample = Vec::new();
    let read = File::open(to_verbatim(file)).and_then(|file| file.take(SAMPLE).read_to_end(&mut sample));
    let mut counts = [0; 256];
    for byte in sample {
        counts[usize::from(byte)] += 1;
    }
    read.is_err() || counts.iter().all(|count| *count <= MOST_REPEATS)
}

/// Encrypted containers, such as those of VeraCrypt, keep their size and put their old time back after every change.
/// They look like noise from the first byte and consist of whole sectors.
pub fn can_hide_changes(file: &Path, state: &FileState) -> bool {
    let has_sectors = state.size >= SMALLEST_CONTAINER && state.size.is_multiple_of(SECTOR);
    has_sectors && (state.is_only_in_cloud || starts_with_noise(file))
}

/// Compares files by what is in them, but only as much as fits into a scan.
pub struct Reading<'a> {
    pub keys: &'a Keys,
    pub is_cancelled: &'a AtomicBool,
    left: Mutex<u64>,
}

impl<'a> Reading<'a> {
    pub fn new(keys: &'a Keys, is_cancelled: &'a AtomicBool) -> Self {
        Self { keys, is_cancelled, left: Mutex::new(MOST_BYTES) }
    }

    fn take(&self, size: u64) -> bool {
        let mut left = self.left.lock().unwrap_or_else(PoisonError::into_inner);
        let rest = left.checked_sub(size.saturating_add(SEARCH));
        *left = rest.unwrap_or(*left);
        rest.is_some()
    }

    /// Nothing if it would take too long or download the file from the cloud.
    pub fn is_same(&self, saved: &Path, file: &Path, state: &FileState) -> Option<bool> {
        if state.is_only_in_cloud || !self.take(state.size) {
            return None;
        }
        let monitor = CopyMonitor::new(0, self.is_cancelled, &|_| {});
        Some(has_same_content(&to_verbatim(saved), &to_verbatim(file), self.keys, &monitor).unwrap_or(false))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use sha2::{Digest, Sha256};

    use super::*;
    use crate::files::state::read_state;

    #[test]
    fn only_noise_in_whole_sectors_can_hide_changes() {
        let folder = tempfile::tempdir().unwrap();
        let can_hide = |content: &[u8]| {
            let file = folder.path().join("file");
            fs::write(&file, content).unwrap();
            can_hide_changes(&file, &read_state(&file).unwrap())
        };
        let noise: Vec<u8> = (0..20_000_u32).flat_map(|index| Sha256::digest(index.to_le_bytes())).collect();
        assert!(can_hide(&noise[..512 * 1_024]));
        assert!(!can_hide(&noise[..512 * 1_024 - 1]), "not whole sectors");
        assert!(!can_hide(&noise[..512 * 8]), "too small");
        assert!(!can_hide(&"text of a letter ".repeat(65_536).into_bytes()[..1 << 20]));
    }

    #[test]
    fn a_scan_does_not_read_for_hours() {
        let folder = tempfile::tempdir().unwrap();
        let [one, other] = ["one", "other"].map(|name| folder.path().join(name));
        fs::write(&one, "content").unwrap();
        fs::write(&other, "c0ntent").unwrap();
        let (keys, is_cancelled) = (Keys::default(), AtomicBool::new(false));
        let reading = Reading::new(&keys, &is_cancelled);
        let state = read_state(&one).unwrap();
        assert_eq!(reading.is_same(&one, &one, &state), Some(true));
        assert_eq!(reading.is_same(&one, &other, &state), Some(false));
        assert_eq!(reading.is_same(&one, &folder.path().join("gone"), &state), Some(false));
        assert!(reading.take(MOST_BYTES / 2) && !reading.take(MOST_BYTES / 2));
        *reading.left.lock().unwrap() = 0;
        assert_eq!(reading.is_same(&one, &one, &state), None);
    }
}
