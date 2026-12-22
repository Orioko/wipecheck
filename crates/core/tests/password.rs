//! Copies with a password: nobody can read them without it, and nothing that cannot be read counts as returned.

#[path = "common/two_pcs.rs"]
mod two_pcs;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use two_pcs::{TwoPcs, folder, list, put, put_back, read};
use wipecheck_core::model::Category;
use wipecheck_core::restore::{Choices, PasswordNeed, RestorePlan};
use wipecheck_core::{LockedKey, Message};

const PASSWORD: &str = "correct horse";
const OTHER: &str = "battery staple";
const SECRET: &str = "nobody may read this";

static LOCK: LazyLock<LockedKey> = LazyLock::new(|| LockedKey::new(PASSWORD.into()).unwrap());

struct Lab {
    pcs: TwoPcs,
    notes: PathBuf,
}

/// A folder with everything that is handled in a way of its own.
fn lab() -> Lab {
    let pcs = TwoPcs::new();
    let notes = pcs.old.home.join("Notes");
    for file in ["a.txt", "a.txt.age", ".env", "Makefile", r"deep\er\b.txt", "db.sqlite", "db.sqlite-wal"] {
        put(&notes.join(file), &format!("{SECRET}: {file}"));
    }
    put(&notes.join("empty"), "");
    for file in [r"repo\.git\HEAD", r"repo\.git\refs\heads\main", r"repo\code.rs"] {
        put(&notes.join(file), file);
    }
    fs::create_dir(notes.join("nothing here")).unwrap();
    fs::write(format!(r"\\?\{}\dot.", notes.display()), SECRET).unwrap();
    Lab { pcs, notes }
}

impl Lab {
    fn save(&self) -> PathBuf {
        let summary = self.pcs.save_with(&[&folder(Category::Files, &self.notes)], Some(&LOCK));
        assert!(summary.is_encrypted && summary.failed.is_empty(), "{:?}", summary.failed);
        assert_eq!(serde_json::to_value(&summary).unwrap()["isEncrypted"], true);
        summary.folder.into()
    }

    fn back(&self) -> PathBuf {
        self.pcs.new.home.join("Notes")
    }
}

fn find(copy: &Path, name: &str) -> PathBuf {
    list(copy).into_iter().find(|file| file.ends_with(name)).unwrap_or_else(|| panic!("{name}"))
}

fn relative(folder: &Path) -> Vec<PathBuf> {
    list(folder).iter().map(|file| file.strip_prefix(folder).unwrap().to_owned()).collect()
}

#[test]
fn everything_comes_back_and_nothing_can_be_read_before() {
    let lab = lab();
    let copy = lab.save();
    let files = copy.join("files");
    assert_eq!(list(&files).len(), list(&lab.notes).len());
    for file in list(&files) {
        assert_eq!(file.extension().unwrap(), "age");
        let content = fs::read(&file).unwrap_or_default();
        assert!(!content.windows(SECRET.len()).any(|part| part == SECRET.as_bytes()), "{}", file.display());
    }

    let plan = lab.pcs.plan_with(&[PASSWORD]);
    assert_eq!((plan.report.locked_copies, plan.report.has_checksums), (0, true));
    let summary = put_back(&plan, false);
    assert_eq!(summary.returned.len(), 1, "{:?}", summary.failed);
    assert_eq!(relative(&lab.back()), relative(&lab.notes));
    for file in relative(&lab.notes).iter().filter(|file| !file.ends_with("dot.")) {
        assert_eq!(read(&lab.back().join(file)), read(&lab.notes.join(file)));
    }
    let dot = format!(r"\\?\{}\dot.", lab.back().display());
    assert_eq!(fs::read_to_string(&dot).unwrap(), SECRET);
    assert!(lab.back().join("nothing here").is_dir());

    /* The second time everything is there already. */
    fs::write(lab.back().join("a.txt"), format!("{SECRET}: a.txt")).unwrap();
    let again = put_back(&lab.pcs.plan_with(&[PASSWORD]), false);
    assert_eq!((again.returned.len(), again.different.len()), (1, 0));
    fs::write(lab.back().join("a.txt"), "mine").unwrap();
    let again = put_back(&lab.pcs.plan_with(&[PASSWORD]), false);
    assert_eq!((again.returned.len(), again.different.len()), (0, 1));
    assert_eq!(read(&lab.back().join("a.txt")), "mine");
    let replaced = put_back(&lab.pcs.plan_with(&[PASSWORD]), true);
    assert_eq!(replaced.returned.len(), 1);
    assert_eq!(read(&lab.back().join("a.txt")), format!("{SECRET}: a.txt"));
    for path in [dot, format!(r"\\?\{}\dot.", lab.notes.display())] {
        fs::remove_file(path).unwrap();
    }
}

#[test]
fn a_locked_copy_gives_nothing_and_says_so() {
    let lab = lab();
    let copy = lab.save();
    let source = lab.pcs.source();
    assert_eq!(source.describe(None).password, PasswordNeed::All);
    assert_eq!(Choices::default().unlock(&source, OTHER.into()), Err(Message::WrongPassword));
    let locked = lab.pcs.plan();
    assert_eq!((locked.report.items.len(), locked.report.locked_copies), (0, 1));

    /* Without its key the copy must not look like one that never had a password. */
    for name in ["wipecheck-key.age", "wipecheck-key-2.age"] {
        fs::remove_file(copy.join(name)).unwrap();
    }
    let source = lab.pcs.source();
    assert_eq!(source.describe(None).password, PasswordNeed::All);
    assert_eq!(Choices::default().unlock(&source, PASSWORD.into()), Err(Message::KeyDamaged));
    assert_eq!(lab.pcs.plan().report.locked_copies, 1);
}

#[test]
fn damaged_missing_and_foreign_files_are_never_returned() {
    let lab = lab();
    let copy = lab.save();
    let damaged = find(&copy, "b.txt.age");
    let mut content = fs::read(&damaged).unwrap();
    *content.last_mut().unwrap() ^= 1;
    fs::write(&damaged, content).unwrap();
    fs::remove_file(find(&copy, ".env.age")).unwrap();
    /* Both files are genuine, but each has the name of the other. */
    fs::copy(find(&copy, "Makefile.age"), find(&copy, "db.sqlite.age")).unwrap();
    put(&damaged.with_file_name("new.age"), "not from this copy");
    put(&find(&copy, "a.txt.age").with_file_name("a.txt"), "opened by hand and changed");

    let summary = put_back(&lab.pcs.plan_with(&[PASSWORD]), false);
    assert!(summary.returned.is_empty() && summary.different.is_empty());
    let [failed] = summary.failed.try_into().unwrap();
    let here = |name: &str| lab.back().join(name).to_string_lossy().into_owned();
    let mut files = failed.failure.files;
    files.sort();
    assert_eq!(files, [here(".env"), here("db.sqlite"), here(r"deep\er\b.txt"), here(r"deep\er\new")]);
    assert!(failed.is_final);
    let gone = [".env", "db.sqlite", "db.sqlite-wal", r"deep\er\b.txt", r"deep\er\new"];
    assert!(gone.iter().all(|name| !lab.back().join(name).exists()));
    assert_eq!(read(&lab.back().join("a.txt")), format!("{SECRET}: a.txt"));
    fs::remove_file(format!(r"\\?\{}\dot.", lab.back().display())).unwrap();
    fs::remove_file(format!(r"\\?\{}\dot.", lab.notes.display())).unwrap();
}

#[test]
fn copies_with_other_passwords_stay_locked() {
    let pcs = TwoPcs::new();
    let [open, first, second] = ["Open", "First", "Second"].map(|name| {
        let path = pcs.old.home.join(name);
        put(&path.join("a.txt"), name);
        folder(Category::Files, &path)
    });
    pcs.save(&[&open]);
    pcs.save_with(&[&first], Some(&LOCK));
    pcs.save_with(&[&second], Some(&LockedKey::new(OTHER.into()).unwrap()));
    assert_eq!(pcs.source().describe(None).password, PasswordNeed::Some);
    let count = |plan: RestorePlan| (plan.report.items.len(), plan.report.locked_copies);
    assert_eq!(count(pcs.plan()), (1, 2));
    assert_eq!(count(pcs.plan_with(&[PASSWORD])), (2, 1));
    assert_eq!(count(pcs.plan_with(&[PASSWORD, OTHER])), (3, 0));
    assert_eq!(put_back(&pcs.plan_with(&[OTHER, PASSWORD]), false).returned.len(), 3);
}

/// The newer copy could not get one file, and the older one with another password has it.
#[test]
fn a_file_that_the_last_copy_lacks_comes_from_an_earlier_one() {
    let pcs = TwoPcs::new();
    let notes = pcs.old.home.join("Notes");
    put(&notes.join("a.txt"), "old");
    put(&notes.join("b.txt"), "b");
    let item = folder(Category::Files, &notes);
    pcs.save_with(&[&item], Some(&LOCK));
    fs::remove_file(notes.join("a.txt")).unwrap();
    let last = PathBuf::from(pcs.save(&[&item]).folder);
    let manifest = last.join("manifest.json");
    let mut entries: serde_json::Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    entries[0]["complete"] = false.into();
    entries[0]["notCopied"] = serde_json::json!([{ "path": notes.join("a.txt"), "error": "demo" }]);
    fs::write(&manifest, entries.to_string()).unwrap();

    assert_eq!(pcs.plan().report.items[0].older_files, 0);
    let plan = pcs.plan_with(&[PASSWORD]);
    assert_eq!(plan.report.items[0].older_files, 1);
    assert_eq!(put_back(&plan, false).returned.len(), 1);
    assert_eq!(read(&pcs.new.home.join(r"Notes\a.txt")), "old");
}

/// `notes` becomes `notes.age` in the copy, where a folder with this name is already.
#[test]
fn a_folder_with_the_name_of_an_encrypted_file_does_not_get_in_the_way() {
    let pcs = TwoPcs::new();
    let work = pcs.old.home.join("Work");
    let files = ["notes", r"notes.AGE\deep\a.txt", r"notes.AGE\b.age", r"plain\x.age.age\c"];
    for file in files {
        put(&work.join(file), file);
    }
    let item = folder(Category::Files, &work);
    let first = pcs.save_with(&[&item], Some(&LOCK));
    assert!(first.failed.is_empty(), "{:?}", first.failed);
    let back = pcs.new.home.join("Work");
    assert_eq!(put_back(&pcs.plan_with(&[PASSWORD]), false).returned.len(), 1);
    assert_eq!(relative(&back), relative(&work));
    assert!(files.iter().all(|file| read(&back.join(file)) == *file));

    /* A file that is gone from the copy is named as it was on the PC. */
    fs::remove_dir_all(&back).unwrap();
    fs::remove_file(find(first.folder.as_ref(), "a.txt.age")).unwrap();
    let [failed] = put_back(&pcs.plan_with(&[PASSWORD]), false).failed.try_into().unwrap();
    assert_eq!(failed.failure.files, [back.join(files[1]).to_string_lossy()]);
}

/// Version 0.4 looks for this file and knows nothing about passwords.
#[test]
fn an_older_version_does_not_find_an_encrypted_copy() {
    let lab = lab();
    let copy = lab.save();
    assert!(!copy.join("manifest.json").exists());
    assert!(copy.join("manifest-encrypted.json").is_file());
}

#[test]
fn a_file_that_is_not_encrypted_does_not_come_out_of_an_encrypted_copy() {
    let pcs = TwoPcs::new();
    let notes = pcs.old.home.join("Notes");
    put(&notes.join("a.txt"), "mine");
    let item = folder(Category::Files, &notes);
    let copy = PathBuf::from(pcs.save_with(&[&item], Some(&LOCK)).folder);
    let place = find(&copy, "a.txt.age").parent().unwrap().to_owned();
    put(&place.join("stranger.exe"), "stranger");
    fs::remove_file(place.join("a.txt.age")).unwrap();
    fs::create_dir(place.join("a.txt.age")).unwrap();
    put(&place.join("a.txt"), "stranger");

    let summary = put_back(&pcs.plan_with(&[PASSWORD]), false);
    assert!(summary.returned.is_empty(), "{:?}", summary.returned);
    assert_eq!(summary.failed.len(), 1);
    let back = pcs.new.home.join("Notes");
    assert!(!back.join("stranger.exe").exists() && !back.join("a.txt").is_file());
}

#[test]
fn an_item_without_a_place_goes_to_a_folder_of_choice() {
    let lab = lab();
    lab.save();
    let source = lab.pcs.source();
    let mut choices = Choices::default();
    choices.unlock(&source, PASSWORD.into()).unwrap();
    let id = RestorePlan::new(&source, &lab.pcs.new, &choices).report.items[0].id.clone();
    let chosen = lab.pcs.new.home.join("By hand");
    choices.folders.insert(id, chosen.clone());
    let plan = RestorePlan::new(&source, &lab.pcs.new, &choices);
    assert_eq!(put_back(&plan, false).returned.len(), 1);
    assert!(!lab.back().exists());
    let place = PathBuf::from(&plan.report.items[0].path);
    assert_eq!(place.parent(), Some(chosen.as_path()));
    assert_eq!(read(&place.join("a.txt")), format!("{SECRET}: a.txt"));
    for folder in [&place, &lab.notes] {
        fs::remove_file(format!(r"\\?\{}\dot.", folder.display())).unwrap();
    }
}
