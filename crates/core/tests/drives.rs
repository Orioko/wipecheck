//! Drives that survive a reinstall and still take their files with them.

#[path = "common/scan_all.rs"]
mod scan_all;

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use scan_all::scan_all;
use tempfile::TempDir;
use wipecheck_core::model::{Category, Fate};
use wipecheck_core::sandbox::create_sandbox;
use wipecheck_core::system::Neighbour;
use wipecheck_core::{Message, SkippedFolders, scan};

#[test]
fn the_key_of_an_encrypted_drive_counts_as_lost() {
    let root = TempDir::new().unwrap();
    let mut system = create_sandbox(root.path()).unwrap();
    let before = scan_all(&system).report.items.len();
    let system_root = PathBuf::from(format!(r"{}\", system.system_drive.to_lowercase()));
    system.encrypted_drives = vec![system_root, r"Q:\".into()];

    let items = scan_all(&system).report.items;
    let keys: Vec<_> = items.iter().filter(|item| item.reason == Message::RecoveryKeyNeeded).collect();
    let [key] = keys.as_slice() else { panic!("{keys:?}") };
    assert_eq!((key.category, key.fate, key.can_copy), (Category::Secrets, Fate::Lost, false));
    assert_eq!(key.title.to_string(), "Recovery key of drive Q:");
    assert_eq!(items.len(), before + 1, "the key must not hide other findings");
}

#[test]
fn a_drive_that_does_not_open_is_reported_as_not_checked() {
    let root = TempDir::new().unwrap();
    let mut system = create_sandbox(root.path()).unwrap();
    system.closed_drives = vec![r"Q:\".into()];
    let problems = scan_all(&system).report.problems;
    let [problem] = problems.as_slice() else { panic!("{problems:?}") };
    assert_eq!((problem.path.as_str(), &problem.message), (r"Q:\", &Message::DriveClosed));

    let skipped = SkippedFolders::new(vec![r"Q:\".into()]);
    let result = scan(&system, &skipped, &AtomicBool::new(false), &|_| {}).unwrap();
    assert!(result.report.problems.is_empty(), "the user asked to skip this drive");
}

#[test]
fn drives_on_the_disk_of_windows_are_named_even_if_they_are_closed() {
    let root = TempDir::new().unwrap();
    let mut system = create_sandbox(root.path()).unwrap();
    assert!(scan_all(&system).report.beside_windows.is_empty());
    let closed = Neighbour { drive: "Q:".into(), total_bytes: None };
    system.beside_windows = vec![Neighbour { drive: "P:".into(), total_bytes: Some(1) }, closed];
    system.closed_drives = vec![r"Q:\".into()];
    let drives: Vec<_> = scan_all(&system).report.beside_windows.into_iter().map(|beside| beside.drive).collect();
    assert_eq!(drives, ["P:", "Q:"]);
}
