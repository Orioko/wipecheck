//! The Wi-Fi networks that Windows knows, as `netsh wlan` shows them.

use std::ffi::c_void;
use std::io;
use std::ptr::{null, null_mut};
use std::slice;

use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, HANDLE};
use windows_sys::Win32::NetworkManagement::WiFi::{
    WLAN_INTERFACE_INFO, WLAN_INTERFACE_INFO_LIST, WLAN_PROFILE_GET_PLAINTEXT_KEY, WLAN_PROFILE_GROUP_POLICY,
    WLAN_PROFILE_INFO, WLAN_PROFILE_INFO_LIST, WLAN_PROFILE_USER,
};
use windows_sys::core::{BOOL, GUID, PCWSTR, PWSTR};

use crate::library::Library;

/// Since Windows Vista.
const VERSION: u32 = 2;

type Open = unsafe extern "system" fn(u32, *const c_void, *mut u32, *mut HANDLE) -> u32;
type Close = unsafe extern "system" fn(HANDLE, *const c_void) -> u32;
type Free = unsafe extern "system" fn(*const c_void);
type ListAdapters = unsafe extern "system" fn(HANDLE, *const c_void, *mut *mut WLAN_INTERFACE_INFO_LIST) -> u32;
type ListProfiles =
    unsafe extern "system" fn(HANDLE, *const GUID, *const c_void, *mut *mut WLAN_PROFILE_INFO_LIST) -> u32;
type GetProfile =
    unsafe extern "system" fn(HANDLE, *const GUID, PCWSTR, *const c_void, *mut PWSTR, *mut u32, *mut u32) -> u32;
type SetProfile =
    unsafe extern "system" fn(HANDLE, *const GUID, u32, PCWSTR, PCWSTR, BOOL, *const c_void, *mut u32) -> u32;

struct Functions {
    close: Close,
    free: Free,
    list_adapters: ListAdapters,
    list_profiles: ListProfiles,
    get_profile: GetProfile,
    set_profile: SetProfile,
    /// The functions are gone together with it.
    _library: Library,
}

pub struct Wlan {
    functions: Functions,
    handle: HANDLE,
}

/// A list or a text that Windows has made and wants back.
struct Owned<'a, T> {
    pointer: *mut T,
    functions: &'a Functions,
}

impl<T> Drop for Owned<'_, T> {
    fn drop(&mut self) {
        // SAFETY: the pointer came from Windows and is freed only here.
        unsafe { (self.functions.free)(self.pointer.cast()) };
    }
}

fn check(code: u32) -> io::Result<()> {
    if code == 0 { Ok(()) } else { Err(io::Error::from_raw_os_error(code.cast_signed())) }
}

fn to_wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn from_wide(text: &[u16]) -> String {
    String::from_utf16_lossy(text.split(|unit| *unit == 0).next().unwrap_or_default())
}

impl Wlan {
    pub fn open() -> io::Result<Self> {
        let library = Library::load("wlanapi.dll")?;
        // SAFETY: these are the types that Windows gives for these names.
        let (open, functions) = unsafe {
            let open: Open = library.find(c"WlanOpenHandle")?;
            let functions = Functions {
                close: library.find(c"WlanCloseHandle")?,
                free: library.find(c"WlanFreeMemory")?,
                list_adapters: library.find(c"WlanEnumInterfaces")?,
                list_profiles: library.find(c"WlanGetProfileList")?,
                get_profile: library.find(c"WlanGetProfile")?,
                set_profile: library.find(c"WlanSetProfile")?,
                _library: library,
            };
            (open, functions)
        };
        let (mut version, mut handle) = (0, null_mut());
        // SAFETY: both pointers outlive the call.
        check(unsafe { open(VERSION, null(), &mut version, &mut handle) })?;
        Ok(Self { functions, handle })
    }

    pub fn adapters(&self) -> io::Result<Vec<GUID>> {
        let mut list = null_mut();
        // SAFETY: the list that Windows returns has as many entries as it says.
        unsafe {
            check((self.functions.list_adapters)(self.handle, null(), &mut list))?;
            let list = Owned { pointer: list, functions: &self.functions };
            let count = (*list.pointer).dwNumberOfItems as usize;
            let first: *const WLAN_INTERFACE_INFO = (&raw const (*list.pointer).InterfaceInfo).cast();
            Ok(slice::from_raw_parts(first, count).iter().map(|entry| entry.InterfaceGuid).collect())
        }
    }

    /// Without those that the administrator of a company has set.
    pub fn names(&self, adapter: &GUID) -> io::Result<Vec<String>> {
        let mut list = null_mut();
        // SAFETY: the list that Windows returns has as many entries as it says.
        unsafe {
            check((self.functions.list_profiles)(self.handle, adapter, null(), &mut list))?;
            let list = Owned { pointer: list, functions: &self.functions };
            let count = (*list.pointer).dwNumberOfItems as usize;
            let first: *const WLAN_PROFILE_INFO = (&raw const (*list.pointer).ProfileInfo).cast();
            let own = slice::from_raw_parts(first, count)
                .iter()
                .filter(|entry| entry.dwFlags & WLAN_PROFILE_GROUP_POLICY == 0);
            Ok(own.map(|entry| from_wide(&entry.strProfileName)).collect())
        }
    }

    /// The settings of a network together with its password.
    pub fn read(&self, adapter: &GUID, name: &str) -> io::Result<String> {
        let name = to_wide(name);
        let (mut text, mut flags, mut access) = (null_mut(), WLAN_PROFILE_GET_PLAINTEXT_KEY, 0);
        // SAFETY: the name ends with a zero, and so does the text that Windows returns.
        unsafe {
            let get = self.functions.get_profile;
            check(get(self.handle, adapter, name.as_ptr(), null(), &mut text, &mut flags, &mut access))?;
            let text = Owned { pointer: text, functions: &self.functions };
            let length = (0..).take_while(|index| *text.pointer.add(*index) != 0).count();
            Ok(String::from_utf16_lossy(slice::from_raw_parts(text.pointer, length)))
        }
    }

    /// For all users if Windows allows it, as when the user connects by hand.
    pub fn add(&self, adapter: &GUID, settings: &str, replaces: bool) -> io::Result<()> {
        let settings = to_wide(settings);
        let add = |flags| {
            let mut reason = 0;
            // SAFETY: the text ends with a zero and outlives the call.
            unsafe {
                let set = self.functions.set_profile;
                set(self.handle, adapter, flags, settings.as_ptr(), null(), replaces.into(), null(), &mut reason)
            }
        };
        match add(0) {
            ERROR_ACCESS_DENIED => check(add(WLAN_PROFILE_USER)),
            code => check(code),
        }
    }
}

impl Drop for Wlan {
    fn drop(&mut self) {
        // SAFETY: opened by `open` and closed only here.
        unsafe { (self.functions.close)(self.handle, null()) };
    }
}
