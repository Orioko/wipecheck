use std::fs::File;
use std::os::windows::io::AsRawHandle;
use std::ptr;

use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_ARCHIVE, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_NOT_CONTENT_INDEXED,
    FILE_ATTRIBUTE_READONLY, FILE_ATTRIBUTE_SYSTEM, FILE_BASIC_INFO, FileBasicInfo, GetFileInformationByHandleEx,
    SetFileInformationByHandle,
};

const SIZE: u32 = size_of::<FILE_BASIC_INFO>() as u32;
/// The others describe how a drive stores a file.
const KEPT: u32 = FILE_ATTRIBUTE_READONLY
    | FILE_ATTRIBUTE_HIDDEN
    | FILE_ATTRIBUTE_SYSTEM
    | FILE_ATTRIBUTE_ARCHIVE
    | FILE_ATTRIBUTE_NOT_CONTENT_INDEXED;

/// Gives a new file the times and attributes of another one. Some drives cannot keep all of them, and the content is
/// good without them too.
pub fn copy_properties(from: &File, to: &File) {
    let mut info = FILE_BASIC_INFO::default();
    // SAFETY: the handle is open, and `info` has the size and the type that this class of information needs.
    let is_known = unsafe {
        GetFileInformationByHandleEx(from.as_raw_handle(), FileBasicInfo, ptr::from_mut(&mut info).cast(), SIZE)
    };
    if is_known == 0 {
        return;
    }
    let kept = info.FileAttributes & KEPT;
    /* Zero means that nothing changes. */
    info.FileAttributes = if kept == 0 { FILE_ATTRIBUTE_NORMAL } else { kept };
    info.ChangeTime = 0;
    // SAFETY: as above.
    unsafe { SetFileInformationByHandle(to.as_raw_handle(), FileBasicInfo, ptr::from_ref(&info).cast(), SIZE) };
}

#[cfg(test)]
mod tests {
    use std::fs::{self, FileTimes};
    use std::os::windows::fs::{FileTimesExt, MetadataExt};
    use std::time::{Duration, SystemTime};

    use super::*;

    #[test]
    fn dates_and_attributes_stay() {
        let folder = tempfile::tempdir().unwrap();
        let [original, copy] = ["original", "copy"].map(|name| folder.path().join(name));
        let from = File::create(&original).unwrap();
        let [modified, created] = [1_000_000, 2_000_000].map(|age| SystemTime::now() - Duration::from_secs(age));
        from.set_times(FileTimes::new().set_modified(modified).set_created(created)).unwrap();
        let mut permissions = from.metadata().unwrap().permissions();
        permissions.set_readonly(true);
        from.set_permissions(permissions).unwrap();
        copy_properties(&from, &File::create(&copy).unwrap());
        let [original, copy] = [&original, &copy].map(|file| fs::metadata(file).unwrap());
        assert_eq!(copy.last_write_time(), original.last_write_time());
        assert_eq!(copy.creation_time(), original.creation_time());
        assert_eq!(copy.file_attributes(), original.file_attributes());
        assert!(copy.permissions().readonly());
    }
}
