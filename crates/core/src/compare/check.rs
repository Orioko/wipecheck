use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use rayon::prelude::*;

use super::damage::Damage;
use super::model::CopyCheck;
use super::own::{Compared, SavedPlace};
use crate::backup::{CHECKSUMS, read_checksums};
use crate::files::checksum::{Checksum, checksum_of, checksum_on_drive};
use crate::files::monitor::CopyMonitor;
use crate::message::Message;
use crate::model::BackupProgress;
use crate::restore::Checksums;
use crate::vault::KEY_FILES;
use crate::wide::to_verbatim;

const SHOWN_FILES: usize = 5;

/// A file as it was when the copy was made.
struct Written {
    path: PathBuf,
    size: u64,
    checksum: Checksum,
}

fn list_written(copies: &[PathBuf], lists: &Checksums) -> Vec<Written> {
    let list = |copy: &PathBuf| -> Vec<_> {
        let names = lists.list_of(copy).into_iter().flatten();
        let to_written = |(name, checksum): (&String, &Checksum)| {
            let path = copy.join(name.replace('/', "\\"));
            let size = fs::metadata(to_verbatim(&path)).map_or(0, |info| info.len());
            Written { size, path, checksum: *checksum }
        };
        names.map(to_written).collect()
    };
    let mut files: Vec<_> = copies.iter().flat_map(list).collect();
    files.sort_by(|one, other| one.path.cmp(&other.path));
    files
}

/// One whole key file is enough to open an encrypted copy with its password.
pub fn has_whole_key(copy: &Path) -> bool {
    let list = read_checksums(copy).unwrap_or_default();
    KEY_FILES.iter().any(|name| {
        let expected = list.get(*name);
        fs::read(copy.join(name)).is_ok_and(|key| expected == Some(&checksum_of(&key)))
    })
}

/// Items with more files than the list of their copy names. The list has lost something, so nobody can tell.
fn list_unknown<'a>(places: &'a [SavedPlace], lists: &Checksums) -> Vec<&'a Path> {
    let is_short = |(folder, listed): &(&PathBuf, usize)| lists.count_in(folder) < *listed;
    let places = places.iter().filter_map(|place| Some((place.paths.first()?, place.listed?)));
    places.filter(is_short).map(|(folder, _)| folder.as_path()).collect()
}

/// Encrypted copies that nobody can open any more.
fn list_closed<'a>(copies: &'a [PathBuf], files: &[Written], bad: &[&Path]) -> Vec<&'a PathBuf> {
    let is_closed = |copy: &&PathBuf| {
        let mut keys = files.iter().filter(|file| is_key(&file.path, copy)).peekable();
        keys.peek().is_some() && keys.all(|file| bad.contains(&file.path.as_path()))
    };
    copies.iter().filter(is_closed).collect()
}

/// Reads every file of the copies that hold the saved items, tells which of them are no longer what was written and
/// notes them in `damage`. Fails if a copy is not there at all, because an unplugged drive says nothing about its files.
pub fn check_copies(
    compared: &Compared,
    damage: &mut Damage,
    is_cancelled: &AtomicBool,
    notify: &(dyn Fn(BackupProgress) + Sync),
) -> Result<CopyCheck, Message> {
    let copies: Vec<_> = compared.report.folders.iter().map(|folder| PathBuf::from(&folder.path)).collect();
    let look_for_copies =
        || if copies.iter().all(|copy| copy.is_dir()) { Ok(()) } else { Err(Message::CopyNotConnected) };
    look_for_copies()?;
    let lists = Checksums::read(&copies);
    let unknown = list_unknown(&compared.places, &lists);
    let files = list_written(&copies, &lists);
    let total_bytes = files.iter().map(|file| file.size).sum();
    /* The monitor counts reading as half of the work, and here is nothing else to do. */
    let show = |half: u64| {
        let copied_bytes = half * 2;
        notify(BackupProgress {
            label: Message::CheckLastCopy,
            done: 0,
            total: files.len(),
            copied_bytes,
            kept_bytes: 0,
            total_bytes,
        });
    };
    show(0);
    let monitor = CopyMonitor::new(0, is_cancelled, &show);
    let is_bad = |file: &&Written| {
        !monitor.is_cancelled()
            && checksum_on_drive(&file.path, &monitor).map_or(true, |found| found != file.checksum)
            && !monitor.is_cancelled()
    };
    let mut bad: Vec<_> = files.par_iter().filter(is_bad).map(|file| file.path.as_path()).collect();
    look_for_copies()?;

    let has_short_list = |copy: &&PathBuf| unknown.iter().any(|folder| folder.starts_with(copy));
    let short_lists: Vec<_> = copies.iter().filter(has_short_list).map(|copy| copy.join(CHECKSUMS)).collect();
    let closed = list_closed(&copies, &files, &bad);
    let lost = bad.iter().chain(&unknown).copied().chain(closed.into_iter().map(PathBuf::as_path));
    let cancelled = is_cancelled.load(Ordering::Relaxed);
    damage.update(&copies, lost, !cancelled);
    bad.extend(short_lists.iter().map(PathBuf::as_path));
    let is_unknown = |copy: &&PathBuf| lists.list_of(copy).is_none() && !has_short_list(copy);
    Ok(CopyCheck {
        file_count: files.len(),
        bad_files: bad.iter().take(SHOWN_FILES).map(|file| file.to_string_lossy().into_owned()).collect(),
        bad_count: bad.len(),
        bad_items: damage.list_items(&compared.places),
        unknown_copies: copies.iter().filter(is_unknown).count(),
        cancelled,
    })
}

fn is_key(file: &Path, copy: &Path) -> bool {
    KEY_FILES.iter().any(|name| copy.join(name) == file)
}
