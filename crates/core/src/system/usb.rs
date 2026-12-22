use std::ffi::OsStr;
use std::path::Path;
use std::{mem, ptr};

use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    BusTypeUsb, CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Ioctl::{
    IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery, STORAGE_DEVICE_DESCRIPTOR, STORAGE_PROPERTY_QUERY,
    StorageDeviceProperty,
};

use crate::wide::to_wide;

/// Windows calls external disks fixed, so the cable is what tells them from the disks inside the PC.
pub fn is_on_usb(root: &Path) -> bool {
    let name = format!(r"\\.\{}", root.to_string_lossy().trim_end_matches('\\'));
    let name = to_wide(OsStr::new(&name));
    // SAFETY: `name` ends with a zero. No access is requested, only the properties of the device.
    let device = unsafe {
        CreateFileW(
            name.as_ptr(),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            ptr::null(),
            OPEN_EXISTING,
            0,
            ptr::null_mut(),
        )
    };
    if device == INVALID_HANDLE_VALUE {
        return false;
    }
    let query = STORAGE_PROPERTY_QUERY {
        PropertyId: StorageDeviceProperty,
        QueryType: PropertyStandardQuery,
        AdditionalParameters: [0],
    };
    let mut descriptor = STORAGE_DEVICE_DESCRIPTOR::default();
    let mut returned = 0;
    // SAFETY: both sizes match their structures, which outlive the call, and `device` is open.
    let succeeded = unsafe {
        let succeeded = DeviceIoControl(
            device,
            IOCTL_STORAGE_QUERY_PROPERTY,
            ptr::from_ref(&query).cast(),
            mem::size_of_val(&query) as u32,
            ptr::from_mut(&mut descriptor).cast(),
            mem::size_of_val(&descriptor) as u32,
            &mut returned,
            ptr::null_mut(),
        );
        CloseHandle(device);
        succeeded
    };
    succeeded != 0 && descriptor.BusType == BusTypeUsb
}
