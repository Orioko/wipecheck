use std::fs;
use std::io;
use std::path::Path;

use rayon::prelude::*;

use super::checksums::Checksums;
use crate::files::checked_copy::copy_known;
use crate::files::copy_file::copy_file;
use crate::files::monitor::CopyMonitor;

/// Brings files from the copy to the PC and makes sure that they are still what was saved.
pub struct Bringing<'a> {
    pub checksums: &'a Checksums,
    pub monitor: &'a CopyMonitor<'a>,
}

impl Bringing<'_> {
    fn bring_file(&self, source: &Path, target: &Path) -> io::Result<()> {
        if let Some(expected) = self.checksums.of(source) {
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
        let entries = fs::read_dir(source)?.collect::<io::Result<Vec<_>>>()?;
        entries.into_par_iter().try_for_each(|entry| {
            if self.monitor.is_cancelled() {
                return Err(io::ErrorKind::Interrupted.into());
            }
            self.bring(&entry.path(), &target.join(entry.file_name()))
        })
    }
}
