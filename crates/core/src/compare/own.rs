use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use super::check::has_whole_key;
use super::content::Reading;
use super::damage::Damage;
use super::item::{Differences, find_differences};
use super::model::{ChangedItem, ComparedFolder, Comparison};
use super::settings::list_changed;
use super::version::Version;
use crate::backup::{Entry, PROGRAM, PROGRAM_LIST};
use crate::files::probe::list_files;
use crate::finding::{CopyPlan, Finding};
use crate::message::Message;
use crate::model::SkippedLink;
use crate::restore::{
    Choices, Identity, SavedCopy, SavedItem, Source, choose_newest, identity_of, show_time, sources_of,
};
use crate::system::Pc;

const SHOWN_FILES: usize = 5;

/// Copies that this Windows has made. Those of another one hold other files, even if the paths are the same.
#[derive(Clone, Debug)]
pub struct OwnCopies {
    /// One for every folder with copies, because only copies of the same folder come back together. The one with the
    /// newest copy is the first.
    sources: Vec<Source>,
    choices: Choices,
}

/// The answer for the user and where the saved items are.
#[derive(Clone, Debug)]
pub struct Compared {
    pub report: Comparison,
    pub places: Vec<SavedPlace>,
}

#[derive(Clone, Debug)]
pub struct SavedPlace {
    pub id: String,
    /// Folders and files of the copies. The first one is the folder of the item.
    pub paths: Vec<PathBuf>,
    /// How many of its files the list of checksums has to name.
    pub listed: Option<usize>,
}

impl Compared {
    /// Takes over what checks have found earlier.
    pub fn note_damage(&mut self, damage: &Damage) {
        self.report.damaged = damage.list_items(&self.places);
    }
}

/// How a copy stands to an item of the report.
enum Match {
    Same(SavedPlace, Vec<SkippedLink>),
    Different(Vec<PathBuf>),
}

struct Known<'a> {
    source: &'a Source,
    items: HashMap<Identity, SavedItem>,
}

fn find_guide(copy: &Path) -> Option<PathBuf> {
    list_files(copy).into_iter().find(|file| file.extension().is_some_and(|ending| ending == "html"))
}

fn compare_item(plan: &CopyPlan, item: &SavedItem, source: &Source, reading: &Reading) -> Differences {
    match plan {
        CopyPlan::Paths { paths, exclude, .. } => {
            let version = Version::new(item, &source.copies, reading);
            find_differences(paths, exclude, &version, reading.is_cancelled)
        }
        CopyPlan::Programs(list) => {
            let file = item.files.join(PROGRAM_LIST);
            let is_same = fs::read(&file).is_ok_and(|saved| saved == list.text.as_bytes());
            Differences { files: if is_same { Vec::new() } else { vec![file] }, ..Differences::default() }
        }
        CopyPlan::Settings { source, part } => {
            Differences { files: list_changed(source, *part, &item.files, reading.keys), ..Differences::default() }
        }
    }
}

/// The first folder with copies that has the item as it is. Otherwise the first that has it at all.
fn match_item(finding: &Finding, known: &[Known], reading: &Reading) -> Option<Match> {
    let plan = finding.copy.as_ref()?;
    let identity = identity_of(&Entry::of(finding, false));
    let mut different = None;
    for Known { source, items } in known {
        let Some(item) = items.get(&identity) else { continue };
        let Differences { files, links } = compare_item(plan, item, source, reading);
        if files.is_empty() {
            let paths = [item.files.clone()].into_iter().chain(item.fillers.iter().map(|one| one.source.clone()));
            let listed = item.entry.checked_files;
            let place = SavedPlace { id: finding.item.id.clone(), paths: paths.collect(), listed };
            return Some(Match::Same(place, links));
        }
        different.get_or_insert(Match::Different(files));
    }
    different
}

impl OwnCopies {
    /// `places` are copies and folders with copies. Nothing if none of the copies is of this Windows.
    pub fn find(pc: &Pc, places: &[PathBuf]) -> Option<Self> {
        let sources = sources_of(pc, places);
        (!sources.is_empty()).then(|| Self { sources, choices: Choices::default() })
    }

    /// Opens every copy that the password fits, so its content can be compared too.
    pub fn unlock(&mut self, password: &str) -> Result<(), Message> {
        let locked = self.sources.iter().filter(|source| self.choices.locked(source).next().is_some());
        let locked: Vec<_> = locked.cloned().collect();
        let attempts = locked.iter().map(|source| self.choices.unlock(source, password.to_owned()));
        /* A copy that has opened is the best answer, and a wrong password says more than a damaged key. */
        let rank = |answer: &Result<(), Message>| match answer {
            Ok(()) => 0,
            Err(Message::WrongPassword) => 1,
            Err(_) => 2,
        };
        attempts.min_by_key(rank).unwrap_or(Err(Message::NoCopyHere))
    }

    pub fn compare(&self, findings: &[Finding], is_cancelled: &AtomicBool) -> Compared {
        let know = |source| Known { source, items: self.index(source) };
        let known: Vec<_> = self.sources.iter().map(know).collect();
        let reading = Reading::new(&self.choices.keys, is_cancelled);
        let (mut saved, mut links, mut changed) = (Vec::new(), Vec::new(), Vec::new());
        for finding in findings {
            match match_item(finding, &known, &reading) {
                Some(Match::Same(place, outside)) => {
                    saved.push(place);
                    links.extend(outside);
                }
                Some(Match::Different(files)) => changed.push(ChangedItem {
                    id: finding.item.id.clone(),
                    file_count: files.len(),
                    files: files.iter().take(SHOWN_FILES).map(|file| file.to_string_lossy().into_owned()).collect(),
                }),
                None => {}
            }
        }
        let newest = &self.sources[0];
        let report = Comparison {
            created_at: newest.copies.first().map(|copy| show_time(copy.made_at)).unwrap_or_default(),
            folder: newest.folder.to_string_lossy().into_owned(),
            folders: self.list_used(&saved),
            saved: saved.iter().map(|place| place.id.clone()).collect(),
            links,
            damaged: Vec::new(),
            changed,
            is_locked: known.iter().flat_map(|known| known.items.values()).any(|item| self.is_locked(item)),
        };
        Compared { report, places: saved }
    }

    fn is_locked(&self, item: &SavedItem) -> bool {
        item.entry.is_encrypted && self.choices.keys.of_copy(&item.files).is_none()
    }

    /// Nobody can open an encrypted copy without its key, so what is in it does not count.
    fn index(&self, source: &Source) -> HashMap<Identity, SavedItem> {
        let copies: Vec<_> =
            source.copies.iter().filter(|copy| !copy.is_encrypted || has_whole_key(&copy.folder)).collect();
        let items = choose_newest(&copies, &self.choices.keys).items.into_iter();
        items.filter(|item| !item.entry.is_cut_short()).map(|item| (identity_of(&item.entry), item)).collect()
    }

    /// The copies that hold the saved items.
    fn list_used(&self, saved: &[SavedPlace]) -> Vec<ComparedFolder> {
        let used: BTreeSet<_> = saved.iter().flat_map(|place| &place.paths).collect();
        let copies = self.sources.iter().flat_map(|source| &source.copies);
        let copies = copies.filter(|copy| used.iter().any(|path| path.starts_with(&copy.folder)));
        let describe = |SavedCopy { folder, is_encrypted, .. }: &SavedCopy| {
            let around = folder.parent().unwrap_or(folder);
            ComparedFolder {
                path: folder.to_string_lossy().into_owned(),
                destination: around.to_string_lossy().into_owned(),
                is_encrypted: *is_encrypted,
                has_guide: find_guide(folder).is_some(),
                has_program: around.join(PROGRAM).is_file(),
            }
        };
        copies.map(describe).collect()
    }

    /// The page in a copy that says how to put the files back.
    pub fn guide_of(&self, copy: &Path) -> Option<PathBuf> {
        let mut copies = self.sources.iter().flat_map(|source| &source.copies);
        copies.find(|known| known.folder == copy).and_then(|known| find_guide(&known.folder))
    }
}
