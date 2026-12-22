//! Places where a copy would be useless or would never end.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;

use tempfile::TempDir;
use wipecheck_core::backup::{check_drive, create_backup};
use wipecheck_core::model::{BackupSummary, Category, Fate};
use wipecheck_core::system::Pc;
use wipecheck_core::{Finding, Message};

static NOT_CANCELLED: AtomicBool = AtomicBool::new(false);

fn folder_with_file(folder: &Path) -> Finding {
    fs::create_dir_all(folder).unwrap();
    fs::write(folder.join("a.txt"), "1").unwrap();
    let title = folder.file_name().unwrap().to_string_lossy().into_owned();
    Finding::new(Category::Files, title, folder, Fate::Lost, Message::OnlyCopy).copy_folder(folder, Vec::new())
}

fn copy(finding: &Finding, destination: &Path) -> Result<BackupSummary, Message> {
    create_backup(&[finding], &Pc::default(), &destination.to_string_lossy(), None, &NOT_CANCELLED, &|_| {})
}

#[test]
fn a_folder_is_not_copied_into_itself_by_another_path() {
    let root = TempDir::new().unwrap();
    let source = root.path().join("stuff");
    let finding = folder_with_file(&source);
    fs::create_dir(source.join("sub")).unwrap();
    let link = root.path().join("link");
    let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&link).arg(source.join("sub")).output().unwrap();
    assert!(made.status.success());
    let long = PathBuf::from(format!(r"\\?\{}\copy", source.display()));
    for destination in [source.join("copy"), link.join("copy"), long] {
        let error = copy(&finding, &destination).map(|summary| summary.folder).unwrap_err();
        assert!(matches!(error, Message::InsideCopiedFolder { .. }), "{}: {error:?}", destination.display());
    }
}

#[test]
fn a_network_address_of_this_pc_is_refused() {
    for place in [r"\\localhost\C$\backup", r"\\127.0.0.1\backup", r"\\?\UNC\LOCALHOST\D$\backup"] {
        assert_eq!(check_drive(Path::new(place), "C:"), Err(Message::LeadsToThisPc), "{place}");
    }
}

#[test]
fn two_copies_at_once_get_two_folders() {
    let root = TempDir::new().unwrap();
    let finding = folder_with_file(&root.path().join("stuff"));
    let folders = [0, 1].map(|_| copy(&finding, &root.path().join("backup")).unwrap().folder);
    assert_ne!(folders[0], folders[1]);
}

#[test]
fn a_folder_with_the_longest_possible_name_is_copied() {
    let root = TempDir::new().unwrap();
    let finding = folder_with_file(&PathBuf::from(format!(r"\\?\{}", root.path().display())).join("n".repeat(250)));
    let summary = copy(&finding, &root.path().join("backup")).unwrap();
    assert!(summary.failed.is_empty(), "{:?}", summary.failed);
}
