use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::OsStrExt;
use std::path::{Component, Path, Prefix};

pub fn to_wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain([0]).collect()
}

/// Without the `\\?\` prefix Windows rejects long paths and drops trailing dots and spaces from names.
pub fn to_wide_path(path: &Path) -> Vec<u16> {
    let Some(Component::Prefix(prefix)) = path.components().next() else { return to_wide(path.as_os_str()) };
    match prefix.kind() {
        Prefix::Disk(_) => {
            let mut verbatim = OsString::from(r"\\?\");
            verbatim.push(path);
            to_wide(&verbatim)
        }
        Prefix::UNC(..) => {
            let share: Vec<u16> = path.as_os_str().encode_wide().skip(2).collect();
            OsStr::new(r"\\?\UNC\").encode_wide().chain(share).chain([0]).collect()
        }
        _ => to_wide(path.as_os_str()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verbatim(path: &str) -> String {
        let wide = to_wide_path(Path::new(path));
        String::from_utf16(wide.strip_suffix(&[0]).unwrap()).unwrap()
    }

    #[test]
    fn paths_get_the_long_form() {
        assert_eq!(verbatim(r"D:\notes\a."), r"\\?\D:\notes\a.");
        assert_eq!(verbatim(r"\\nas\share\a"), r"\\?\UNC\nas\share\a");
        assert_eq!(verbatim(r"\\?\D:\notes"), r"\\?\D:\notes");
    }
}
