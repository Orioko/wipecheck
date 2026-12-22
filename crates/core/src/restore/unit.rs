use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::files::paths::is_same_path;
use crate::files::skipped::is_made_by_windows;

/// SQLite keeps the newest changes in files next to the database, and with a file of another database it is broken.
const COMPANIONS: [&str; 3] = ["-wal", INDEX, "-journal"];
/// SQLite makes this one again from the others, so it says nothing about a difference.
const INDEX: &str = "-shm";

/// Files and folders that are of use only together, so they are put back together or not at all.
pub struct Unit {
    /// What is in the copy and where it goes.
    pub parts: Vec<(PathBuf, PathBuf)>,
    /// What is already there.
    pub existing: Vec<PathBuf>,
}

/// Names in one folder, compared as Windows does it.
pub struct Names(HashSet<String>);

impl Names {
    pub fn new(names: impl Iterator<Item = OsString>) -> Self {
        Self(names.map(|name| name.to_string_lossy().to_lowercase()).collect())
    }

    fn has(&self, name: &str) -> bool {
        self.0.contains(&name.to_lowercase())
    }
}

fn is_companion(name: &str, saved: &Names) -> bool {
    COMPANIONS.iter().any(|ending| name.strip_suffix(ending).is_some_and(|main| saved.has(main)))
}

/// The file is no database with changes next to it, and no such changes itself. `is_there` looks for other files.
pub fn stands_alone(file: &Path, is_there: impl Fn(&Path) -> bool) -> bool {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let has = |ending: &str| is_there(&file.with_file_name(format!("{name}{ending}")));
    COMPANIONS.iter().all(|ending| !name.ends_with(ending) && !has(ending))
}

impl Unit {
    /// A single file or a whole folder.
    pub fn single(source: &Path, target: &Path) -> Self {
        let existing = target.exists().then(|| target.to_owned());
        Self { parts: vec![(source.to_owned(), target.to_owned())], existing: existing.into_iter().collect() }
    }

    /// Joins the files of one folder into units. `locate` finds a file of the copy by its name on the PC.
    pub fn of_files(
        target: &Path,
        files: Vec<OsString>,
        present: &Names,
        locate: impl Fn(&OsStr) -> PathBuf,
    ) -> Vec<Self> {
        let saved = Names::new(files.iter().cloned());
        let to_unit = |name: OsString| {
            let text = name.to_string_lossy().into_owned();
            if is_companion(&text, &saved) {
                return None;
            }
            let with_companions = || COMPANIONS.iter().map(|ending| format!("{text}{ending}"));
            let saved_companions = with_companions().filter(|name| saved.has(name)).map(OsString::from);
            let parts = [name.clone()].into_iter().chain(saved_companions);
            let existing = [text.clone()].into_iter().chain(with_companions()).filter(|name| present.has(name));
            Some(Self {
                parts: parts.map(|name| (locate(&name), target.join(&name))).collect(),
                existing: existing.map(|name| target.join(name)).collect(),
            })
        };
        files.into_iter().filter_map(to_unit).collect()
    }

    /// The files that have to be the same. Nothing if the PC does not have the same set of them.
    pub fn pairs(&self) -> Option<Vec<&(PathBuf, PathBuf)>> {
        let matters = |path: &Path| !path.to_string_lossy().ends_with(INDEX) || path == self.target();
        let pairs: Vec<_> = self.parts.iter().filter(|(_, target)| matters(target)).collect();
        let there: Vec<_> = self.existing.iter().filter(|path| matters(path)).collect();
        let has = |target: &Path| there.iter().any(|path| is_same_path(path, target));
        (pairs.len() == there.len() && pairs.iter().all(|(_, target)| has(target))).then_some(pairs)
    }

    /// What the user already has: the file itself, or what is left around it.
    pub fn found(&self) -> &Path {
        let itself = self.existing.iter().find(|path| is_same_path(path, self.target()));
        itself.or(self.existing.first()).map_or(self.target(), PathBuf::as_path)
    }

    /// The path that stands for the whole unit.
    pub fn target(&self) -> &Path {
        &self.parts[0].1
    }

    /// Windows has already put its own file there, and nobody misses the old one.
    pub fn is_made_by_windows(&self) -> bool {
        self.target().file_name().is_some_and(|name| is_made_by_windows(&name.to_string_lossy()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn units(files: &[&str], present: &[&str]) -> Vec<(usize, usize)> {
        let present = Names::new(present.iter().map(OsString::from));
        let files = files.iter().map(OsString::from).collect();
        let units = Unit::of_files(Path::new("pc"), files, &present, |name| Path::new("copy").join(name));
        units.iter().map(|unit| (unit.parts.len(), unit.existing.len())).collect()
    }

    #[test]
    fn a_database_keeps_its_companions() {
        assert_eq!(units(&["notes.db", "notes.db-wal", "NOTES.db-shm", "readme.md"], &[]), [(3, 0), (1, 0)]);
        assert_eq!(units(&["notes.db"], &["Notes.db", "notes.db-wal"]), [(1, 2)]);
        assert_eq!(units(&["left-wal"], &[]), [(1, 0)]);
    }
}
