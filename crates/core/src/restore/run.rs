use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use super::aside::Aside;
use super::bring::Bringing;
use super::checksums::Checksums;
use super::model::{DifferentFiles, FailedItem, RestoreSummary};
use super::plan::{PlannedItem, RestorePlan};
use super::profiles::{find_open_app, is_whole_profile};
use super::put::{PutOutcome, find_missing, put_back, put_files};
use super::source::is_in_copy;
use super::space::check_space;
use crate::backup::describe_failure;
use crate::files::monitor::CopyMonitor;
use crate::message::Message;
use crate::model::{BackupProgress, Category, FailedCopy};

const SHOWN_FILES: usize = 5;

pub struct Selected<'a> {
    pub planned: &'a PlannedItem,
    pub target: &'a Path,
}

fn refuse(id: &str, title: &Message, message: Message) -> FailedItem {
    let failure = FailedCopy { title: title.clone(), message, files: Vec::new(), file_count: 0 };
    FailedItem { id: id.to_owned(), is_final: false, failure }
}

fn sort_outcome(id: &str, title: &Message, outcome: PutOutcome, summary: &mut RestoreSummary) {
    let PutOutcome { failed, mut different } = outcome;
    if failed.is_empty() && different.is_empty() {
        summary.returned.push(id.to_owned());
        return;
    }
    let is_final = failed.iter().all(|file| matches!(file.error, Message::DamagedInCopy | Message::MissingInCopy));
    let describe = |count, error| Message::FilesNotReturned { count, error };
    if let Some(failure) = describe_failure(title, &failed, describe) {
        summary.failed.push(FailedItem { id: id.to_owned(), is_final, failure });
    }
    if !different.is_empty() {
        let file_count = different.len();
        different.truncate(SHOWN_FILES);
        summary.different.push(DifferentFiles { id: id.to_owned(), files: different, file_count });
    }
}

/// Puts the items with these ids back. `replaces` decides about files that differ from the saved ones: they stay, or
/// they move to a folder of their own.
pub fn restore(
    plan: &RestorePlan,
    ids: &[String],
    replaces: bool,
    is_cancelled: &AtomicBool,
    notify: &(dyn Fn(BackupProgress) + Sync),
) -> Result<RestoreSummary, Message> {
    let is_selected = |planned: &&PlannedItem| ids.contains(&planned.item.id);
    let to_selected = |planned| Some(Selected { planned, target: PlannedItem::target(planned)? });
    let selected: Vec<_> = plan.items.iter().filter(is_selected).filter_map(to_selected).collect();
    if selected.is_empty() {
        return Err(Message::NothingSelected);
    }
    check_space(&selected, &plan.keys, is_cancelled)?;

    let checksums = Checksums::read(&plan.folders);
    let aside = replaces.then(|| Aside::new(&plan.home));
    let total_bytes = selected.iter().map(|item| item.planned.item.size_bytes).sum();
    let mut copied_bytes = 0;
    let mut summary = RestoreSummary::default();
    for (done, Selected { planned, target }) in selected.iter().enumerate() {
        let PlannedItem { item, source, fillers, .. } = planned;
        let report = |copied_bytes| {
            let label = item.title.clone();
            notify(BackupProgress { label, done, total: selected.len(), copied_bytes, total_bytes });
        };
        report(copied_bytes);
        let is_profile = item.category == Category::Browsers;
        let find_user =
            || find_open_app(target).filter(|_| is_profile).map(|app| Message::AppStillOpen { app: app.into() });
        if let Some(message) = find_user() {
            summary.failed.push(refuse(&item.id, &item.title, message));
            continue;
        }
        if is_in_copy(target, &plan.copies) {
            summary.failed.push(refuse(&item.id, &item.title, Message::InsideCopy));
            continue;
        }
        let monitor = CopyMonitor::new(copied_bytes, is_cancelled, &report);
        let bringing = Bringing { checksums: &checksums, keys: &plan.keys, monitor: &monitor };
        let mut outcome = put_back(source, target, is_profile && is_whole_profile(target), aside.as_ref(), &bringing);
        outcome.join(put_files(fillers, aside.as_ref(), &bringing));
        outcome.join(find_missing(source, target, &checksums, &plan.keys));
        if monitor.is_cancelled() {
            break;
        }
        copied_bytes = monitor.copied();
        /* A program that was opened in the meantime writes over the files when it is closed. */
        match find_user() {
            Some(message) => summary.failed.push(refuse(&item.id, &item.title, message)),
            None => sort_outcome(&item.id, &item.title, outcome, &mut summary),
        }
    }
    let folders = aside.map(Aside::into_folders).unwrap_or_default();
    summary.replaced = folders.into_iter().map(|folder| folder.to_string_lossy().into_owned()).collect();
    summary.cancelled = is_cancelled.load(Ordering::Relaxed);
    Ok(summary)
}
