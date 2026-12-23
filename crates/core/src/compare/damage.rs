use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::own::SavedPlace;
use crate::files::paths::path_key;

/// What checks have found damaged or gone in the copies: files, or whole folders if nothing in them can be used. A
/// comparison does not read the copies, so it cannot see this by itself.
#[derive(Clone, Debug, Default)]
pub struct Damage(BTreeSet<String>);

impl Damage {
    /// `copies` are those that were read. After a check that was stopped what was known before still counts.
    pub(super) fn update<'a>(
        &mut self,
        copies: &[PathBuf],
        found: impl Iterator<Item = &'a Path>,
        is_whole_check: bool,
    ) {
        let read: Vec<_> = copies.iter().filter(|_| is_whole_check).map(|copy| path_key(copy) + r"\").collect();
        self.0.retain(|path| !read.iter().any(|copy| format!(r"{path}\").starts_with(copy)));
        self.0.extend(found.map(path_key));
    }

    /// Whether the place, something in it or a folder around it is damaged.
    fn touches(&self, place: &Path) -> bool {
        let start = path_key(place) + r"\";
        let is_inside = |path: &String| path.starts_with(&start);
        place.ancestors().any(|path| self.0.contains(&path_key(path)))
            || self.0.range(start.clone()..).next().is_some_and(is_inside)
    }

    /// Items that the copies do not have any more as they were written.
    pub(super) fn list_items(&self, places: &[SavedPlace]) -> Vec<String> {
        let damaged = places.iter().filter(|place| place.paths.iter().any(|path| self.touches(path)));
        damaged.map(|place| place.id.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stopped_check_does_not_repair_anything() {
        let copies = [PathBuf::from(r"D:\copy\1")];
        let place = |id: &str, path: &str| SavedPlace { id: id.into(), paths: vec![path.into()], listed: None };
        let places = [
            place("docs", r"D:\copy\1\files\docs"),
            place("more docs", r"D:\copy\1\files\docs 2"),
            place("notes", r"D:\copy\10\notes\n"),
        ];
        let mut damage = Damage::default();
        let found = [r"D:\copy\1\files\Docs\a.txt", r"D:\copy\10"].map(Path::new);
        damage.update(&copies, found.into_iter(), true);
        assert_eq!(damage.list_items(&places), ["docs", "notes"]);
        damage.update(&copies, [].into_iter(), false);
        assert_eq!(damage.list_items(&places), ["docs", "notes"]);
        damage.update(&copies, [].into_iter(), true);
        assert_eq!(damage.list_items(&places), ["notes"], "the other copy was not read");
    }
}
