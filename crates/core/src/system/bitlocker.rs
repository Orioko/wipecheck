use std::path::{Path, PathBuf};
use std::thread;

use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Shell::PropertiesSystem::PSGetPropertyKeyFromName;
use windows::Win32::UI::Shell::{IShellItem2, SHCreateItemFromParsingName};
use windows::core::{HSTRING, Result, w};

/// Windows does not document the numbers. These two mean that a drive opens without a key, and every other number is
/// taken for encryption, because a needless warning costs less than a drive that never opens again.
const NOT_ENCRYPTED: [i32; 2] = [0, 2];

/// Explorer shows the same value, and unlike `manage-bde` it needs no administrator rights.
fn read_protection(root: &Path) -> Result<i32> {
    let mut property = PROPERTYKEY::default();
    // SAFETY: all pointers outlive the calls, and COM is ready on this thread.
    unsafe {
        PSGetPropertyKeyFromName(w!("System.Volume.BitLockerProtection"), &mut property)?;
        let drive: IShellItem2 = SHCreateItemFromParsingName(&HSTRING::from(root.as_os_str()), None)?;
        drive.GetInt32(&property)
    }
}

fn is_encrypted(root: &Path) -> bool {
    read_protection(root).is_ok_and(|protection| !NOT_ENCRYPTED.contains(&protection))
}

fn keep_encrypted(roots: Vec<PathBuf>) -> Vec<PathBuf> {
    // SAFETY: every successful start of COM is paired with an end on the same thread.
    let started = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let encrypted = roots.into_iter().filter(|root| is_encrypted(root)).collect();
    if started.is_ok() {
        unsafe { CoUninitialize() };
    }
    encrypted
}

/// The shell wants a thread with its own settings, so it does not get one of the callers.
pub fn encrypted_drives(roots: Vec<PathBuf>) -> Vec<PathBuf> {
    thread::spawn(move || keep_encrypted(roots)).join().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::drives::system_drive;

    #[test]
    fn windows_tells_whether_a_drive_is_encrypted() {
        let root = PathBuf::from(format!(r"{}\", system_drive()));
        let answer = thread::spawn(move || {
            unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.unwrap();
            let answer = read_protection(&root);
            unsafe { CoUninitialize() };
            answer
        });
        assert!(answer.join().unwrap().is_ok(), "Windows has renamed the property");
    }
}
