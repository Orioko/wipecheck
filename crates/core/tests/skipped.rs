//! Folders that the user asked to skip.

mod common;

use std::fs;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::sync::atomic::AtomicBool;

use common::{long_path, save};
use tempfile::TempDir;
use wipecheck_core::sandbox::create_sandbox;
use wipecheck_core::{Finding, ScanResult, SkippedFolders, scan};

struct Scanned {
    _guard: TempDir,
    root: PathBuf,
    result: ScanResult,
}

static SCANNED: LazyLock<Scanned> = LazyLock::new(|| {
    let guard = TempDir::new().unwrap();
    let root = long_path(&guard);
    let system = create_sandbox(&root).unwrap();
    let home = &system.home;
    fs::create_dir_all(home.join(r"Desktop\Movies")).unwrap();
    fs::write(home.join(r"Desktop\Movies\one.mkv"), vec![0; 5_000]).unwrap();
    let skipped =
        [r"projects\shop-api", r"projects\notes-app\src", r"desktop\MOVIES", "Second Brain", "Saved Games", ".claude"];
    let skipped = SkippedFolders::new(skipped.map(|folder| home.join(folder)).to_vec());
    fs::create_dir_all(home.join(r"projects\notes-app\src")).unwrap();
    fs::write(home.join(r"projects\notes-app\src\big.bin"), vec![0; 700_000]).unwrap();
    Scanned { _guard: guard, result: scan(&system, &skipped, &AtomicBool::new(false), &|_| {}).unwrap(), root }
});

fn find(title: &str) -> Option<&'static Finding> {
    SCANNED.result.findings.iter().find(|finding| finding.item.title.to_string() == title)
}

#[test]
fn nothing_from_a_skipped_folder_is_listed() {
    for title in ["shop-api", "Second Brain", "Hollow Knight", "Claude Code history"] {
        assert!(find(title).is_none(), "{title}");
    }
    assert!(find("tiny-game").is_some());
}

#[test]
fn a_skipped_folder_is_left_out_of_the_size_and_the_copy_of_its_parent() {
    let desktop = find("Desktop").unwrap();
    assert_eq!(desktop.item.size_bytes, Some(320_000));
    let copy = save(desktop, &SCANNED.root);
    assert!(copy.join("tax-2026.pdf").is_file());
    assert!(!copy.join("Movies").exists());

    let repo = find("notes-app").unwrap();
    let findings = SCANNED.result.findings.iter();
    let code = findings.filter(|finding| finding.item.path == repo.item.path).max_by_key(|found| found.item.size_bytes);
    assert!(code.unwrap().item.size_bytes < Some(700_000));
    assert!(!save(code.unwrap(), &SCANNED.root).join("src").exists());
}

#[test]
fn the_report_says_what_was_skipped() {
    assert_eq!(SCANNED.result.report.skipped.len(), 6);
    assert!(SCANNED.result.report.skipped[0].ends_with("shop-api"));
}
