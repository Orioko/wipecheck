use std::fs;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use rayon::prelude::*;

use super::checksums::Checksums;
use super::listing::list_saved;
use crate::files::checked_copy::copy_known;
use crate::files::copy_file::copy_file;
use crate::files::monitor::CopyMonitor;
use crate::vault::{Keys, open_checked};

/// Brings files from the copy to the PC and makes sure that they are still what was saved.
pub struct Bringing<'a> {
    pub checksums: &'a Checksums,
    pub keys: &'a Keys,
    pub monitor: &'a CopyMonitor<'a>,
    pub kept_bytes: &'a AtomicU64,
}

impl Bringing<'_> {
    /// Counts what the PC has already.
    pub fn keep(&self, bytes: u64) {
        self.kept_bytes.fetch_add(bytes, Ordering::Relaxed);
        self.monitor.add(bytes);
        self.monitor.add_checked(bytes);
    }

    fn bring_file(&self, source: &Path, target: &Path) -> io::Result<()> {
        let expected = self.checksums.of(source);
        if let Some(key) = self.keys.of(source) {
            return open_checked(source, target, expected, key, self.monitor);
        }
        if let Some(expected) = expected {
            return copy_known(source, target, expected, self.monitor);
        }
        copy_file(source, target, self.monitor)?;
        self.monitor.add_checked(fs::metadata(target)?.len());
        Ok(())
    }

    /// Stops at the first error, because only the whole folder is of use.
    pub fn bring(&self, source: &Path, target: &Path) -> io::Result<()> {
        let info = fs::symlink_metadata(source)?;
        if info.is_file() {
            return self.bring_file(source, target);
        }
        if !info.is_dir() {
            return Ok(());
        }
        fs::create_dir(target)?;
        list_saved(source, self.keys)?.par_iter().try_for_each(|entry| {
            if self.monitor.is_cancelled() {
                return Err(io::ErrorKind::Interrupted.into());
            }
            self.bring(&entry.path, &target.join(&entry.name))
        })
    }
}
