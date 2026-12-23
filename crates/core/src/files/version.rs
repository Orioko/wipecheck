//! The version that Windows shows in the properties of a program.

use std::ffi::c_void;
use std::io;
use std::path::Path;
use std::ptr::null_mut;

use windows_sys::Win32::Storage::FileSystem::VS_FIXEDFILEINFO;
use windows_sys::core::{BOOL, PCWSTR, w};

use crate::library::Library;
use crate::wide::to_wide_path;

type GetSize = unsafe extern "system" fn(PCWSTR, *mut u32) -> u32;
type GetInfo = unsafe extern "system" fn(PCWSTR, u32, u32, *mut c_void) -> BOOL;
type FindValue = unsafe extern "system" fn(*const c_void, PCWSTR, *mut *mut c_void, *mut u32) -> BOOL;

/// Can be compared with another one. Nothing if the file has none.
pub fn version_of(file: &Path) -> io::Result<Option<u64>> {
    /* Loaded from the folder of Windows, because a copy of the program can lie next to files of a stranger. */
    let library = Library::load("version.dll")?;
    let path = to_wide_path(file);
    // SAFETY: these are the types that Windows gives for these names, every pointer outlives its call, and the value
    // points into `info`.
    unsafe {
        let get_size: GetSize = library.find(c"GetFileVersionInfoSizeW")?;
        let get_info: GetInfo = library.find(c"GetFileVersionInfoW")?;
        let find_value: FindValue = library.find(c"VerQueryValueW")?;
        let size = get_size(path.as_ptr(), null_mut());
        let mut info = vec![0_u32; (size as usize).div_ceil(size_of::<u32>())];
        let (mut value, mut length) = (null_mut(), 0);
        let is_found = size > 0
            && get_info(path.as_ptr(), 0, size, info.as_mut_ptr().cast()) != 0
            && find_value(info.as_ptr().cast(), w!("\\"), &mut value, &mut length) != 0
            && length as usize >= size_of::<VS_FIXEDFILEINFO>();
        let to_number =
            |info: VS_FIXEDFILEINFO| u64::from(info.dwFileVersionMS) << 32 | u64::from(info.dwFileVersionLS);
        Ok(is_found.then(|| to_number(value.cast::<VS_FIXEDFILEINFO>().read_unaligned())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_have_a_version_and_other_files_none() {
        let windows = std::env::var("SystemRoot").unwrap();
        let version = version_of(&Path::new(&windows).join(r"System32\notepad.exe")).unwrap().unwrap();
        assert!(version >> 48 >= 6, "{version:x}");
        assert_eq!(version_of(Path::new(file!())).unwrap(), None);
    }
}
