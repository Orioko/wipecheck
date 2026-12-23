use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::ptr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS, FILE_ATTRIBUTE_RECALL_ON_OPEN, FILE_BASIC_INFO,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES, FileBasicInfo, GetFileInformationByHandleEx,
};

use crate::wide::to_verbatim;

/// The file is not on this PC. Reading it would download it first.
const ONLY_IN_CLOUD: u32 =
    FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS | FILE_ATTRIBUTE_RECALL_ON_OPEN;
/// From the start of 1601, where Windows begins to count, to 1970.
const TO_UNIX: Duration = Duration::from_secs(11_644_473_600);

/// What Windows knows about a file or a folder without reading it.
pub struct FileState {
    pub size: u64,
    pub modified: Option<SystemTime>,
    /// When anything about the file has changed. Encrypted containers put the usual time back after they were written
    /// to, and this one gives them away. Drives such as USB sticks do not keep it.
    pub touched: Option<SystemTime>,
    /// Reading the content would download it first.
    pub is_only_in_cloud: bool,
}

fn read_touched(file: &File) -> io::Result<Option<SystemTime>> {
    let mut info = FILE_BASIC_INFO::default();
    // SAFETY: the handle is open, and the size is that of `info`.
    let succeeded = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileBasicInfo,
            ptr::from_mut(&mut info).cast(),
            size_of::<FILE_BASIC_INFO>() as u32,
        )
    };
    if succeeded == 0 {
        return Err(io::Error::last_os_error());
    }
    let ticks = info.ChangeTime.unsigned_abs();
    let since_1601 = Duration::from_micros(ticks / 10);
    Ok((ticks > 0).then(|| UNIX_EPOCH + since_1601.saturating_sub(TO_UNIX)))
}

/// Asks the file itself, because the list of its folder can be behind.
pub fn read_state(file: &Path) -> io::Result<FileState> {
    /* Folders open only with this flag. */
    let mut options = OpenOptions::new();
    options.access_mode(FILE_READ_ATTRIBUTES).custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
    let file = options.open(to_verbatim(file))?;
    let info = file.metadata()?;
    Ok(FileState {
        size: info.len(),
        modified: info.modified().ok(),
        touched: read_touched(&file)?,
        is_only_in_cloud: info.file_attributes() & ONLY_IN_CLOUD != 0,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_time_that_was_put_back_does_not_hide_a_change() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("vault.hc");
        fs::write(&file, "secret").unwrap();
        let old = SystemTime::now() - Duration::from_secs(100_000);
        File::options().write(true).open(&file).unwrap().set_modified(old).unwrap();
        let state = read_state(&file).unwrap();
        assert_eq!((state.size, state.modified, state.is_only_in_cloud), (6, Some(old), false));
        assert!(SystemTime::now().duration_since(state.touched.unwrap()).unwrap() < Duration::from_secs(60));
    }
}
