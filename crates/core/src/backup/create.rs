use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use super::destination::check_destination;
use super::folder::create_folder;
use super::manifest::Manifest;
use crate::files::copy::{CopyOutcome, copy_paths};
use crate::files::monitor::CopyMonitor;
use crate::finding::{CopyPlan, Finding};
use crate::message::Message;
use crate::model::{BackupProgress, BackupSummary, FailedCopy, FailedFile};

const SHOWN_FILES: usize = 5;

fn save_text(content: &str, target: &Path, file_name: &str) -> CopyOutcome {
    let file = target.join(file_name);
    let written = fs::create_dir_all(target).and_then(|()| fs::write(&file, content));
    let failed =
        written.err().map(|error| FailedFile { path: file.to_string_lossy().into_owned(), error: error.into() });
    CopyOutcome { failed: failed.into_iter().collect(), ..CopyOutcome::default() }
}

fn run_plan(plan: &CopyPlan, target: &Path, monitor: &CopyMonitor) -> CopyOutcome {
    match plan {
        CopyPlan::Paths { root, paths, exclude } => copy_paths(root, paths, exclude, target, monitor),
        CopyPlan::Text { file_name, content } => save_text(content, target, file_name),
    }
}

fn describe_failure(title: &Message, not_copied: &[FailedFile]) -> Option<FailedCopy> {
    let first = not_copied.first()?;
    Some(FailedCopy {
        title: title.clone(),
        message: Message::FilesNotCopied { count: not_copied.len() as u64, error: Box::new(first.error.clone()) },
        files: not_copied.iter().take(SHOWN_FILES).map(|file| file.path.clone()).collect(),
        file_count: not_copied.len(),
    })
}

pub fn create_backup(
    findings: &[&Finding],
    destination: &str,
    is_cancelled: &AtomicBool,
    notify: &(dyn Fn(BackupProgress) + Sync),
) -> Result<BackupSummary, Message> {
    let destination = check_destination(destination, findings)?;
    let folder = create_folder(&destination)?;

    let planned: Vec<_> = findings.iter().filter_map(|found| Some((&found.item, found.copy.as_ref()?))).collect();
    let mut manifest = Manifest::start(&folder, planned.iter().map(|(item, _)| *item))?;
    let total_bytes = planned.iter().filter_map(|(item, _)| item.size_bytes).sum();
    let mut copied_bytes = 0;
    let mut failed = Vec::new();
    let mut links = Vec::new();
    let mut places = BTreeMap::new();
    let mut saved = Vec::new();
    for (done, (item, plan)) in planned.iter().enumerate() {
        let report = |copied_bytes| {
            let label = item.title.clone();
            notify(BackupProgress { label, done, total: planned.len(), copied_bytes, total_bytes });
        };
        report(copied_bytes);
        let monitor = CopyMonitor::new(copied_bytes, is_cancelled, &report);
        let outcome = run_plan(plan, &manifest.target(done), &monitor);
        if monitor.is_cancelled() {
            break;
        }
        copied_bytes = monitor.copied();
        let failure = describe_failure(&item.title, &outcome.failed);
        links.extend(outcome.links.iter().cloned());
        places.insert(item.id.clone(), manifest.place(done).to_owned());
        manifest.finish(done, outcome)?;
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
        cancelled: is_cancelled.load(Ordering::Relaxed),
    })
}
