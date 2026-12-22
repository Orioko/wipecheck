use std::ffi::OsStr;
use std::path::Path;
use std::{mem, ptr};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
use windows_sys::Win32::System::IO::DeviceIoControl;

use crate::wide::to_wide;

/// What Windows says about the device under a drive. Nothing on the drive is read, so no rights are needed.
pub struct Device(HANDLE);

impl Device {
    pub fn open(root: &Path) -> Option<Self> {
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
        (device != INVALID_HANDLE_VALUE).then_some(Self(device))
    }

    /// `Answer` has to be the structure of numbers that Windows documents for this code.
    pub fn ask<Question, Answer: Copy + Default>(&self, code: u32, question: &Question) -> Option<Answer> {
        let mut answer = Answer::default();
        let mut returned = 0;
        // SAFETY: both sizes match their structures, which outlive the call, and the device is open.
        let succeeded = unsafe {
            DeviceIoControl(
                self.0,
                code,
                ptr::from_ref(question).cast(),
                mem::size_of::<Question>() as u32,
                ptr::from_mut(&mut answer).cast(),
                mem::size_of::<Answer>() as u32,
                &mut returned,
                ptr::null_mut(),
            )
        };
        (succeeded != 0).then_some(answer)
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        // SAFETY: the device is open, and nothing uses it any more.
        unsafe { CloseHandle(self.0) };
    }
}
