use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Component, Path, PathBuf, Prefix};

pub fn to_wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain([0]).collect()
}

/// Without the `\\?\` prefix Windows rejects long paths and drops trailing dots and spaces from names.
pub fn to_verbatim(path: &Path) -> PathBuf {
    let Some(Component::Prefix(prefix)) = path.components().next() else { return path.to_owned() };
    let (start, rest) = match prefix.kind() {
        Prefix::Disk(_) => (r"\\?\", path.as_os_str().to_owned()),
        Prefix::UNC(..) => {
            let share: Vec<u16> = path.as_os_str().encode_wide().skip(2).collect();
            (r"\\?\UNC\", OsString::from_wide(&share))
        }
        _ => return path.to_owned(),
    };
    let mut verbatim = OsString::from(start);
    verbatim.push(rest);
    verbatim.into()
}

pub fn to_wide_path(path: &Path) -> Vec<u16> {
    to_wide(to_verbatim(path).as_os_str())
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
