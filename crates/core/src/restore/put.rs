use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::os::windows::fs::FileTypeExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use rayon::prelude::*;

use super::aside::Aside;
use super::bring::Bringing;
use super::checksums::Checksums;
use super::listing::list_saved;
use super::same::size_if_same;
use super::startup::is_startup;
use super::unit::{Names, Unit};
use crate::files::excluded::is_git_history;
use crate::files::move_file::move_file;
use crate::message::Message;
use crate::model::FailedFile;
use crate::vault::{Keys, plain_inside};
use crate::wide::to_verbatim;

#[derive(Default)]
pub struct PutOutcome {
    pub failed: Vec<FailedFile>,
    /// What is on the PC and differs from the copy.
    pub different: Vec<String>,
}

struct Putting<'a> {
    /// Takes the files that differ. Without it they stay.
    aside: Option<&'a Aside>,
    bringing: &'a Bringing<'a>,
    outcome: Mutex<PutOutcome>,
}

fn show(path: &Path) -> String {
    path.to_string_lossy().trim_start_matches(r"\\?\").to_owned()
}

/// Always the same name for the same file, so the next attempt cleans up after one that was killed.
fn draft_of(target: &Path) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    target.file_name().hash(&mut hasher);
    target.with_file_name(format!("~wipecheck-{:016x}", hasher.finish()))
}

fn delete(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(info) if info.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(_) => Ok(()),
    }
}

/// Everything is copied under other names first, so a crash or a full drive never leaves half a file in the place of a
/// whole one. After that only renames are left, and they are undone if one of them fails.
fn place(unit: &Unit, aside: Option<&Aside>, bringing: &Bringing) -> io::Result<()> {
    let drafts: Vec<_> = unit.parts.iter().map(|(_, target)| (draft_of(target), target)).collect();
    let mut moved: Vec<(PathBuf, &Path)> = Vec::new();
    let mut placed: Vec<&Path> = Vec::new();
    let mut finish = || {
        for ((source, _), (draft, _)) in unit.parts.iter().zip(&drafts) {
            delete(draft)?;
            bringing.bring(source, draft)?;
        }
        if let Some(aside) = aside {
            for existing in &unit.existing {
                moved.push((aside.take(existing)?, existing));
            }
        }
        for (draft, target) in &drafts {
            move_file(draft, target)?;
            placed.push(target);
        }
        Ok(())
    };
    let result = finish();
    if result.is_err() {
        for target in placed {
            let _ = delete(target);
        }
        for (place, original) in moved {
            let _ = move_file(&place, original);
        }
        for (draft, _) in &drafts {
            let _ = delete(draft);
        }
    }
    result
}

/// The size of everything in a unit if the PC has exactly the same.
fn size_if_there(unit: &Unit, bringing: &Bringing) -> io::Result<Option<u64>> {
    let Some(pairs) = unit.pairs() else { return Ok(None) };
    let mut size = 0;
    for (source, target) in pairs {
        let Some(bytes) = size_if_same(source, target, bringing.keys, bringing.monitor)? else { return Ok(None) };
        size += bytes;
    }
    Ok(Some(size))
}

impl PutOutcome {
    pub fn join(&mut self, other: Self) {
        self.failed.extend(other.failed);
        self.different.extend(other.different);
    }
}

impl Putting<'_> {
    fn finish(self) -> PutOutcome {
        let mut outcome = self.outcome.into_inner().unwrap_or_else(PoisonError::into_inner);
        outcome.failed.sort_by(|left, right| left.path.cmp(&right.path));
        outcome.different.sort();
        outcome
    }

    fn note(&self, change: impl FnOnce(&mut PutOutcome)) {
        if !self.bringing.monitor.is_cancelled() {
            change(&mut self.outcome.lock().unwrap_or_else(PoisonError::into_inner));
        }
    }

    fn fail(&self, target: &Path, error: &io::Error) {
        self.note(|outcome| outcome.failed.push(FailedFile { path: show(target), error: error.into() }));
    }

    fn put_unit(&self, unit: &Unit) {
        if self.bringing.monitor.is_cancelled() {
            return;
        }
        let there = if unit.existing.is_empty() { Ok(None) } else { size_if_there(unit, self.bringing) };
        let result = match there {
            Ok(Some(size)) => {
                self.bringing.keep(size);
                Ok(())
            }
            Ok(None) if unit.existing.is_empty() => place(unit, None, self.bringing),
            Ok(None) if unit.is_made_by_windows() => Ok(()),
            Ok(None) if self.aside.is_some() => place(unit, self.aside, self.bringing),
            Ok(None) => {
                self.note(|outcome| outcome.different.push(show(unit.found())));
                Ok(())
            }
            Err(error) => Err(error),
        };
        match result {
            Ok(()) => {}
            /* Another program has made its own file in the meantime. */
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                self.note(|outcome| outcome.different.push(show(unit.target())));
            }
            Err(error) => self.fail(unit.target(), &error),
        }
    }

    /// Makes room for a folder where a file has its name. Returns `false` if the file stays.
    fn clear_way(&self, target: &Path) -> io::Result<bool> {
        if !target.is_file() {
            return Ok(true);
        }
        match self.aside {
            Some(aside) => aside.take(target).map(|_| true),
            None => {
                self.note(|outcome| outcome.different.push(show(target)));
                Ok(false)
            }
        }
    }

    fn put_folder(&self, source: &Path, target: &Path) {
        if self.bringing.monitor.is_cancelled() {
            return;
        }
        if is_git_history(source) {
            return self.put_unit(&Unit::single(source, target));
        }
        if is_startup(target) {
            let error = Message::PlaceUnknown;
            return self.note(|outcome| outcome.failed.push(FailedFile { path: show(target), error }));
        }
        self.put_content(source, target).unwrap_or_else(|error| self.fail(target, &error));
    }

    /// Nothing on the PC changes until the folder of the copy has been read.
    fn put_content(&self, source: &Path, target: &Path) -> io::Result<()> {
        let keys = self.bringing.keys;
        let saved = list_saved(source, keys)?;
        if !self.clear_way(target)? {
            return Ok(());
        }
        fs::create_dir_all(target)?;
        let present = Names::new(fs::read_dir(target)?.flatten().map(|entry| entry.file_name()));
        let (mut folders, mut files) = (Vec::new(), Vec::new());
        for entry in saved {
            if entry.kind.is_dir() {
                folders.push(entry);
            } else if entry.kind.is_file() || entry.kind.is_symlink_file() {
                files.push(entry.name);
            }
        }
        let units = Unit::of_files(target, files, &present, |name| keys.locate(source, name.as_ref()));
        units.par_iter().for_each(|unit| self.put_unit(unit));
        folders.par_iter().for_each(|folder| self.put_folder(&folder.path, &target.join(&folder.name)));
        Ok(())
    }
}

/// Puts the content of one folder of the copy into a folder of the PC. `is_whole` is for folders that must not mix with
/// the one that is there.
pub fn put_back(
    source: &Path,
    target: &Path,
    is_whole: bool,
    aside: Option<&Aside>,
    bringing: &Bringing,
) -> PutOutcome {
    let task = Putting { aside, bringing, outcome: Mutex::default() };
    let (source, target) = (to_verbatim(source), to_verbatim(target));
    match fs::create_dir_all(target.parent().unwrap_or(&target)) {
        Ok(()) if is_whole => task.put_unit(&Unit::single(&source, &target)),
        Ok(()) => task.put_folder(&source, &target),
        Err(error) => task.fail(&target, &error),
    }
    task.finish()
}

/// Puts single files next to those that are already back.
pub fn put_files(files: &[(PathBuf, PathBuf)], aside: Option<&Aside>, bringing: &Bringing) -> PutOutcome {
    let task = Putting { aside, bringing, outcome: Mutex::default() };
    for (source, target) in files {
        let (source, target) = (to_verbatim(source), to_verbatim(target));
        let folder = target.parent().unwrap_or(&target);
        match fs::create_dir_all(folder) {
            Ok(()) if !is_startup(folder) => task.put_unit(&Unit::single(&source, &target)),
            Ok(()) => task.fail(&target, &io::ErrorKind::PermissionDenied.into()),
            Err(error) => task.fail(&target, &error),
        }
    }
    task.finish()
}

/// Names the files that were saved and have disappeared from the copy since then.
pub fn find_missing(source: &Path, target: &Path, checksums: &Checksums, keys: &Keys) -> PutOutcome {
    if !source.is_dir() {
        return PutOutcome::default();
    }
    let has_key = keys.of_copy(source).is_some();
    let name_of = |inside: PathBuf| if has_key { plain_inside(&inside) } else { inside };
    let fail =
        |inside: PathBuf| FailedFile { path: show(&target.join(name_of(inside))), error: Message::MissingInCopy };
    PutOutcome { failed: checksums.missing_in(source).into_iter().map(fail).collect(), ..PutOutcome::default() }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicU64};
    use std::thread::sleep;
    use std::time::Duration;

    use super::*;
    use crate::files::monitor::CopyMonitor;

    const NO_CHECKSUMS: &Checksums = &Checksums(Vec::new());

    #[test]
    fn what_a_power_cut_left_is_cleaned_up() {
        let keys = Keys::default();
        let root = tempfile::tempdir().unwrap();
        let (source, target) = (root.path().join("copy"), root.path().join("pc"));
        for folder in [source.join(r".git\refs"), target.clone(), draft_of(&target.join(".git"))] {
            fs::create_dir_all(folder).unwrap();
        }
        fs::write(source.join(r".git\HEAD"), "ref").unwrap();
        let half = draft_of(&target.join(".git")).join("pack");
        fs::write(&half, "hal").unwrap();
        let mut permissions = fs::metadata(&half).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&half, permissions).unwrap();

        let is_cancelled = AtomicBool::new(false);
        let outcome = put_back(
            &source,
            &target,
            false,
            None,
            &Bringing {
                checksums: NO_CHECKSUMS,
                keys: &keys,
                monitor: &CopyMonitor::new(0, &is_cancelled, &|_| {}),
                kept_bytes: &AtomicU64::new(0),
            },
        );
        assert!(outcome.failed.is_empty() && outcome.different.is_empty());
        let names: Vec<_> = fs::read_dir(&target).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(names, [".git"]);
        assert!(!target.join(r".git\pack").exists());
    }

    #[test]
    fn a_file_that_appears_in_the_meantime_is_not_replaced() {
        let root = tempfile::tempdir().unwrap();
        let [source, target] = ["copy", "pc"].map(|name| root.path().join(name));
        fs::create_dir(&source).unwrap();
        fs::write(source.join("a"), "saved").unwrap();
        let is_cancelled = AtomicBool::new(false);
        let make_file = |_| fs::write(target.join("a"), "mine").unwrap();
        let monitor = CopyMonitor::new(0, &is_cancelled, &make_file);
        /* The first notice comes only after a while. */
        sleep(Duration::from_millis(150));
        let outcome = put_back(
            &source,
            &target,
            false,
            None,
            &Bringing {
                checksums: NO_CHECKSUMS,
                keys: &Keys::default(),
                monitor: &monitor,
                kept_bytes: &AtomicU64::new(0),
            },
        );
        assert_eq!((outcome.failed.len(), outcome.different), (0, vec![show(&target.join("a"))]));
        assert_eq!(fs::read_to_string(target.join("a")).unwrap(), "mine");
        assert_eq!(fs::read_dir(&target).unwrap().count(), 1);
    }

    #[test]
    fn a_failed_replacement_brings_the_old_file_back() {
        let root = tempfile::tempdir().unwrap();
        let (source, target) = (root.path().join("copy.txt"), root.path().join("pc.txt"));
        fs::write(&source, "saved").unwrap();
        fs::write(&target, "mine").unwrap();
        let gone = root.path().join("gone");
        let unit = Unit { parts: vec![(source, target.clone())], existing: vec![target.clone(), gone] };
        let is_cancelled = AtomicBool::new(false);
        let aside = Aside::new(root.path());
        let monitor = CopyMonitor::new(0, &is_cancelled, &|_| {});
        assert!(
            place(
                &unit,
                Some(&aside),
                &Bringing {
                    checksums: NO_CHECKSUMS,
                    keys: &Keys::default(),
                    monitor: &monitor,
                    kept_bytes: &AtomicU64::new(0)
                }
            )
            .is_err()
        );
        assert_eq!(fs::read_to_string(&target).unwrap(), "mine");
        assert!(!draft_of(&target).exists());
        assert!(aside.into_folders().is_empty());
    }
}
