use std::path::Path;

use windows_sys::Win32::Storage::FileSystem::{
    BusTypeFileBackedVirtual, BusTypeSpaces, BusTypeUsb, BusTypeVirtual, STORAGE_BUS_TYPE,
};
use windows_sys::Win32::System::Ioctl::{
    IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery, STORAGE_DEVICE_DESCRIPTOR, STORAGE_PROPERTY_QUERY,
    StorageDeviceProperty,
};

use super::device::Device;

/// How a disk is connected.
fn bus_of(root: &Path) -> Option<STORAGE_BUS_TYPE> {
    let query = STORAGE_PROPERTY_QUERY {
        PropertyId: StorageDeviceProperty,
        QueryType: PropertyStandardQuery,
        AdditionalParameters: [0],
    };
    let descriptor: Option<STORAGE_DEVICE_DESCRIPTOR> =
        Device::open(root).and_then(|device| device.ask(IOCTL_STORAGE_QUERY_PROPERTY, &query));
    descriptor.map(|descriptor| descriptor.BusType)
}

/// Windows calls external disks fixed, so the cable is what tells them from the disks inside the PC.
pub fn is_on_usb(root: &Path) -> bool {
    bus_of(root) == Some(BusTypeUsb)
}

/// The disk is a file on another disk, or it is made of several disks.
pub fn is_virtual(root: &Path) -> bool {
    bus_of(root).is_some_and(|bus| [BusTypeFileBackedVirtual, BusTypeSpaces, BusTypeVirtual].contains(&bus))
}
