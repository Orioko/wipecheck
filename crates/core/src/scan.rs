use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use chrono::Utc;
use rayon::prelude::*;

use crate::context::{Detector, ScanContext};
use crate::detectors::{FOLDER_DETECTORS, SPECIFIC_DETECTORS};
use crate::files::paths::is_same_or_inside;
use crate::finding::Finding;
use crate::model::{Category, Progress, ScanReport};
use crate::system::SystemInfo;
use crate::tree::find_in_tree;

const CLAIMING_CATEGORIES: [Category; 3] = [Category::Code, Category::Notes, Category::Games];
const DESTINATION_FOLDER: &str = "wipecheck-backup";

pub struct ScanResult {
    pub report: ScanReport,
    pub findings: Vec<Finding>,
}

struct ProgressCounter<'a> {
    done: Mutex<usize>,
    total: usize,
    notify: &'a (dyn Fn(Progress) + Sync),
}

impl ProgressCounter<'_> {
    fn finish(&self, label: &str) {
        let mut done = self.done.lock().unwrap_or_else(PoisonError::into_inner);
        *done += 1;
        (self.notify)(Progress { label: label.to_owned(), done: *done, total: self.total });
    }
}

fn run_detectors(detectors: &[Detector], context: &ScanContext, counter: &ProgressCounter) -> Vec<Finding> {
    let run = |detector: &Detector| {
        let findings = (detector.detect)(context);
        counter.finish(detector.label);
        findings
    };
    detectors.par_iter().flat_map_iter(run).collect()
}

fn scan_roots(system: &SystemInfo) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = system.drives.iter().map(|drive| drive.root.clone()).collect();
    if !roots.iter().any(|root| is_same_or_inside(&system.home, root)) {
        roots.push(system.home.clone());
    }
    roots
}

fn suggest_destination(system: &SystemInfo) -> String {
    let system_root = PathBuf::from(format!("{}\\", system.system_drive));
    let others = system.drives.iter().filter(|drive| drive.root != system_root);
    let roomiest = others.max_by_key(|drive| drive.free_bytes);
    roomiest.map_or_else(String::new, |drive| drive.root.join(DESTINATION_FOLDER).to_string_lossy().into_owned())
}

pub fn scan(system: &SystemInfo, notify: &(dyn Fn(Progress) + Sync)) -> ScanResult {
    let started = Instant::now();
    let created_at = Utc::now().to_rfc3339();
    let total = 1 + SPECIFIC_DETECTORS.len() + FOLDER_DETECTORS.len();
    notify(Progress { label: "Walking through your drives".to_owned(), done: 0, total });

    let counter = ProgressCounter { done: Mutex::new(0), total, notify };
    let problems = Mutex::new(Vec::new());
    let tree = find_in_tree(&scan_roots(system), system);
    counter.finish("Folders on your drives");

    let mut context = ScanContext { system, tree: &tree, claimed_paths: Vec::new(), problems: &problems };
    let mut findings = run_detectors(&SPECIFIC_DETECTORS, &context, &counter);
    let claiming = findings.iter().filter(|finding| CLAIMING_CATEGORIES.contains(&finding.item.category));
    context.claimed_paths = claiming.map(|finding| Path::new(&finding.item.path).to_owned()).collect();
    findings.extend(run_detectors(&FOLDER_DETECTORS, &context, &counter));

    let report = ScanReport {
        created_at,
        duration_ms: started.elapsed().as_millis() as u64,
        system_drive: system.system_drive.clone(),
        suggested_destination: suggest_destination(system),
        items: findings.iter().map(|finding| finding.item.clone()).collect(),
        problems: problems.into_inner().unwrap_or_else(PoisonError::into_inner),
    };
    ScanResult { report, findings }
}
