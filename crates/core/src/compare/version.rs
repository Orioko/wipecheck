use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, Metadata};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::content::{Reading, can_hide_changes};
use crate::files::state::{FileState, read_state};
use crate::restore::{SavedCopy, SavedItem, root_of};
use crate::vault::{can_hold, sealed_folder, sealed_path};
use crate::wide::to_verbatim;

/// USB sticks round the time of a file.
const ROUNDING: Duration = Duration::from_secs(2);

fn is_near(one: SystemTime, other: SystemTime) -> bool {
    one.duration_since(other).unwrap_or_else(|error| error.duration()) <= ROUNDING
}

/// A folder of the PC next to the same folder in the copy.
#[derive(Default)]
pub struct Listing {
    /// Files of the copy by their names there.
    files: HashMap<OsString, Metadata>,
    /// The folder can have come from another place since the copy was made. Its files do not show that.
    has_moved: bool,
}

/// An item as a copy has it.
pub struct Version<'a> {
    item: &'a SavedItem,
    /// The folder on this PC that the files belong to.
    root: PathBuf,
    copies: &'a [SavedCopy],
    /// When the oldest of the copies that hold the item was started.
    first_start: Option<SystemTime>,
    reading: &'a Reading<'a>,
}

/// When the copy with a file was started. Nothing for a file that belongs to none of them.
fn find_start(copies: &[SavedCopy], saved: &Path) -> Option<SystemTime> {
    copies.iter().find(|copy| saved.starts_with(&copy.folder)).map(|copy| copy.started_at)
}

impl<'a> Version<'a> {
    pub fn new(item: &'a SavedItem, copies: &'a [SavedCopy], reading: &'a Reading<'a>) -> Self {
        let places = [&item.files].into_iter().chain(item.fillers.iter().map(|filler| &filler.source));
        let first_start = places.filter_map(|place| find_start(copies, place)).min();
        Self { root: root_of(&item.entry, &item.files), item, copies, first_start, reading }
    }

    fn is_sealed(&self) -> bool {
        self.item.entry.is_encrypted
    }

    /// The folder of the copy that has the files of a folder of the PC.
    fn place(&self, folder: &Path) -> Option<PathBuf> {
        let inside = folder.strip_prefix(&self.root).ok()?;
        Some(self.item.files.join(if self.is_sealed() { sealed_folder(inside) } else { inside.to_owned() }))
    }

    /// A new name touches a folder, but it is no change of what is in it. New files change both times at once.
    fn has_moved(&self, folder: &Path) -> bool {
        let Ok(FileState { touched: Some(touched), modified: Some(modified), .. }) = read_state(folder) else {
            return false;
        };
        self.first_start.is_none_or(|start| touched > start) && !is_near(touched, modified)
    }

    /// Without files if the copy does not have the folder. `around` is the folder that holds this one.
    pub fn list(&self, folder: &Path, around: Option<&Listing>) -> Listing {
        let has_moved = around.is_some_and(|around| around.has_moved) || self.has_moved(folder);
        let entries = self.place(folder).and_then(|place| fs::read_dir(to_verbatim(&place)).ok());
        let files = entries.into_iter().flatten().flatten();
        let files = files.filter_map(|entry| Some((entry.file_name(), entry.metadata().ok()?)));
        Listing { files: files.filter(|(_, info)| info.is_file()).collect(), has_moved }
    }

    fn name_of(&self, name: &OsStr) -> OsString {
        if self.is_sealed() { sealed_path(Path::new(name)).into_os_string() } else { name.to_owned() }
    }

    /// Whether nothing has written to a file since the copy was started, whatever its time says.
    fn is_untouched(&self, file: &Path, state: &FileState, saved: &Path) -> bool {
        find_start(self.copies, saved).is_some_and(|started| match state.touched {
            Some(touched) => touched <= started,
            None => !can_hide_changes(file, state),
        })
    }

    /// The content of an encrypted copy without its password.
    fn is_locked(&self, saved: &Path) -> bool {
        self.is_sealed() && self.reading.keys.of(saved).is_none()
    }

    /// The content is read only if something has touched the file since it was copied. If there is too much to read, the
    /// size and the time have to be enough, as they are for other programs that make copies.
    fn is_same(&self, file: &Path, state: &FileState, saved: &Path, info: &Metadata, has_moved: bool) -> bool {
        let has_room = if self.is_sealed() { can_hold(info.len(), state.size) } else { info.len() == state.size };
        if !has_room {
            return false;
        }
        let has_same_time =
            state.modified.zip(info.modified().ok()).is_some_and(|(there, saved)| is_near(there, saved));
        if has_same_time && !has_moved && self.is_untouched(file, state, saved) {
            return true;
        }
        if self.is_locked(saved) {
            return false;
        }
        let is_same = self.reading.is_same(saved, file, state);
        is_same.unwrap_or_else(|| has_same_time && !can_hide_changes(file, state))
    }

    /// A file that could not be copied the last time can be in an earlier copy.
    fn is_in_earlier_copy(&self, file: &Path, state: &FileState, has_moved: bool) -> bool {
        let mut fillers = self.item.fillers.iter();
        let Some(filler) = fillers.find(|filler| self.root.join(&filler.inside) == file) else { return false };
        fs::metadata(to_verbatim(&filler.source))
            .is_ok_and(|info| self.is_same(file, state, &filler.source, &info, has_moved))
    }

    /// Whether the copy has a file as it is now. `listing` is that of its folder.
    pub fn has(&self, file: &Path, listing: &Listing) -> bool {
        let Ok(state) = read_state(file) else { return false };
        let name = self.name_of(file.file_name().unwrap_or_default());
        let folder = file.parent().and_then(|folder| self.place(folder));
        match (folder, listing.files.get(&name)) {
            (Some(folder), Some(info)) => self.is_same(file, &state, &folder.join(name), info, listing.has_moved),
            _ => self.is_in_earlier_copy(file, &state, listing.has_moved),
        }
    }
}
