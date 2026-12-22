use std::sync::atomic::AtomicBool;

use wipecheck_core::system::SystemInfo;
use wipecheck_core::{ScanResult, SkippedFolders, scan};

pub fn scan_all(system: &SystemInfo) -> ScanResult {
    scan(system, &SkippedFolders::default(), &AtomicBool::new(false), &|_| {}).unwrap()
}
