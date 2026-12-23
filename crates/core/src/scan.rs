use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use chrono::Utc;
use rayon::prelude::*;

use crate::backup::check_drive;
use crate::compare::{Compared, Damage, OwnCopies};
use crate::context::{Detector, ScanContext};
use crate::detectors::{FOLDER_DETECTORS, SPECIFIC_DETECTORS};
use crate::files::paths::is_same_or_inside;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::{Category, Progress, ScanReport};
use crate::skip::SkippedFolders;
use crate::system::{Pc, SystemInfo};
use crate::tree::{TreeFindings, find_in_tree};

pub struct ScanResult {
    pub report: ScanReport,
    pub findings: Vec<Finding>,
    pub pc: Pc,
    /// Copies that this Windows has made earlier.
    pub copies: Option<OwnCopies>,
    pub compared: Option<Compared>,
}

impl ScanResult {
    /// Takes over what checks of the copies have found before this scan.
    pub fn note_damage(&mut self, damage: &Damage) {
        if let Some(compared) = &mut self.compared {
            compared.note_damage(damage);
            self.report.comparison = Some(compared.report.clone());
        }
    }
}

struct ProgressCounter<'a> {
    done: Mutex<usize>,
    total: usize,
    notify: &'a (dyn Fn(Progress) + Sync),
}

impl ProgressCounter<'_> {
    fn finish(&self, label: Message) {
        let mut done = self.done.lock().unwrap_or_else(PoisonError::into_inner);
        *done += 1;
        (self.notify)(Progress { label, done: *done, total: self.total });
    }
}

fn run_detectors(detectors: &[Detector], context: &ScanContext, counter: &ProgressCounter) -> Vec<Finding> {
    let run = |detector: &Detector| {
        let findings = if context.is_cancelled() { Vec::new() } else { (detector.detect)(context) };
        counter.finish(detector.label.clone());
        findings.into_iter().filter_map(|finding| context.skipped.apply(finding))
    };
    detectors.par_iter().flat_map_iter(run).collect()
}

fn scan_roots(system: &SystemInfo, skipped: &SkippedFolders) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = system.drives.iter().map(|drive| drive.root.clone()).collect();
    roots.retain(|root| !skipped.covers(root));
    if !skipped.covers(&system.home) && !roots.iter().any(|root| is_same_or_inside(&system.home, root)) {
        roots.push(system.home.clone());
    }
    roots
}

/// The drive with Windows is either wiped or left behind, so a copy on it saves nothing.
fn copy_places(system: &SystemInfo, tree: &TreeFindings) -> Vec<PathBuf> {
    let found = tree.copies.iter().filter(|copy| check_drive(copy, &system.system_drive).is_ok());
    system.copy_places.iter().chain(found).cloned().collect()
}

/// Returns nothing if it was cancelled, because a part of a report looks as if the rest were safe.
pub fn scan(
    system: &SystemInfo,
    skipped: &SkippedFolders,
    is_cancelled: &AtomicBool,
    notify: &(dyn Fn(Progress) + Sync),
) -> Option<ScanResult> {
    let started = Instant::now();
    let created_at = Utc::now().to_rfc3339();
    let total = 2 + SPECIFIC_DETECTORS.len() + FOLDER_DETECTORS.len();
    notify(Progress { label: Message::CheckDrives, done: 0, total });

    let counter = ProgressCounter { done: Mutex::new(0), total, notify };
    let problems = Mutex::new(Vec::new());
    let tree = find_in_tree(&scan_roots(system, skipped), system, skipped, is_cancelled);
    counter.finish(Message::CheckFolders);

    let mut context = ScanContext {
        system,
        tree: &tree,
        skipped,
        claimed_paths: Vec::new(),
        browser_profiles: Vec::new(),
        problems: &problems,
        is_cancelled,
    };
    for drive in system.closed_drives.iter().filter(|drive| !skipped.covers(drive)) {
        context.report_problem(drive, Message::DriveClosed);
    }
    let mut findings = run_detectors(&SPECIFIC_DETECTORS, &context, &counter);
    context.claimed_paths = findings.iter().flat_map(Finding::listed_paths).collect();
    let browsers = findings.iter().filter(|finding| finding.item.category == Category::Browsers);
    context.browser_profiles = browsers.flat_map(Finding::listed_paths).collect();
    findings.extend(run_detectors(&FOLDER_DETECTORS, &context, &counter));
    let pc = system.pc();
    let copies = OwnCopies::find(&pc, &copy_places(system, &tree));
    let compared = copies.as_ref().map(|copies| copies.compare(&findings, is_cancelled));
    counter.finish(Message::CheckLastCopy);
    if is_cancelled.load(Ordering::Relaxed) {
        return None;
    }

    let report = ScanReport {
        created_at,
        duration_ms: started.elapsed().as_millis() as u64,
        system_drive: system.system_drive.clone(),
        beside_windows: system.beside_windows.clone(),
        unknown_disks: system.unknown_disks.clone(),
        windows_bytes: system.windows_bytes,
        items: findings.iter().map(|finding| finding.item.clone()).collect(),
        problems: problems.into_inner().unwrap_or_else(PoisonError::into_inner),
        skipped: skipped.names(),
        comparison: compared.as_ref().map(|compared| compared.report.clone()),
    };
    Some(ScanResult { report, findings, pc, copies, compared })
}
