//! Files that the new Windows already has. None of them may get lost.

#[path = "common/two_pcs.rs"]
mod two_pcs;

use std::fs;
use std::path::{Path, PathBuf};

use two_pcs::{TwoPcs, folder, list, put, put_back, read};
use wipecheck_core::Message;
use wipecheck_core::model::Category;
use wipecheck_core::restore::{Choices, RestorePlan, RestoreSummary, locate_sources};

const FOLDER: &str = r"Documents\demo";

fn verbatim(path: &Path) -> PathBuf {
    format!(r"\\?\{}", path.display()).into()
}

/// Saves a folder of the old PC and returns the same folder of the new one.
fn save(pcs: &TwoPcs, files: &[(&str, &str)]) -> PathBuf {
    let [old, new] = [&pcs.old, &pcs.new].map(|system| verbatim(&system.home.join(FOLDER)));
    fs::create_dir_all(&old).unwrap();
    fs::create_dir_all(&new).unwrap();
    for (name, content) in files {
        fs::write(old.join(name), content).unwrap();
    }
    pcs.save(&[&folder(Category::Files, &pcs.old.home.join(FOLDER))]);
    new
}

fn replaced_by(summary: &RestoreSummary) -> Vec<String> {
    let files = summary.replaced.iter().flat_map(|folder| list(&verbatim(folder.as_ref())));
    let mut contents: Vec<_> = files.map(|file| read(&file)).collect();
    contents.sort();
    contents
}

#[test]
fn names_that_windows_takes_for_the_same_are_both_kept() {
    let pcs = TwoPcs::new();
    let new = save(&pcs, &[("draft", "saved"), ("draft.", "saved too")]);
    fs::write(new.join("draft"), "mine").unwrap();
    fs::write(new.join("draft."), "mine with a dot").unwrap();
    let summary = pcs.put_back(true);
    assert_eq!(summary.returned.len(), 1);
    assert_eq!(replaced_by(&summary), ["mine", "mine with a dot"]);
    fs::remove_dir_all(verbatim(pcs.root.path())).unwrap();
}

#[test]
fn every_replacement_gets_a_folder_of_its_own() {
    let pcs = TwoPcs::new();
    let new = save(&pcs, &[("a", "saved")]);
    for mine in ["the first", "the second"] {
        fs::write(new.join("a"), mine).unwrap();
        assert_eq!(replaced_by(&pcs.put_back(true)), [mine]);
    }
}

#[test]
fn a_database_comes_back_whatever_is_left_around_it() {
    let pcs = TwoPcs::new();
    let new = save(&pcs, &[("a.db", "saved"), ("b.db", "saved"), ("b.db-wal", "saved changes")]);
    put(&new.join("a.db-wal"), "changes of another one");
    put(&new.join("b.db"), "saved");
    put(&new.join("b.db-shm"), "index");
    let summary = pcs.put_back(false);
    let shown: Vec<_> = summary.different[0].files.iter().map(|file| Path::new(file).file_name().unwrap()).collect();
    assert_eq!(shown, ["a.db-wal", "b.db"]);
    assert!(summary.failed.is_empty() && !new.join("a.db").exists());

    let summary = pcs.put_back(true);
    assert_eq!((summary.returned.len(), summary.failed.len()), (1, 0));
    assert_eq!(read(&new.join("b.db-wal")), "saved changes");
    assert!(new.join("a.db").exists() && !new.join("a.db-wal").exists());
}

#[test]
fn files_never_go_into_the_copy_that_they_come_from() {
    let pcs = TwoPcs::new();
    save(&pcs, &[("a", "saved")]);
    let [mut source] = locate_sources(&pcs.copies()).try_into().unwrap();
    let entry = &mut source.copies[0].entries[0];
    entry.original_path = r"Q:\Work".to_owned();
    entry.root = Some(entry.original_path.clone());
    let inside = source.copies[0].folder.join(&source.copies[0].entries[0].saved_in).join("inside");
    assert_eq!(source.check_folder(&inside, &pcs.new), Err(Message::InsideCopy));
    let before = list(&pcs.copies());

    let mut choices = Choices::default();
    choices.moved.insert("Q:".to_owned(), inside);
    let plan = RestorePlan::new(&source, &pcs.new, &choices);
    let summary = put_back(&plan, true);
    assert_eq!(summary.failed[0].failure.message, Message::InsideCopy);
    assert!(summary.returned.is_empty());
    assert_eq!(list(&pcs.copies()), before);
}

#[test]
fn nothing_moves_away_when_the_copy_is_gone() {
    let pcs = TwoPcs::new();
    put(&pcs.old.home.join(FOLDER).join(r"sub\a"), "saved");
    let new = save(&pcs, &[]);
    put(&new.join("sub"), "mine");
    let plan = pcs.plan();
    let id = &plan.report.items[0].id;
    fs::remove_dir_all(plan.saved_files_of(id).unwrap().join("sub")).unwrap();
    fs::rename(pcs.copies(), pcs.root.path().join("unplugged")).unwrap();
    let summary = put_back(&plan, true);
    assert!(summary.returned.is_empty() && summary.replaced.is_empty());
    assert_eq!(read(&new.join("sub")), "mine");
}
