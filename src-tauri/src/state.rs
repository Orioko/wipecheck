use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};
use std::thread::sleep;
use std::time::{Duration, Instant};

use tauri::ipc::Channel;
use wipecheck_core::compare::Damage;
use wipecheck_core::model::{BackupSummary, SkippedLink};
use wipecheck_core::system::Pc;
use wipecheck_core::{Finding, LockedKey, Message, ScanResult};

use crate::awake::Awake;
use crate::last_copy::LastCopy;
use crate::restoring::Restoring;
use crate::settings::Settings;

pub fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Nothing else can start and the PC stays awake until this is dropped.
pub struct LongWork<'a> {
    _only_one: MutexGuard<'a, ()>,
    _awake: Awake,
}

/// Something is being written to a copy or out of it until this is dropped.
pub struct Saving<'a> {
    _long_work: LongWork<'a>,
    is_saving: &'a AtomicBool,
}

impl Drop for Saving<'_> {
    fn drop(&mut self) {
        self.is_saving.store(false, Ordering::Relaxed);
    }
}

#[derive(Default)]
pub struct AppState {
    /// Held while a scan runs or files are copied, because only one of them can run at a time.
    long_work: Mutex<()>,
    is_saving: AtomicBool,
    close_question: Mutex<Option<Channel<()>>>,
    findings: Mutex<Arc<Vec<Finding>>>,
    system_drive: Mutex<String>,
    pub is_scan_cancelled: AtomicBool,
    pub is_writing_cancelled: AtomicBool,
    backups: Mutex<Vec<PathBuf>>,
    guides: Mutex<Vec<PathBuf>>,
    links: Mutex<Vec<SkippedLink>>,
    settings: Mutex<Settings>,
    pc: Mutex<Pc>,
    lock: Mutex<Option<LockedKey>>,
    last_copy: Mutex<Option<LastCopy>>,
    /// Outlives the scans, because none of them reads the copies.
    damage: Mutex<Damage>,
    pub restoring: Restoring,
}

impl AppState {
    pub fn start_long_work(&self) -> Result<LongWork<'_>, Message> {
        let only_one = match self.long_work.try_lock() {
            Ok(guard) => guard,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return Err(Message::StillRunning),
        };
        Ok(LongWork { _only_one: only_one, _awake: Awake::start() })
    }

    pub fn start_saving(&self) -> Result<Saving<'_>, Message> {
        let long_work = self.start_long_work()?;
        self.is_saving.store(true, Ordering::Relaxed);
        Ok(Saving { _long_work: long_work, is_saving: &self.is_saving })
    }

    pub fn wait_for_long_work(&self, longest: Duration) {
        let started = Instant::now();
        while self.start_long_work().is_err() && started.elapsed() < longest {
            sleep(Duration::from_millis(50));
        }
    }

    /// Nobody is there to answer without a channel, and then the window closes at once.
    pub fn set_close_question(&self, channel: Option<Channel<()>>) {
        *lock(&self.close_question) = channel;
    }

    /// Returns `false` if nothing can be cut short or nobody can answer.
    pub fn ask_before_closing(&self) -> bool {
        let question = lock(&self.close_question);
        self.is_saving.load(Ordering::Relaxed) && question.as_ref().is_some_and(|channel| channel.send(()).is_ok())
    }

    pub fn findings(&self) -> Arc<Vec<Finding>> {
        lock(&self.findings).clone()
    }

    pub fn find(&self, id: &str) -> Result<Finding, Message> {
        let findings = self.findings();
        findings.iter().find(|finding| finding.item.id == id).cloned().ok_or(Message::NothingSelected)
    }

    /// The PC as the scan has seen it.
    pub fn pc(&self) -> Pc {
        lock(&self.pc).clone()
    }

    pub fn system_drive(&self) -> String {
        lock(&self.system_drive).clone()
    }

    pub fn set_scan(&self, scan: &ScanResult) {
        *lock(&self.findings) = Arc::new(scan.findings.clone());
        lock(&self.system_drive).clone_from(&scan.report.system_drive);
        lock(&self.pc).clone_from(&scan.pc);
        let last_copy = scan.copies.clone().zip(scan.compared.clone());
        self.set_last_copy(last_copy.map(|(copies, compared)| LastCopy { copies, compared }));
    }

    pub fn last_copy(&self) -> Result<LastCopy, Message> {
        lock(&self.last_copy).clone().ok_or(Message::NoCopyYet)
    }

    pub fn damage(&self) -> Damage {
        lock(&self.damage).clone()
    }

    pub fn set_damage(&self, damage: Damage) {
        *lock(&self.damage) = damage;
    }

    /// Its folders can be opened from now on.
    pub fn set_last_copy(&self, last_copy: Option<LastCopy>) {
        if let Some(LastCopy { copies, compared }) = &last_copy {
            let folders = compared.report.folders.iter().map(|folder| PathBuf::from(&folder.path));
            for folder in folders {
                lock(&self.guides).extend(copies.guide_of(&folder));
                lock(&self.backups).push(folder);
            }
            lock(&self.links).extend_from_slice(&compared.report.links);
        }
        *lock(&self.last_copy) = last_copy;
    }

    /// Finds a copy that this run of the program has made, so no other folder can be opened.
    pub fn find_backup(&self, folder: &str) -> Result<PathBuf, Message> {
        let is_wanted = |backup: &&PathBuf| backup.as_os_str() == folder;
        lock(&self.backups).iter().find(is_wanted).cloned().ok_or(Message::NoCopyYet)
    }

    /// Finds the page that explains how to put a copy back.
    pub fn find_guide(&self, folder: &str) -> Result<PathBuf, Message> {
        let is_wanted = |guide: &&PathBuf| guide.parent().is_some_and(|parent| parent.as_os_str() == folder);
        lock(&self.guides).iter().find(is_wanted).cloned().ok_or(Message::NoCopyYet)
    }

    pub fn add_guide(&self, guide: PathBuf) {
        lock(&self.guides).push(guide);
    }

    /// Finds the folder behind a link that a copy has left out.
    pub fn find_link_target(&self, link: &str) -> Result<PathBuf, Message> {
        let links = lock(&self.links);
        links.iter().find(|known| known.path == link).map(|known| (&known.target).into()).ok_or(Message::NoLongerThere)
    }

    pub fn add_backup(&self, summary: &BackupSummary) {
        lock(&self.backups).push(PathBuf::from(&summary.folder));
        lock(&self.links).extend_from_slice(&summary.links);
    }

    /// Closes the next copies. Only the memory of this run has it.
    pub fn lock(&self) -> Option<LockedKey> {
        lock(&self.lock).clone()
    }

    pub fn set_lock(&self, key: Option<LockedKey>) {
        *lock(&self.lock) = key;
    }

    pub fn settings(&self) -> Settings {
        lock(&self.settings).clone()
    }

    pub fn set_settings(&self, settings: Settings) {
        *lock(&self.settings) = settings;
    }
}
