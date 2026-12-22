//! A scan that was stopped half way knows nothing about the rest, so it must not return a report.

use std::sync::atomic::{AtomicBool, Ordering};

use tempfile::TempDir;
use wipecheck_core::sandbox::create_sandbox;
use wipecheck_core::{SkippedFolders, scan};

#[test]
fn a_cancelled_scan_returns_no_report_at_any_step() {
    let root = TempDir::new().unwrap();
    let system = create_sandbox(root.path()).unwrap();
    let mut total = 0;
    for stop_at in 0.. {
        let is_cancelled = AtomicBool::new(false);
        let result = scan(&system, &SkippedFolders::default(), &is_cancelled, &|progress| {
            if progress.done == stop_at {
                is_cancelled.store(true, Ordering::Relaxed);
            }
        });
        if !is_cancelled.load(Ordering::Relaxed) {
            assert!(result.is_some());
            break;
        }
        assert!(result.is_none(), "step {stop_at} let a report through");
        total = stop_at;
    }
    assert!(total > 10, "the scan has more steps than {total}");
}
