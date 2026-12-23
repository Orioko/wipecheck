//! What Windows knows about the files of a cloud. The program of the cloud marks a file after the upload. The mark can
//! outlive a change, so Windows also counts the bytes that were written since then.

use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io;
use std::mem;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::ptr;
use std::sync::LazyLock;

use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::Storage::CloudFilters::{
    CF_IN_SYNC_STATE_IN_SYNC, CF_PLACEHOLDER_INFO_CLASS, CF_PLACEHOLDER_INFO_STANDARD, CF_PLACEHOLDER_STANDARD_INFO,
    CF_SYNC_ROOT_BASIC_INFO, CF_SYNC_ROOT_INFO_BASIC, CF_SYNC_ROOT_INFO_CLASS,
};
use windows_sys::Win32::Storage::FileSystem::FILE_READ_ATTRIBUTES;
use windows_sys::core::{HRESULT, PCWSTR};

use crate::library::Library;
use crate::wide::{to_verbatim, to_wide};

type GetPlaceholderInfo =
    unsafe extern "system" fn(HANDLE, CF_PLACEHOLDER_INFO_CLASS, *mut c_void, u32, *mut u32) -> HRESULT;
type GetSyncRootInfo =
    unsafe extern "system" fn(PCWSTR, CF_SYNC_ROOT_INFO_CLASS, *mut c_void, u32, *mut u32) -> HRESULT;

/// The name that a cloud gives to a file follows the fixed part, and it has up to 4 KB.
const INFO_WORDS: usize = (size_of::<CF_PLACEHOLDER_STANDARD_INFO>() + 4096) / size_of::<u64>();

struct Functions {
    placeholder: GetPlaceholderInfo,
    sync_root: GetSyncRootInfo,
}

impl Functions {
    fn load() -> io::Result<Self> {
        let library = Library::load("cldapi.dll")?;
        // SAFETY: the types are those of the documentation, and the library stays loaded.
        let functions = unsafe {
            Self {
                placeholder: library.find(c"CfGetPlaceholderInfo")?,
                sync_root: library.find(c"CfGetSyncRootInfoByPath")?,
            }
        };
        mem::forget(library);
        Ok(functions)
    }
}

/// Older editions of Windows 10 have no such marks.
static FUNCTIONS: LazyLock<Option<Functions>> = LazyLock::new(|| Functions::load().ok());

/// The program of the cloud has told Windows about this folder.
pub fn is_marked_folder(folder: &Path) -> bool {
    let Some(functions) = &*FUNCTIONS else { return false };
    let path = to_wide(folder.as_os_str());
    let mut info = CF_SYNC_ROOT_BASIC_INFO::default();
    // SAFETY: the path ends with a zero, and the size is that of `info`.
    let result = unsafe {
        (functions.sync_root)(
            path.as_ptr(),
            CF_SYNC_ROOT_INFO_BASIC,
            ptr::from_mut(&mut info).cast(),
            size_of::<CF_SYNC_ROOT_BASIC_INFO>() as u32,
            ptr::null_mut(),
        )
    };
    result >= 0
}

fn is_up_to_date(file: &File, functions: &Functions) -> bool {
    let mut info = [0_u64; INFO_WORDS];
    // SAFETY: the handle is open, and the size is that of `info`.
    let result = unsafe {
        (functions.placeholder)(
            file.as_raw_handle(),
            CF_PLACEHOLDER_INFO_STANDARD,
            info.as_mut_ptr().cast(),
            size_of_val(&info) as u32,
            ptr::null_mut(),
        )
    };
    if result < 0 {
        return false;
    }
    // SAFETY: the call has filled in the fixed part, and an array of `u64` is aligned for it.
    let info = unsafe { &*info.as_ptr().cast::<CF_PLACEHOLDER_STANDARD_INFO>() };
    /* A new name waits too, but what has no content here has it in the cloud. */
    let is_sent = info.InSyncState == CF_IN_SYNC_STATE_IN_SYNC || info.OnDiskDataSize == 0;
    is_sent && info.ModifiedDataSize == 0
}

/// Whatever is not certain counts as not uploaded.
pub fn is_uploaded(file: &Path) -> bool {
    let Some(functions) = &*FUNCTIONS else { return false };
    let file = OpenOptions::new().access_mode(FILE_READ_ATTRIBUTES).open(to_verbatim(file));
    file.is_ok_and(|file| is_up_to_date(&file, functions))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;

    use windows_sys::Win32::Storage::CloudFilters::{
        CF_CONVERT_FLAG_DEHYDRATE, CF_CONVERT_FLAG_MARK_IN_SYNC, CF_CONVERT_FLAGS, CF_HYDRATION_POLICY,
        CF_HYDRATION_POLICY_FULL, CF_IN_SYNC_STATE, CF_IN_SYNC_STATE_NOT_IN_SYNC, CF_POPULATION_POLICY,
        CF_POPULATION_POLICY_ALWAYS_FULL, CF_REGISTER_FLAG_NONE, CF_SET_IN_SYNC_FLAG_NONE, CF_SYNC_POLICIES,
        CF_SYNC_REGISTRATION, CfConvertToPlaceholder, CfRegisterSyncRoot, CfSetInSyncState, CfUnregisterSyncRoot,
    };
    use windows_sys::Win32::Storage::FileSystem::FILE_WRITE_ATTRIBUTES;

    use super::*;

    /// A cloud without a program behind it.
    struct TestCloud {
        folder: tempfile::TempDir,
    }

    impl TestCloud {
        fn create() -> Self {
            let folder = tempfile::tempdir().unwrap();
            let path = to_wide(folder.path().as_os_str());
            let (name, version) = (to_wide("Wipecheck test".as_ref()), to_wide("1".as_ref()));
            let registration = CF_SYNC_REGISTRATION {
                StructSize: size_of::<CF_SYNC_REGISTRATION>() as u32,
                ProviderName: name.as_ptr(),
                ProviderVersion: version.as_ptr(),
                ..Default::default()
            };
            let policies = CF_SYNC_POLICIES {
                StructSize: size_of::<CF_SYNC_POLICIES>() as u32,
                Hydration: CF_HYDRATION_POLICY { Primary: CF_HYDRATION_POLICY_FULL, Modifier: 0 },
                Population: CF_POPULATION_POLICY { Primary: CF_POPULATION_POLICY_ALWAYS_FULL, Modifier: 0 },
                ..Default::default()
            };
            // SAFETY: all texts end with a zero and outlive the call.
            let result = unsafe { CfRegisterSyncRoot(path.as_ptr(), &registration, &policies, CF_REGISTER_FLAG_NONE) };
            assert!(result >= 0, "{result:#x}");
            Self { folder }
        }

        fn open(&self, name: &str) -> File {
            OpenOptions::new().read(true).write(true).open(self.folder.path().join(name)).unwrap()
        }

        fn upload(&self, name: &str, flags: CF_CONVERT_FLAGS) {
            let file = self.open(name);
            let id = *b"id";
            // SAFETY: the handle is open, and the size is that of `id`.
            let result = unsafe {
                CfConvertToPlaceholder(
                    file.as_raw_handle(),
                    id.as_ptr().cast(),
                    id.len() as u32,
                    CF_CONVERT_FLAG_MARK_IN_SYNC | flags,
                    ptr::null_mut(),
                    ptr::null_mut(),
                )
            };
            assert!(result >= 0, "{result:#x}");
        }

        fn mark(&self, name: &str, state: CF_IN_SYNC_STATE) {
            let path = self.folder.path().join(name);
            let file = OpenOptions::new().access_mode(FILE_WRITE_ATTRIBUTES).open(path).unwrap();
            // SAFETY: the handle is open.
            let result =
                unsafe { CfSetInSyncState(file.as_raw_handle(), state, CF_SET_IN_SYNC_FLAG_NONE, ptr::null_mut()) };
            assert!(result >= 0, "{result:#x}");
        }
    }

    impl Drop for TestCloud {
        fn drop(&mut self) {
            let path = to_wide(self.folder.path().as_os_str());
            // SAFETY: the path ends with a zero.
            unsafe { CfUnregisterSyncRoot(path.as_ptr()) };
        }
    }

    #[test]
    fn a_file_counts_as_uploaded_until_it_changes() {
        let cloud = TestCloud::create();
        let path = |name: &str| cloud.folder.path().join(name);
        let names = ["new", "sent", "longer", "overwritten", "replaced"];
        for name in names {
            fs::write(path(name), "text").unwrap();
        }
        for name in &names[1..] {
            cloud.upload(name, 0);
        }
        assert!(is_marked_folder(cloud.folder.path()));
        assert_eq!(names.map(|name| is_uploaded(&path(name))), [false, true, true, true, true]);

        OpenOptions::new().append(true).open(path("longer")).unwrap().write_all(b" and more").unwrap();
        OpenOptions::new().write(true).open(path("overwritten")).unwrap().write_all(b"TEXT").unwrap();
        fs::write(path("draft"), "TEXT").unwrap();
        fs::rename(path("draft"), path("replaced")).unwrap();
        assert_eq!(names.map(|name| is_uploaded(&path(name))), [false, true, false, false, false]);

        cloud.mark("longer", CF_IN_SYNC_STATE_IN_SYNC);
        assert!(is_uploaded(&path("longer")));
    }

    #[test]
    fn a_file_without_content_on_the_pc_is_in_the_cloud() {
        let cloud = TestCloud::create();
        let path = |name: &str| cloud.folder.path().join(name);
        for name in ["away", "here"] {
            fs::write(path(name), "text".repeat(10_000)).unwrap();
        }
        cloud.upload("away", CF_CONVERT_FLAG_DEHYDRATE);
        cloud.upload("here", 0);
        for name in ["away", "here"] {
            cloud.mark(name, CF_IN_SYNC_STATE_NOT_IN_SYNC);
        }
        assert_eq!(["away", "here"].map(|name| is_uploaded(&path(name))), [true, false]);
    }

    #[test]
    fn an_ordinary_folder_has_no_marks() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("a.txt");
        fs::write(&file, "text").unwrap();
        assert!(!is_marked_folder(folder.path()));
        assert!(!is_uploaded(&file));
        assert!(!is_uploaded(&folder.path().join("missing.txt")));
    }
}
