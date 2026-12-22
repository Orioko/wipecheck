use std::io::{self, ErrorKind};
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

use windows_sys::Win32::Storage::FileSystem::MoveFileExW;

use crate::wide::to_wide_path;

const ATTEMPTS: u32 = 20;
const PAUSE: Duration = Duration::from_millis(100);

/// Gives a file or a folder another name on the same drive. Unlike `fs::rename`, it never replaces what already has that
/// name, not even if it has appeared a moment ago.
pub fn move_file(from: &Path, to: &Path) -> io::Result<()> {
    let (from, to) = (to_wide_path(from), to_wide_path(to));
    let mut attempt = 1;
    loop {
        // SAFETY: both paths end with a zero and outlive the call.
        if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 0) } != 0 {
            return Ok(());
        }
        let error = io::Error::last_os_error();
        /* Antivirus programs look into new files for a moment and hold the folder around them. */
        if error.kind() != ErrorKind::PermissionDenied || attempt == ATTEMPTS {
            return Err(error);
        }
        attempt += 1;
        sleep(PAUSE);
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn nothing_is_ever_replaced() {
        let root = tempfile::tempdir().unwrap();
        let [new, mine, folder] = ["new", "mine", "folder"].map(|name| root.path().join(name));
        fs::write(&new, "new").unwrap();
        fs::write(&mine, "mine").unwrap();
        fs::create_dir(&folder).unwrap();
        for taken in [&mine, &folder] {
            assert_eq!(move_file(&new, taken).unwrap_err().kind(), ErrorKind::AlreadyExists);
        }
        assert_eq!(fs::read_to_string(&mine).unwrap(), "mine");
        move_file(&new, &folder.join("new")).unwrap();
        assert!(!new.exists());
    }
}
