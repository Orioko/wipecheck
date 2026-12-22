use std::path::{Component, Path, PathBuf, Prefix};

use crate::system::NamedPath;

/// Windows paths are compared without letter case and without a trailing separator.
pub fn path_key(path: &Path) -> String {
    path.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_lowercase()
}

/// The drive of a path such as `D:\notes`. Other paths have none.
pub fn drive_of(path: &Path) -> Option<String> {
    let mut parts = path.components();
    let Some(Component::Prefix(prefix)) = parts.next() else { return None };
    let (Prefix::Disk(letter) | Prefix::VerbatimDisk(letter), Some(Component::RootDir)) = (prefix.kind(), parts.next())
    else {
        return None;
    };
    Some(format!("{}:", char::from(letter).to_ascii_uppercase()))
}

pub fn is_same_path(left: &Path, right: &Path) -> bool {
    path_key(left) == path_key(right)
}

pub fn is_inside(target: &Path, parent: &Path) -> bool {
    path_key(target).strip_prefix(&path_key(parent)).is_some_and(|rest| rest.starts_with('\\'))
}

pub fn is_same_or_inside(target: &Path, parent: &Path) -> bool {
    is_same_path(target, parent) || is_inside(target, parent)
}

pub fn find_cloud<'a>(target: &Path, cloud_roots: &'a [NamedPath]) -> Option<&'a str> {
    cloud_roots.iter().find(|root| is_same_or_inside(target, &root.path)).map(|root| root.name.as_str())
}

pub fn nearest_parent<'a>(target: &Path, parents: impl Iterator<Item = &'a PathBuf>) -> Option<&'a PathBuf> {
    parents.filter(|parent| is_inside(target, parent)).max_by_key(|parent| parent.as_os_str().len())
}

pub fn base_name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_respect_folder_boundaries_and_letter_case() {
        assert!(is_inside(Path::new(r"C:\Users\me\docs"), Path::new(r"c:\users\ME")));
        assert!(!is_inside(Path::new(r"C:\Users\me2"), Path::new(r"C:\Users\me")));
        assert!(is_inside(Path::new(r"G:\file"), Path::new(r"G:\")));
        assert!(is_same_path(Path::new(r"D:\Архив\"), Path::new(r"d:\архив")));
    }

    #[test]
    fn the_closest_parent_wins() {
        let parents = [PathBuf::from(r"C:\a"), PathBuf::from(r"C:\a\b"), PathBuf::from(r"C:\x")];
        assert_eq!(nearest_parent(Path::new(r"C:\a\b\c"), parents.iter()), Some(&parents[1]));
        assert_eq!(nearest_parent(Path::new(r"D:\a"), parents.iter()), None);
    }

    #[test]
    fn a_cloud_root_covers_what_is_inside() {
        let roots = [NamedPath::new("OneDrive", r"C:\OneDrive")];
        assert_eq!(find_cloud(Path::new(r"C:\OneDrive\a"), &roots), Some("OneDrive"));
        assert_eq!(find_cloud(Path::new(r"C:\OneDrive2"), &roots), None);
    }
}
