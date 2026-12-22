use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr;

use windows_sys::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
};

const DRIVE_FIXED: u32 = 3;
const LABEL_LENGTH: usize = 261;

#[derive(Clone, Debug)]
pub struct Drive {
    pub root: PathBuf,
    pub label: String,
    pub free_bytes: u64,
}

fn to_wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain([0]).collect()
}

pub fn free_bytes(root: &Path) -> Option<u64> {
    let root = to_wide(root.as_os_str());
    let mut free = 0;
    // SAFETY: `root` ends with a zero and `free` outlives the call.
    let succeeded = unsafe { GetDiskFreeSpaceExW(root.as_ptr(), &mut free, ptr::null_mut(), ptr::null_mut()) };
    (succeeded != 0).then_some(free)
}

fn is_fixed(root: &Path) -> bool {
    let root = to_wide(root.as_os_str());
    // SAFETY: `root` ends with a zero.
    unsafe { GetDriveTypeW(root.as_ptr()) == DRIVE_FIXED }
}

fn volume_label(root: &Path) -> String {
    let root = to_wide(root.as_os_str());
    let mut label = [0u16; LABEL_LENGTH];
    // SAFETY: the buffer length matches `label`, and the other outputs may be null.
    let succeeded = unsafe {
        GetVolumeInformationW(
            root.as_ptr(),
            label.as_mut_ptr(),
            label.len() as u32,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            0,
        )
    };
    if succeeded == 0 {
        return String::new();
    }
    let length = label.iter().position(|unit| *unit == 0).unwrap_or(label.len());
    String::from_utf16_lossy(&label[..length])
}

pub fn list_fixed_drives() -> Vec<Drive> {
    // SAFETY: the function takes no arguments.
    let present = unsafe { GetLogicalDrives() };
    ('A'..='Z')
        .enumerate()
        .filter(|(index, _)| present & (1 << index) != 0)
        .map(|(_, letter)| PathBuf::from(format!("{letter}:\\")))
        .filter(|root| is_fixed(root))
        .filter_map(|root| Some(Drive { free_bytes: free_bytes(&root)?, label: volume_label(&root), root }))
        .collect()
}
