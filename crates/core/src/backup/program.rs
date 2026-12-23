//! The program goes along with the copies, so a new Windows needs nothing but the drive.

use std::fs;
use std::io;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::files::checked_copy::{copy_checked, delete_file};
use crate::files::checksum::checksum;
use crate::files::monitor::CopyMonitor;
use crate::files::paths::is_same_path;
use crate::files::resolve::resolve;
use crate::files::version::version_of;

pub const PROGRAM: &str = "Wipecheck.exe";
const DRAFT: &str = "Wipecheck.tmp";

/// Puts `program` into the folder with the copies. A newer version stays, because it can read all of them.
pub fn place_program(program: &Path, folder: &Path) -> io::Result<()> {
    let target = folder.join(PROGRAM);
    if is_same_path(&resolve(program), &resolve(&target)) {
        return Ok(());
    }
    let is_cancelled = AtomicBool::new(false);
    let monitor = CopyMonitor::new(0, &is_cancelled, &|_| {});
    let is_same = || Ok::<_, io::Error>(checksum(&target, &monitor)? == checksum(program, &monitor)?);
    let is_newer = || Ok::<_, io::Error>(version_of(&target)? > version_of(program)?);
    if target.is_file() && (is_newer()? || is_same().unwrap_or(false)) {
        return Ok(());
    }
    let draft = folder.join(DRAFT);
    delete_file(&draft);
    let placed = copy_checked(program, &draft, &monitor).and_then(|_| fs::rename(&draft, &target));
    if placed.is_err() {
        delete_file(&draft);
    }
    placed
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn the_program_is_there_once_and_never_gets_older() {
        let folder = tempfile::tempdir().unwrap();
        let target = folder.path().join(PROGRAM);
        let plain = env::current_exe().unwrap();
        place_program(&plain, folder.path()).unwrap();
        assert_eq!(fs::read(&target).unwrap(), fs::read(&plain).unwrap());
        place_program(&target, folder.path()).unwrap();

        let system = PathBuf::from(env::var("SystemRoot").unwrap()).join("System32");
        let with_version = system.join("notepad.exe");
        place_program(&with_version, folder.path()).unwrap();
        assert_eq!(fs::read(&target).unwrap(), fs::read(&with_version).unwrap(), "a version is newer than none");
        place_program(&plain, folder.path()).unwrap();
        assert_eq!(fs::read(&target).unwrap(), fs::read(&with_version).unwrap());
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
        assert!(place_program(&plain, &folder.path().join("gone")).is_err());
    }
}
