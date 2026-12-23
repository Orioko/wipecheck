use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::{Local, NaiveDateTime};

use super::model::{FoundCopy, PasswordNeed};
use super::place::{find_old_home, stays_in_pc};
use super::saved::choose_newest;
use crate::backup::{Entry, PC, made_at, read_manifest, read_pc};
use crate::files::paths::{drive_of, is_same_or_inside, path_key};
use crate::files::probe::list_folders;
use crate::files::resolve::resolve;
use crate::message::Message;
use crate::system::{HOME, Pc, SystemInfo};
use crate::vault::{Keys, has_key};

/// The interface suggests a folder with this name on every drive, see `destination.ts`.
pub const USUAL_FOLDER: &str = "wipecheck-backup";
/// How far up to look when somebody opened the copy and chose a folder in it.
const PARENTS: usize = 4;

#[derive(Clone, Debug)]
pub struct SavedCopy {
    pub folder: PathBuf,
    pub made_at: NaiveDateTime,
    pub entries: Vec<Entry>,
    /// The files cannot be read without a password.
    pub is_encrypted: bool,
    /// Nothing that has changed later can be in the copy.
    pub started_at: SystemTime,
    attempt: u32,
}

impl SavedCopy {
    /// Puts the newest copy first.
    fn age(&self) -> Reverse<(NaiveDateTime, u32)> {
        Reverse((self.made_at, self.attempt))
    }
}

/// The name of a copy has the time of a clock that the user can have moved since, so its first file is asked too.
fn find_start(folder: &Path, made_at: NaiveDateTime) -> SystemTime {
    let by_name = made_at.and_local_timezone(Local).earliest().map(SystemTime::from);
    let by_file = fs::metadata(folder.join(PC)).and_then(|info| info.modified()).ok();
    by_name.into_iter().chain(by_file).min().unwrap_or(SystemTime::UNIX_EPOCH)
}

/// Copies of one PC in one folder. Every attempt to save something has made a copy of its own, and only together they
/// have everything.
#[derive(Clone, Debug)]
pub struct Source {
    pub folder: PathBuf,
    /// As the newest copy describes it.
    pub pc: Pc,
    /// The newest one is the first.
    pub copies: Vec<SavedCopy>,
}

pub fn show_time(time: NaiveDateTime) -> String {
    time.format("%Y-%m-%dT%H:%M:%S").to_string()
}

fn read_copy(folder: &Path) -> Option<(Pc, SavedCopy)> {
    let entries = read_manifest(folder)?;
    let (made_at, attempt) = made_at(folder)?;
    let guess = || {
        let home = entries.iter().find_map(|entry| find_old_home(Path::new(&entry.original_path)));
        home.map(|home| Pc::with_home(&home)).unwrap_or_default()
    };
    let pc = read_pc(folder).unwrap_or_else(guess);
    /* A copy that has lost its key must not look like one without a password. */
    let is_encrypted = has_key(folder) || entries.iter().any(|entry| entry.is_encrypted);
    let started_at = find_start(folder, made_at);
    Some((pc, SavedCopy { folder: folder.to_owned(), made_at, entries, is_encrypted, started_at, attempt }))
}

/// One drive can hold the copies of several PCs, and also those of a PC before and after a reinstall. Their files must not
/// mix: new documents would hide the old ones.
fn owner_of(pc: &Pc) -> (String, Option<u32>, String) {
    (pc.name.to_lowercase(), pc.installed_at, home_of(pc))
}

fn home_of(pc: &Pc) -> String {
    pc.folder(HOME).map(path_key).unwrap_or_default()
}

fn sort_by_owner(folder: &Path, mut copies: Vec<(Pc, SavedCopy)>) -> Vec<Source> {
    copies.sort_by_key(|(_, copy)| copy.age());
    let mut sources = BTreeMap::new();
    for (pc, copy) in copies {
        let new_source = || Source { folder: folder.to_owned(), pc: pc.clone(), copies: Vec::new() };
        sources.entry(owner_of(&pc)).or_insert_with(new_source).copies.push(copy);
    }
    join_nameless(sources.into_values().collect())
}

/// Copies made before version 0.3 do not say the name of their PC. They join the others with the same folder of the user,
/// unless there are several such PCs.
fn join_nameless(sources: Vec<Source>) -> Vec<Source> {
    let (nameless, mut named): (Vec<_>, Vec<_>) = sources.into_iter().partition(|source| source.pc.name.is_empty());
    for older in nameless {
        let is_same = |source: &&mut Source| home_of(&source.pc) == home_of(&older.pc);
        match named.iter_mut().filter(is_same).collect::<Vec<_>>().as_mut_slice() {
            [only] => {
                only.copies.extend(older.copies);
                only.copies.sort_by_key(SavedCopy::age);
            }
            _ => named.push(older),
        }
    }
    named
}

fn sources_in(folder: &Path) -> Vec<Source> {
    let copies = list_folders(folder).iter().filter_map(|copy| read_copy(copy)).collect();
    sort_by_owner(folder, copies)
}

fn sort_by_time(mut sources: Vec<Source>) -> Vec<Source> {
    sources.sort_by_key(|source| Reverse(source.copies.first().map(|copy| copy.made_at)));
    sources
}

/// Looks where copies usually are: on every drive and in the given folders.
pub fn find_sources(drives: &[PathBuf], others: &[PathBuf]) -> Vec<Source> {
    let mut seen = BTreeSet::new();
    let mut folders: Vec<_> = drives.iter().flat_map(|drive| [drive.join(USUAL_FOLDER), drive.clone()]).collect();
    folders.extend_from_slice(others);
    folders.retain(|folder| seen.insert(path_key(&resolve(folder))));
    sort_by_time(folders.iter().flat_map(|folder| sources_in(folder)).collect())
}

/// The same copy can be found in several ways.
type CopiesByPath = BTreeMap<String, (Pc, SavedCopy)>;

/// Copies that the given Windows has made, sorted by the folders around them. `places` are copies and folders with copies.
/// Copies made before version 0.3 do not say where they come from, so they do not count.
pub fn sources_of(pc: &Pc, places: &[PathBuf]) -> Vec<Source> {
    let mut by_folder: BTreeMap<String, (PathBuf, CopiesByPath)> = BTreeMap::new();
    let inside = places.iter().flat_map(|place| list_folders(place));
    for copy in places.iter().cloned().chain(inside) {
        let Some((owner, saved)) = read_copy(&copy) else { continue };
        if pc.name.is_empty() || pc.installed_at.is_none() || owner_of(&owner) != owner_of(pc) {
            continue;
        }
        let folder = copy.parent().unwrap_or(&copy).to_owned();
        let (_, copies) = by_folder.entry(path_key(&resolve(&folder))).or_insert_with(|| (folder, CopiesByPath::new()));
        copies.insert(path_key(&resolve(&copy)), (owner, saved));
    }
    let to_sources = |(folder, copies): (PathBuf, CopiesByPath)| sort_by_owner(&folder, copies.into_values().collect());
    sort_by_time(by_folder.into_values().flat_map(to_sources).collect())
}

/// Finds copies by a folder that the user has chosen: the copy itself, a folder around it or a folder in it.
pub fn locate_sources(chosen: &Path) -> Vec<Source> {
    let itself = |folder: &Path| read_copy(folder).map(|copy| sort_by_owner(folder, vec![copy]));
    itself(chosen)
        .or_else(|| {
            let around = [chosen.to_owned(), chosen.join(USUAL_FOLDER)];
            let sources: Vec<_> = around.iter().flat_map(|folder| sources_in(folder)).collect();
            (!sources.is_empty()).then(|| sort_by_time(sources))
        })
        .or_else(|| chosen.ancestors().skip(1).take(PARENTS).find_map(itself))
        .unwrap_or_default()
}

/// `copies` are real paths, see `Source`.
pub fn is_in_copy(folder: &Path, copies: &[PathBuf]) -> bool {
    let place = resolve(folder);
    copies.iter().any(|copy| is_same_or_inside(&place, copy))
}

impl Source {
    pub fn id(&self) -> String {
        let (name, installed_at, home) = owner_of(&self.pc);
        format!("{}|{name}|{}|{home}", path_key(&self.folder), installed_at.unwrap_or_default())
    }

    /// `installed_at` belongs to the Windows that runs now.
    pub fn describe(&self, installed_at: Option<u32>) -> FoundCopy {
        FoundCopy {
            id: self.id(),
            folder: self.folder.to_string_lossy().into_owned(),
            pc_name: self.pc.name.clone(),
            created_at: self.copies.first().map(|copy| show_time(copy.made_at)).unwrap_or_default(),
            item_count: choose_newest(&self.copies.iter().collect::<Vec<_>>(), &Keys::default()).items.len(),
            is_from_other_windows: self.pc.installed_at.is_some() && self.pc.installed_at != installed_at,
            password: self.password_need(),
        }
    }

    fn password_need(&self) -> PasswordNeed {
        match self.copies.iter().filter(|copy| copy.is_encrypted).count() {
            0 => PasswordNeed::Nothing,
            count if count == self.copies.len() => PasswordNeed::All,
            _ => PasswordNeed::Some,
        }
    }

    /// The real paths of the copies. Files that go into one of them would come from it again without an end.
    pub fn copy_folders(&self) -> Vec<PathBuf> {
        self.copies.iter().map(|copy| resolve(&copy.folder)).collect()
    }

    /// Files that go back to the drive with the copy are not on this PC.
    pub fn check_folder(&self, folder: &Path, system: &SystemInfo) -> Result<(), Message> {
        let drive = drive_of(folder).ok_or(Message::NotFullPath)?;
        if is_in_copy(folder, &self.copy_folders()) {
            return Err(Message::InsideCopy);
        }
        let is_same = drive_of(&self.folder).as_ref() == Some(&drive);
        if is_same && !stays_in_pc(&drive, system) { Err(Message::OnCopyDrive { drive }) } else { Ok(()) }
    }
}
