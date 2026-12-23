use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use super::checksums::Checksums;
use super::choices::Choices;
use super::fill::Filler;
use super::model::{MovedDrive, RestoreItem, RestoreReport};
use super::place::{Relocation, root_of, stays_in_pc};
use super::profiles::{find_open_app, find_profile, is_whole_profile};
use super::saved::{SavedItem, choose_newest, title_of};
use super::settings::SettingsPlace;
use super::source::{Source, show_time};
use crate::backup::{Entry, PROGRAM_LIST, PROGRAMS};
use crate::files::measure::measure_folder;
use crate::files::paths::{drive_of, is_same_or_inside, is_same_path};
use crate::message::Message;
use crate::model::Category;
use crate::settings::{Homes, Part};
use crate::system::{HOME, Pc, SystemInfo};
use crate::vault::Keys;
use crate::winget::{InstallProgress, SavedPrograms, install_programs};

pub enum Place {
    Folder(PathBuf),
    /// Settings that are in no folder.
    Windows(Part),
    /// The user has to do something first.
    Nowhere(Message),
}

/// An item together with the folder in the copy and the place on this PC that takes its files.
pub struct PlannedItem {
    pub item: RestoreItem,
    pub source: PathBuf,
    pub place: Place,
    /// Files that only an earlier copy has, and where they go.
    pub fillers: Vec<(PathBuf, PathBuf)>,
}

impl PlannedItem {
    pub fn target(&self) -> Option<&Path> {
        match &self.place {
            Place::Folder(folder) => Some(folder),
            Place::Windows(_) | Place::Nowhere(_) => None,
        }
    }
}

/// What a copy can give back and where every file goes. The interface only names the items.
pub struct RestorePlan {
    pub report: RestoreReport,
    pub(super) items: Vec<PlannedItem>,
    pub(super) home: PathBuf,
    pub(super) settings: SettingsPlace,
    /// Real paths, see `Source`.
    pub(super) copies: Vec<PathBuf>,
    /// The same folders as the sources of the items name them.
    pub(super) folders: Vec<PathBuf>,
    pub(super) keys: Keys,
    program_list: Option<PathBuf>,
    winget: Option<PathBuf>,
}

fn read_programs(list: &Path) -> Option<SavedPrograms> {
    SavedPrograms::read(&fs::read(list.with_file_name(PROGRAMS)).ok()?)
}

fn is_program_list(entry: &Entry) -> bool {
    entry.category() == Category::Apps && entry.original_path.is_empty()
}

fn size_of(saved: &SavedItem, keys: &Keys) -> u64 {
    let measure = || measure_folder(&saved.files, &[], &AtomicBool::new(false)).map_or(0, |size| size.bytes);
    let of_filler = |filler: &Filler| keys.size_of(&filler.source).unwrap_or(0);
    saved.entry.size_bytes.unwrap_or_else(measure) + saved.fillers.iter().map(of_filler).sum::<u64>()
}

/// The path of the item itself, which can be a single file in the folder.
fn show_place(folder: &Path, root: &Path, item: &Path) -> String {
    let inside = item.strip_prefix(root).ok().filter(|inside| !inside.as_os_str().is_empty());
    inside.map_or_else(|| folder.to_owned(), |inside| folder.join(inside)).to_string_lossy().into_owned()
}

fn find_target(root: &Path, category: Category, relocation: &Relocation) -> Result<PathBuf, Message> {
    let target = relocation.find(root)?;
    let is_closed = |drive: &PathBuf| is_same_path(drive, &target) || is_same_or_inside(&target, drive);
    if relocation.system.closed_drives.iter().any(is_closed) {
        return Err(Message::DriveNotOpen);
    }
    if category == Category::Browsers { find_profile(target) } else { Ok(target) }
}

fn find_place(entry: &Entry, root: &Path, relocation: &Relocation) -> Place {
    let Some(setting) = &entry.setting else {
        return find_target(root, entry.category(), relocation).map_or_else(Place::Nowhere, Place::Folder);
    };
    let Some(part) = Part::find(setting) else { return Place::Nowhere(Message::PlaceUnknown) };
    part.needs_user().map_or(Place::Windows(part), Place::Nowhere)
}

fn homes(old: &Pc, system: &SystemInfo) -> Homes {
    let [old, new] = [old.folder(HOME), Some(system.home.as_path())];
    let show = |home: Option<&Path>| home.map(|home| home.to_string_lossy().into_owned()).unwrap_or_default();
    Homes { old: show(old), new: show(new) }
}

/// Whether the copy can tell of every file that it is still intact.
fn can_be_checked(saved: &SavedItem, checksums: &Checksums) -> bool {
    let is_whole = |count| checksums.count_in(&saved.files) >= count;
    let is_listed = |filler: &Filler| checksums.of(&filler.source).is_some();
    saved.entry.checked_files.is_some_and(is_whole) && saved.fillers.iter().all(is_listed)
}

fn plan_item(mut saved: SavedItem, relocation: &Relocation, choices: &Choices) -> PlannedItem {
    if is_whole_profile(saved.entry.original_path.as_ref()) || saved.entry.setting.is_some() {
        saved.fillers.clear();
    }
    let size_bytes = size_of(&saved, &choices.keys);
    let SavedItem { entry, files, made_at, fillers } = saved;
    let category = entry.category();
    let root = root_of(&entry, &files);
    let id = entry.saved_in.to_string_lossy().into_owned();
    let chosen = choices.folder_for(&id, &entry.saved_in);
    let place = chosen.map_or_else(|| find_place(&entry, &root, relocation), Place::Folder);
    let (path, obstacle) = match &place {
        Place::Folder(folder) => (show_place(folder, &root, entry.original_path.as_ref()), None),
        Place::Windows(_) => (String::new(), None),
        Place::Nowhere(obstacle) => (entry.original_path.clone(), Some(obstacle.clone())),
    };
    let target = if let Place::Folder(folder) = &place { Some(folder.as_path()) } else { None };
    let is_filled = !fillers.is_empty() && fillers.len() == entry.not_copied.len();
    let open_app = target.filter(|_| category == Category::Browsers).and_then(find_open_app);
    let item = RestoreItem {
        id,
        category,
        title: title_of(&entry),
        title_is_private: entry.title_is_private,
        sensitive: entry.sensitive,
        size_bytes,
        old_path: entry.original_path,
        path,
        copied_at: show_time(made_at),
        obstacle,
        open_app: open_app.map(str::to_owned),
        is_complete: entry.complete || is_filled,
        is_encrypted: entry.is_encrypted,
        older_files: fillers.len(),
        is_setting: matches!(place, Place::Windows(_)),
    };
    let to_pair = |filler: Filler| Some((filler.source, target?.join(filler.inside)));
    let fillers = fillers.into_iter().filter_map(to_pair).collect();
    PlannedItem { item, source: files, place, fillers }
}

/// Drives that the items need and this PC does not have.
fn list_moved_drives(items: &[PlannedItem], relocation: &Relocation) -> Vec<MovedDrive> {
    let has_moved = |item: &&PlannedItem| {
        let drive = drive_of(item.item.old_path.as_ref())?;
        let folder = relocation.folder_for(&drive);
        item.target().filter(|target| is_same_or_inside(target, &folder)).map(|_| drive)
    };
    let drives: BTreeSet<_> = items.iter().filter_map(|item| has_moved(&item)).collect();
    let missing = drives.into_iter().filter(|drive| !stays_in_pc(drive, relocation.system));
    missing
        .map(|drive| MovedDrive { folder: relocation.folder_for(&drive).to_string_lossy().into_owned(), drive })
        .collect()
}

impl RestorePlan {
    /// Copies that are still locked are left out, and the report counts them.
    pub fn new(source: &Source, system: &SystemInfo, choices: &Choices) -> Self {
        let relocation = Relocation { old: &source.pc, new: &system.pc(), system, moved: &choices.moved };
        let open: Vec<_> = source.copies.iter().filter(|copy| choices.is_open(copy)).collect();
        let saved = choose_newest(&open, &choices.keys);
        let (lists, items): (Vec<_>, Vec<_>) = saved.items.into_iter().partition(|item| is_program_list(&item.entry));
        let program_list = lists.into_iter().map(|item| item.files.join(PROGRAM_LIST)).find(|list| list.is_file());
        let programs = program_list.as_deref().and_then(read_programs);
        let folders: Vec<_> = open.iter().map(|copy| copy.folder.clone()).collect();
        let checksums = Checksums::read(&folders);
        let has_checksums = items.iter().all(|item| can_be_checked(item, &checksums));
        let items: Vec<_> = items.into_iter().map(|item| plan_item(item, &relocation, choices)).collect();
        let report = RestoreReport {
            copy: source.describe(system.installed_at),
            drives: list_moved_drives(&items, &relocation),
            items: items.iter().map(|planned| planned.item.clone()).collect(),
            absent: saved.absent,
            replaced: Vec::new(),
            has_program_list: program_list.is_some(),
            programs: programs.map(|programs| programs.compare(&system.apps, system.winget.is_some())),
            has_checksums,
            locked_copies: choices.locked(source).count(),
        };
        Self {
            report,
            items,
            home: system.home.clone(),
            settings: SettingsPlace { source: system.settings.clone(), homes: homes(&source.pc, system) },
            copies: source.copy_folders(),
            folders,
            keys: choices.keys.clone(),
            program_list,
            winget: system.winget.clone(),
        }
    }

    /// Where the files of an item go. This is the only way from the interface to a path on the PC.
    pub fn place_of(&self, id: &str) -> Result<&Path, Message> {
        let item = self.items.iter().find(|planned| planned.item.id == id).ok_or(Message::NothingSelected)?;
        item.target().map(|_| Path::new(&item.item.path)).ok_or(Message::PlaceUnknown)
    }

    /// The folder of an item in the copy, for those who want to take the files by hand.
    pub fn saved_files_of(&self, id: &str) -> Result<&Path, Message> {
        let item = self.items.iter().find(|planned| planned.item.id == id);
        item.map(|item| item.source.as_path()).ok_or(Message::NothingSelected)
    }

    pub fn program_list(&self) -> Result<&Path, Message> {
        self.program_list.as_deref().ok_or(Message::NoLongerThere)
    }

    /// Installs programs of the old PC. Only those that the copy names can be chosen.
    pub fn install(
        &self,
        ids: &[String],
        is_cancelled: &AtomicBool,
        notify: &dyn Fn(InstallProgress),
    ) -> Result<(), Message> {
        let winget = self.winget.as_ref().ok_or(Message::WingetMissing)?;
        let known = self.report.programs.iter().flat_map(|report| &report.programs);
        let chosen: Vec<_> =
            known.map(|program| program.id.as_str()).filter(|id| ids.iter().any(|wanted| wanted == id)).collect();
        if chosen.is_empty() {
            return Err(Message::NothingSelected);
        }
        install_programs(winget, &chosen, is_cancelled, notify)
    }
}
