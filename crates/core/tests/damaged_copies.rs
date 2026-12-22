//! A drive with a copy lies in a drawer for months, and not everything on it survives.

#[path = "common/two_pcs.rs"]
mod two_pcs;

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use two_pcs::{TwoPcs, folder, list, put, put_back, read};
use wipecheck_core::Message;
use wipecheck_core::model::Category;
use wipecheck_core::restore::RestoreSummary;

const FOLDER: &str = r"Documents\thesis";

/// Saves a folder and returns where it is in the copy and where it goes.
fn save(pcs: &TwoPcs, files: &[&str]) -> (PathBuf, PathBuf) {
    let old = pcs.old.home.join(FOLDER);
    for file in files {
        put(&old.join(file), "saved");
    }
    let summary = pcs.save(&[&folder(Category::Files, &old)]);
    assert!(summary.failed.is_empty() && summary.saved.len() == 1);
    let place = summary.places.into_values().next().unwrap();
    (Path::new(&summary.folder).join(place), pcs.new.home.join(FOLDER))
}

/// Size and time stay as they were, as after a fault of the drive.
fn damage(file: &Path) {
    let time = fs::metadata(file).unwrap().modified().unwrap();
    fs::write(file, "s?ved").unwrap();
    File::options().write(true).open(file).unwrap().set_modified(time).unwrap();
}

fn assert_failed(summary: &RestoreSummary, reason: Message, file: &Path) {
    assert!(summary.returned.is_empty(), "the item is not called returned");
    let failure = &summary.failed[0].failure;
    assert_eq!(failure.message, Message::FilesNotReturned { count: 1, error: Box::new(reason) });
    assert!(summary.failed[0].is_final, "another attempt cannot help");
    assert_eq!(failure.files, [file.to_string_lossy()]);
}

#[test]
fn a_damaged_file_is_named_and_stays_in_the_copy() {
    let pcs = TwoPcs::new();
    let (saved, new) = save(&pcs, &["a.txt", r"in\b.txt"]);
    damage(&saved.join(r"in\b.txt"));
    let summary = pcs.put_back(false);
    assert_failed(&summary, Message::DamagedInCopy, &new.join(r"in\b.txt"));
    assert_eq!(list(&new), [new.join("a.txt")], "nothing damaged and no drafts");
    assert_eq!(read(&saved.join(r"in\b.txt")), "s?ved");
}

#[test]
fn a_file_that_the_copy_has_lost_is_named() {
    let pcs = TwoPcs::new();
    let (saved, new) = save(&pcs, &["a.txt", r"in\b.txt"]);
    fs::remove_dir_all(saved.join("in")).unwrap();
    assert_failed(&pcs.put_back(false), Message::MissingInCopy, &new.join(r"in\b.txt"));
    assert_eq!(read(&new.join("a.txt")), "saved");
}

#[test]
fn a_damaged_file_never_replaces_the_one_on_the_pc() {
    let pcs = TwoPcs::new();
    let (saved, new) = save(&pcs, &["a.txt"]);
    put(&new.join("a.txt"), "mine and newer");
    damage(&saved.join("a.txt"));
    let summary = pcs.put_back(true);
    assert_failed(&summary, Message::DamagedInCopy, &new.join("a.txt"));
    assert!(summary.replaced.is_empty());
    assert_eq!(read(&new.join("a.txt")), "mine and newer");
}

#[test]
fn a_damaged_history_of_git_does_not_come_back_in_parts() {
    let pcs = TwoPcs::new();
    let (saved, new) = save(&pcs, &["readme.md", r".git\HEAD", r".git\refs\main", r".git\objects\pack"]);
    damage(&saved.join(r".git\objects\pack"));
    assert_failed(&pcs.put_back(false), Message::DamagedInCopy, &new.join(".git"));
    assert_eq!(list(&new), [new.join("readme.md")]);
}

#[test]
fn a_file_that_somebody_has_added_to_the_copy_comes_back_too() {
    let pcs = TwoPcs::new();
    let (saved, new) = save(&pcs, &["a.txt"]);
    put(&saved.join("later.txt"), "added by hand");
    assert_eq!(pcs.put_back(false).returned.len(), 1);
    assert_eq!(read(&new.join("later.txt")), "added by hand");
}

#[test]
fn a_copy_without_checksums_says_so() {
    let pcs = TwoPcs::new();
    let (saved, new) = save(&pcs, &["a.txt"]);
    assert!(pcs.plan().report.has_checksums);
    let copy = saved.ancestors().nth(2).unwrap();
    fs::remove_file(copy.join("checksums.sha256")).unwrap();
    let plan = pcs.plan();
    assert!(!plan.report.has_checksums);
    assert_eq!(put_back(&plan, false).returned.len(), 1);
    assert_eq!(read(&new.join("a.txt")), "saved");
}

#[test]
fn a_damaged_list_of_checksums_is_noticed() {
    let cut = |list: &str| list[..list.len() - 40].to_owned();
    let no_line = |list: &str| list.lines().take(1).collect();
    let wide = |list: &str| list.chars().flat_map(|letter| [letter, '\0']).collect();
    let changes: [&dyn Fn(&str) -> String; 4] = [&|_| String::new(), &cut, &no_line, &wide];
    for change in changes {
        let pcs = TwoPcs::new();
        let (saved, _) = save(&pcs, &["a.txt", "b.txt"]);
        let list = saved.ancestors().nth(2).unwrap().join("checksums.sha256");
        fs::write(&list, change(&read(&list))).unwrap();
        assert!(!pcs.plan().report.has_checksums);
    }
}
