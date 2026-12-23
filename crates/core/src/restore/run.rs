use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use super::aside::Aside;
use super::bring::Bringing;
use super::checksums::Checksums;
use super::model::{DifferentFiles, FailedItem, RestoreItem, RestoreSummary};
use super::plan::{Place, PlannedItem, RestorePlan};
use super::profiles::{find_open_app, is_whole_profile};
use super::put::{PutOutcome, find_missing, put_back, put_files};
use super::settings::put_settings;
use super::source::is_in_copy;
use super::space::check_space;
use crate::backup::describe_failure;
use crate::files::monitor::CopyMonitor;
use crate::message::Message;
use crate::model::{BackupProgress, Category, FailedCopy};

const SHOWN_FILES: usize = 5;

/// An item whose files need space on a drive.
pub struct Selected<'a> {
    pub planned: &'a PlannedItem,
    pub target: &'a Path,
}

fn refuse(id: &str, title: &Message, message: Message) -> FailedItem {
    let failure = FailedCopy { title: title.clone(), message, files: Vec::new(), file_count: 0 };
    FailedItem { id: id.to_owned(), is_final: false, failure }
}

fn sort_outcome(item: &RestoreItem, outcome: PutOutcome, summary: &mut RestoreSummary) {
    let PutOutcome { failed, mut different } = outcome;
    let RestoreItem { id, title, is_setting, .. } = item;
    if failed.is_empty() && different.is_empty() {
        summary.returned.push(id.to_owned());
        return;
    }
    let is_final = failed.iter().all(|file| matches!(file.error, Message::DamagedInCopy | Message::MissingInCopy));
    let describe = |count, error| match is_setting {
        true => Message::SettingsNotReturned { count, error },
        false => Message::FilesNotReturned { count, error },
    };
    if let Some(failure) = describe_failure(title, &failed, describe) {
        summary.failed.push(FailedItem { id: id.clone(), is_final, failure });
    }
    if !different.is_empty() {
        let file_count = different.len();
        different.truncate(SHOWN_FILES);
        summary.different.push(DifferentFiles { id: id.clone(), files: different, file_count });
    }
}

/// An error if nothing can be put there now.
fn put_into_folder(
    planned: &PlannedItem,
    target: &Path,
    plan: &RestorePlan,
    aside: Option<&Aside>,
    bringing: &Bringing,
) -> Result<PutOutcome, Message> {
    let PlannedItem { item, source, fillers, .. } = planned;
    let is_profile = item.category == Category::Browsers;
    let check_user = || match find_open_app(target).filter(|_| is_profile) {
        Some(app) => Err(Message::AppStillOpen { app: app.into() }),
        None => Ok(()),
    };
    check_user()?;
    if is_in_copy(target, &plan.copies) {
        return Err(Message::InsideCopy);
    }
    let mut outcome = put_back(source, target, is_profile && is_whole_profile(target), aside, bringing);
    outcome.join(put_files(fillers, aside, bringing));
    outcome.join(find_missing(source, target, bringing.checksums, bringing.keys));
    /* A program that was opened in the meantime writes over the files when it is closed. */
    check_user().map(|()| outcome)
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
    let is_selected =
        |planned: &&PlannedItem| ids.contains(&planned.item.id) && !matches!(planned.place, Place::Nowhere(_));
    let selected: Vec<_> = plan.items.iter().filter(is_selected).collect();
    if selected.is_empty() {
        return Err(Message::NothingSelected);
    }
    let with_folders = selected.iter().filter_map(|planned| Some(Selected { planned, target: planned.target()? }));
    check_space(&with_folders.collect::<Vec<_>>(), &plan.keys, is_cancelled)?;

    let checksums = Checksums::read(&plan.folders);
    let aside = replaces.then(|| Aside::new(&plan.home));
    let total_bytes = selected.iter().map(|planned| planned.item.size_bytes).sum();
    let mut copied_bytes = 0;
    let kept_bytes = AtomicU64::new(0);
    let mut summary = RestoreSummary::default();
    for (done, planned) in selected.iter().enumerate() {
        let PlannedItem { item, source, place, .. } = planned;
        let report = |copied_bytes| {
            let (label, kept_bytes) = (item.title.clone(), kept_bytes.load(Ordering::Relaxed));
            notify(BackupProgress { label, done, total: selected.len(), copied_bytes, kept_bytes, total_bytes });
        };
        report(copied_bytes);
        let monitor = CopyMonitor::new(copied_bytes, is_cancelled, &report);
        let bringing = Bringing { checksums: &checksums, keys: &plan.keys, monitor: &monitor, kept_bytes: &kept_bytes };
        let outcome = match place {
            Place::Folder(target) => put_into_folder(planned, target, plan, aside.as_ref(), &bringing),
            Place::Windows(part) => Ok(put_settings(*part, source, &plan.settings, aside.as_ref(), &bringing)),
            Place::Nowhere(obstacle) => Err(obstacle.clone()),
        };
        if monitor.is_cancelled() {
            break;
        }
        copied_bytes = monitor.copied();
        match outcome {
            Ok(outcome) => sort_outcome(item, outcome, &mut summary),
            Err(message) => summary.failed.push(refuse(&item.id, &item.title, message)),
        }
    }
    let folders = aside.map(Aside::into_folders).unwrap_or_default();
    summary.replaced = folders.into_iter().map(|folder| folder.to_string_lossy().into_owned()).collect();
    summary.cancelled = is_cancelled.load(Ordering::Relaxed);
    Ok(summary)
}
