use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use rayon::prelude::*;

use super::listing::{Saved, list_saved};
use super::run::Selected;
use crate::message::Message;
use crate::system::drives::free_bytes;
use crate::vault::Keys;

/// Files that the PC already has. They are not compared here, because that takes as long as copying them.
fn measure_there(source: &Path, target: &Path, keys: &Keys, is_cancelled: &AtomicBool) -> u64 {
    if is_cancelled.load(Ordering::Relaxed) {
        return 0;
    }
    let Ok(entries) = list_saved(source, keys) else { return 0 };
    let measure = |entry: &Saved| {
        let there = target.join(&entry.name);
        if entry.kind.is_dir() {
            return measure_there(&entry.path, &there, keys, is_cancelled);
        }
        let size = fs::metadata(there).map(|there| there.len()).ok();
        size.filter(|size| keys.size_of(&entry.path).is_ok_and(|saved| saved == *size)).unwrap_or(0)
    };
    entries.par_iter().map(measure).sum()
}

/// What is already there needs no space, but it takes time to find out, so it is counted only if the drive looks full.
pub fn check_space(selected: &[Selected], keys: &Keys, is_cancelled: &AtomicBool) -> Result<(), Message> {
    let mut by_drive: BTreeMap<PathBuf, Vec<&Selected>> = BTreeMap::new();
    for item in selected {
        let drive = item.target.ancestors().last().unwrap_or(item.target);
        by_drive.entry(drive.to_owned()).or_default().push(item);
    }
    for (drive, items) in by_drive {
        let free = free_bytes(&drive)
            .ok_or_else(|| Message::DriveNotAvailable { path: drive.to_string_lossy().into_owned() })?;
        let needed: u64 = items.iter().map(|item| item.planned.item.size_bytes).sum();
        let there = |item: &&Selected| measure_there(&item.planned.source, item.target, keys, is_cancelled);
        if needed > free && needed.saturating_sub(items.iter().map(there).sum()) > free {
            return Err(Message::NotEnoughSpace);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_files_of_a_shared_folder_do_not_count() {
        let root = tempfile::tempdir().unwrap();
        let [copy, pc] = ["copy", "pc"].map(|name| root.path().join(name));
        for (file, content) in [
            (copy.join(r"in\a"), "saved"),
            (copy.join("b"), "saved"),
            (pc.join(r"in\a"), "there"),
            (pc.join("video"), "big"),
        ] {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, content).unwrap();
        }
        assert_eq!(measure_there(&copy, &pc, &Keys::default(), &AtomicBool::new(false)), 5);
    }
}
