use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use wipecheck_core::Message;
use wipecheck_core::restore::{Choices, FoundCopy, RestorePlan, RestoreReport, Source};

use crate::state::lock;
use crate::system::{load_new_system, windows_installed_at};

struct Opened {
    source: Source,
    choices: Choices,
    plan: Arc<RestorePlan>,
}

/// The copies that the interface may choose from and the one that is open. Paths never come from the interface.
#[derive(Default)]
pub struct Restoring {
    known: Mutex<Vec<Source>>,
    opened: Mutex<Option<Opened>>,
    replaced: Mutex<Vec<PathBuf>>,
}

impl Restoring {
    pub fn remember(&self, sources: Vec<Source>) -> Vec<FoundCopy> {
        let found: Vec<_> = sources.iter().map(|source| source.describe(windows_installed_at())).collect();
        let mut known = lock(&self.known);
        known.retain(|source| found.iter().all(|copy| copy.id != source.id()));
        known.extend(sources);
        found
    }

    fn open(&self, source: Source, choices: Choices) -> Result<RestoreReport, Message> {
        let plan = RestorePlan::new(&source, &load_new_system()?, &choices);
        let replaced = lock(&self.replaced).iter().map(|folder| folder.to_string_lossy().into_owned()).collect();
        let report = RestoreReport { replaced, ..plan.report.clone() };
        *lock(&self.opened) = Some(Opened { source, choices, plan: Arc::new(plan) });
        Ok(report)
    }

    pub fn choose(&self, id: &str, password: Option<String>) -> Result<RestoreReport, Message> {
        let source = lock(&self.known).iter().find(|source| source.id() == id).cloned();
        let source = source.ok_or(Message::NoCopyHere)?;
        let mut choices = Choices::default();
        if let Some(password) = password {
            choices.unlock(&source, password)?;
        }
        self.open(source, choices)
    }

    fn opened(&self) -> Result<(Source, Choices), Message> {
        let opened = lock(&self.opened);
        opened.as_ref().map(|opened| (opened.source.clone(), opened.choices.clone())).ok_or(Message::NoCopyHere)
    }

    pub fn unlock(&self, password: String) -> Result<RestoreReport, Message> {
        let (source, mut choices) = self.opened()?;
        choices.unlock(&source, password)?;
        self.open(source, choices)
    }

    /// Looks at the PC again, because the user could have installed or closed a program.
    pub fn check_again(&self) -> Result<RestoreReport, Message> {
        let (source, choices) = self.opened()?;
        self.open(source, choices)
    }

    /// Sends the files of a drive that this PC does not have to another folder.
    pub fn move_drive(&self, drive: String, folder: PathBuf) -> Result<RestoreReport, Message> {
        let (source, mut choices) = self.opened()?;
        source.check_folder(&folder, &load_new_system()?)?;
        choices.moved.insert(drive, folder);
        self.open(source, choices)
    }

    /// Sends one item to a folder of its own, for example if its program is not on this PC.
    pub fn move_item(&self, id: String, folder: PathBuf) -> Result<RestoreReport, Message> {
        let (source, mut choices) = self.opened()?;
        source.check_folder(&folder, &load_new_system()?)?;
        choices.folders.insert(id, folder);
        self.open(source, choices)
    }

    pub fn plan(&self) -> Result<Arc<RestorePlan>, Message> {
        lock(&self.opened).as_ref().map(|opened| opened.plan.clone()).ok_or(Message::NoCopyHere)
    }

    pub fn copy_folder(&self) -> Result<PathBuf, Message> {
        self.opened().map(|(source, _)| source.folder)
    }

    pub fn add_replaced(&self, folders: &[String]) {
        lock(&self.replaced).extend(folders.iter().map(PathBuf::from));
    }

    pub fn find_replaced(&self, folder: &str) -> Result<PathBuf, Message> {
        let is_wanted = |known: &&PathBuf| known.as_path() == Path::new(folder);
        lock(&self.replaced).iter().find(is_wanted).cloned().ok_or(Message::NoLongerThere)
    }
}
