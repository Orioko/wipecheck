use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use super::destination::check_destination;
use super::folder::COPY;
use super::folder::create_folder;
use super::manifest::Manifest;
use super::programs::save_programs;
use super::settings::save_settings;
use crate::files::copy::{CopyOutcome, copy_paths};
use crate::files::monitor::CopyMonitor;
use crate::finding::{CopyPlan, Finding};
use crate::message::Message;
use crate::model::{BackupProgress, BackupSummary, FailedCopy, FailedFile};
use crate::system::Pc;
use crate::vault::{Key, LockedKey};

const SHOWN_FILES: usize = 5;

/// The names of programs are no secret, as the names of files.
fn run_plan(plan: &CopyPlan, target: &Path, key: Option<&Key>, monitor: &CopyMonitor) -> CopyOutcome {
    match plan {
        CopyPlan::Paths { root, paths, exclude } => copy_paths(root, paths, exclude, target, key, monitor),
        CopyPlan::Programs(list) => save_programs(list, target, monitor),
        CopyPlan::Settings { source, part } => save_settings(source, *part, target, key, monitor),
    }
}

pub fn describe_failure(
    title: &Message,
    not_copied: &[FailedFile],
    describe: impl Fn(u64, Box<Message>) -> Message,
) -> Option<FailedCopy> {
    let first = not_copied.first()?;
    Some(FailedCopy {
        title: title.clone(),
        message: describe(not_copied.len() as u64, Box::new(first.error.clone())),
        files: not_copied.iter().take(SHOWN_FILES).map(|file| file.path.clone()).collect(),
        file_count: not_copied.len(),
    })
}

/// Without a lock the files of the copy are not encrypted.
pub fn create_backup(
    findings: &[&Finding],
    pc: &Pc,
    destination: &str,
    lock: Option<&LockedKey>,
    is_cancelled: &AtomicBool,
    notify: &(dyn Fn(BackupProgress) + Sync),
) -> Result<BackupSummary, Message> {
    let destination = check_destination(destination, findings)?;
    let folder = create_folder(&destination, COPY)?;

    let with_plan: Vec<_> = findings.iter().copied().filter(|finding| finding.copy.is_some()).collect();
    let mut manifest = Manifest::start(&folder, pc, lock, with_plan.iter().copied())?;
    let planned: Vec<_> = with_plan.iter().filter_map(|found| Some((&found.item, found.copy.as_ref()?))).collect();
    let total_bytes = planned.iter().filter_map(|(item, _)| item.size_bytes).sum();
    let mut copied_bytes = 0;
    let mut failed = Vec::new();
    let mut links = Vec::new();
    let mut places = BTreeMap::new();
    let mut saved = Vec::new();
    for (done, (item, plan)) in planned.iter().enumerate() {
        let report = |copied_bytes| {
            let label = item.title.clone();
            notify(BackupProgress { label, done, total: planned.len(), copied_bytes, kept_bytes: 0, total_bytes });
        };
        report(copied_bytes);
        let monitor = CopyMonitor::new(copied_bytes, is_cancelled, &report);
        let outcome = run_plan(plan, &manifest.target(done), lock.map(|lock| &lock.key), &monitor);
        if monitor.is_cancelled() {
            break;
        }
        let bytes = monitor.copied() - copied_bytes;
        copied_bytes += bytes;
        let failure =
            describe_failure(&item.title, &outcome.failed, |count, error| Message::FilesNotCopied { count, error });
        links.extend(outcome.links.iter().cloned());
        places.insert(item.id.clone(), manifest.place(done).to_owned());
        manifest.finish(done, outcome, bytes)?;
        match failure {
            Some(failure) => failed.push(failure),
            None => saved.push(item.id.clone()),
        }
    }
    Ok(BackupSummary {
        folder: folder.to_string_lossy().into_owned(),
        saved,
        failed,
        places,
        links,
        is_encrypted: manifest.is_encrypted(),
        has_program: false,
        cancelled: is_cancelled.load(Ordering::Relaxed),
    })
}
