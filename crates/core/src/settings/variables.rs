//! The environment variables of the user.

use std::ptr;

use windows_sys::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
};
use windows_sys::w;

use super::source::Homes;

const TIMEOUT_MS: u32 = 1_000;

/// Whether the folder ends here and is not only the start of a longer name.
fn is_end(rest: &str) -> bool {
    rest.is_empty() || rest.starts_with(['\\', '/', ';', '"'])
}

/// Replaces the folder of the user wherever it stands in the text.
pub fn move_home(text: &str, homes: &Homes) -> String {
    if homes.old.is_empty() || homes.old.eq_ignore_ascii_case(&homes.new) {
        return text.to_owned();
    }
    let mut moved = String::new();
    let mut rest = text;
    while let Some(next) = rest.chars().next() {
        let found = rest.split_at_checked(homes.old.len());
        match found.filter(|(start, end)| start.eq_ignore_ascii_case(&homes.old) && is_end(end)) {
            Some((_, end)) => {
                moved.push_str(&homes.new);
                rest = end;
            }
            None => {
                moved.push(next);
                rest = &rest[next.len_utf8()..];
            }
        }
    }
    moved
}

/// Adds the folders that are missing to the end, so none of them comes before those that are there.
pub fn add_folders(known: &str, saved: &str) -> String {
    let key = |folder: &str| folder.trim().trim_end_matches('\\').to_lowercase();
    let mut folders: Vec<_> = known.split(';').filter(|folder| !folder.trim().is_empty()).collect();
    let count = folders.len();
    for folder in saved.split(';').filter(|folder| !folder.trim().is_empty()) {
        if !folders.iter().any(|there| key(there) == key(folder)) {
            folders.push(folder);
        }
    }
    if folders.len() == count { known.to_owned() } else { folders.join(";") }
}

/// Programs that start from now on get the new variables without another sign-in.
pub fn tell_programs() {
    // SAFETY: the text is static, and nobody has to answer.
    unsafe {
        let name = w!("Environment") as isize;
        SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, name, SMTO_ABORTIFHUNG, TIMEOUT_MS, ptr::null_mut());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_of_the_user_move_with_the_name() {
        let homes = Homes { old: r"C:\Users\sam".into(), new: r"C:\Users\samuel".into() };
        let moved = move_home(r"c:\users\SAM\go;C:\Users\samantha;D:\й;C:\Users\sam", &homes);
        assert_eq!(moved, r"C:\Users\samuel\go;C:\Users\samantha;D:\й;C:\Users\samuel");
        assert_eq!(move_home("a", &Homes { old: String::new(), new: "b".into() }), "a");
    }

    #[test]
    fn the_list_of_folders_only_grows_at_its_end() {
        assert_eq!(add_folders(r"C:\a;C:\b\;", r"c:\B;C:\c;;C:\A\"), r"C:\a;C:\b\;C:\c");
        assert_eq!(add_folders(r"C:\a;", r"C:\a"), r"C:\a;");
    }
}
