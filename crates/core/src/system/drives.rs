use std::env;
use std::path::{Path, PathBuf};
use std::ptr;

use serde::Serialize;
use windows_sys::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
};

use super::usb::is_on_usb;
use crate::wide::to_wide;

const LABEL_LENGTH: usize = 261;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DriveKind {
    Fixed,
    Removable,
    Network,
}

#[derive(Clone, Debug)]
pub struct Drive {
    pub root: PathBuf,
    pub label: String,
    pub kind: DriveKind,
    /// Can be unplugged and taken to another PC.
    pub is_portable: bool,
    pub free_bytes: u64,
    pub total_bytes: u64,
}

struct Space {
    free: u64,
    total: u64,
}

fn read_space(root: &Path) -> Option<Space> {
    let root = to_wide(root.as_os_str());
    let mut space = Space { free: 0, total: 0 };
    // SAFETY: `root` ends with a zero and `space` outlives the call.
    let succeeded = unsafe { GetDiskFreeSpaceExW(root.as_ptr(), &mut space.free, &mut space.total, ptr::null_mut()) };
    (succeeded != 0).then_some(space)
}

pub fn free_bytes(root: &Path) -> Option<u64> {
    read_space(root).map(|space| space.free)
}

fn read_kind(root: &Path) -> Option<DriveKind> {
    let root = to_wide(root.as_os_str());
    // SAFETY: `root` ends with a zero.
    match unsafe { GetDriveTypeW(root.as_ptr()) } {
        2 => Some(DriveKind::Removable),
        3 => Some(DriveKind::Fixed),
        4 => Some(DriveKind::Network),
        _ => None,
    }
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

pub fn system_drive() -> String {
    env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned())
}

fn read_drive(root: PathBuf, kind: DriveKind) -> Option<Drive> {
    let space = read_space(&root)?;
    let is_portable = kind == DriveKind::Removable || kind == DriveKind::Fixed && is_on_usb(&root);
    let label = volume_label(&root);
    Some(Drive { root, label, kind, is_portable, free_bytes: space.free, total_bytes: space.total })
}

/// Asks only the wanted drives for details, because a network drive that is away answers slowly.
fn list_drives_of(is_wanted: impl Fn(DriveKind) -> bool) -> Vec<Drive> {
    // SAFETY: the function takes no arguments.
    let present = unsafe { GetLogicalDrives() };
    ('A'..='Z')
        .enumerate()
        .filter(|(index, _)| present & (1 << index) != 0)
        .map(|(_, letter)| PathBuf::from(format!("{letter}:\\")))
        .filter_map(|root| read_kind(&root).filter(|kind| is_wanted(*kind)).and_then(|kind| read_drive(root, kind)))
        .collect()
}

pub fn list_drives() -> Vec<Drive> {
    list_drives_of(|_| true)
}

pub fn list_fixed_drives() -> Vec<Drive> {
    list_drives_of(|kind| kind == DriveKind::Fixed)
}
