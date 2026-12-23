use std::ffi::CStr;
use std::io;
use std::mem::transmute_copy;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};

/// A part of Windows that some editions do not have, so the program cannot rely on it at the start.
pub struct Library(HMODULE);

impl Library {
    pub fn load(name: &str) -> io::Result<Self> {
        let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
        // SAFETY: the name ends with a zero and outlives the call.
        let module = unsafe { LoadLibraryExW(name.as_ptr(), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
        if module.is_null() { Err(io::Error::last_os_error()) } else { Ok(Self(module)) }
    }

    /// # Safety
    /// `F` has to be the type of the function with this name, and nobody may call it after the library is gone.
    pub unsafe fn find<F: Copy>(&self, name: &CStr) -> io::Result<F> {
        const { assert!(size_of::<F>() == size_of::<usize>()) };
        // SAFETY: the library is loaded, the name ends with a zero, and the caller vouches for the type.
        unsafe {
            let function = GetProcAddress(self.0, name.as_ptr().cast()).ok_or_else(io::Error::last_os_error)?;
            Ok(transmute_copy(&function))
        }
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        // SAFETY: loaded by `load` and freed only here.
        unsafe { FreeLibrary(self.0) };
    }
}
