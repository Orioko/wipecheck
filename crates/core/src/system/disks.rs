//! One disk can hold several drives. Whoever deletes all its partitions to install Windows loses them all.

use std::path::Path;

use windows_sys::Win32::Storage::FileSystem::IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS;
use windows_sys::Win32::System::Ioctl::DISK_EXTENT;

use super::bus::is_virtual;
use super::device::Device;

/// A drive is spread over more disks only on servers.
const MOST_DISKS: usize = 32;

/// `VOLUME_DISK_EXTENTS` with room for more than one disk.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Extents {
    count: u32,
    list: [DISK_EXTENT; MOST_DISKS],
}

/// The numbers of the disks under a drive. Nothing if they do not say where the files are, as for a drive that a program
/// has made or that is a file itself.
fn disks_of(root: &Path) -> Option<Vec<u32>> {
    if is_virtual(root) {
        return None;
    }
    let extents: Extents = Device::open(root)?.ask(IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS, &())?;
    let disks: Vec<_> = extents.list.iter().take(extents.count as usize).map(|extent| extent.DiskNumber).collect();
    (!disks.is_empty()).then_some(disks)
}

/// Whether two drives have a disk in common. Nothing if it is not known.
pub fn share_a_disk(one: &Path, other: &Path) -> Option<bool> {
    let (one, other) = (disks_of(one)?, disks_of(other)?);
    Some(one.iter().any(|disk| other.contains(disk)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::drives::system_drive;

    #[test]
    fn the_drive_with_windows_is_never_called_separate() {
        let windows = system_drive();
        assert_ne!(share_a_disk(Path::new(&windows), Path::new(&format!(r"{windows}\"))), Some(false));
    }

    #[test]
    fn a_drive_that_does_not_exist_is_not_called_separate() {
        assert_eq!(share_a_disk(Path::new(&system_drive()), Path::new(r"1:\")), None);
    }
}
