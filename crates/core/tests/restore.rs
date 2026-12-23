//! The files of a copy go back to their places, and nothing on the PC gets lost by that.

#[path = "common/scan_all.rs"]
mod scan_all;
#[path = "common/two_pcs.rs"]
mod two_pcs;

use std::fs::{self, File};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use scan_all::scan_all;
use two_pcs::{TwoPcs, folder, list, put, put_back, read};
use wipecheck_core::Message;
use wipecheck_core::backup::create_backup;
use wipecheck_core::model::{BackupProgress, Category, Fate};
use wipecheck_core::restore::{Choices, RestorePlan, locate_sources, restore};
use wipecheck_core::sandbox::create_sandbox;

fn has_drafts(folder: &Path) -> bool {
    list(folder).iter().any(|file| file.to_string_lossy().contains("~wipecheck"))
}

#[test]
fn after_a_reinstall_every_file_is_where_it_was() {
    let mut pcs = TwoPcs::new();
    let findings = scan_all(&pcs.old).findings;
    let at_risk: Vec<_> = findings.iter().filter(|finding| finding.item.fate == Fate::Lost).collect();
    pcs.save(&at_risk);
    let before: Vec<_> = list(&pcs.old.home).into_iter().map(|file| (fs::read(&file).unwrap(), file)).collect();

    fs::remove_dir_all(&pcs.old.home).unwrap();
    let chrome = pcs.old.local.join(r"Google\Chrome\User Data\Default");
    put(&chrome.join("Preferences"), "{}");
    pcs.new = pcs.old.clone();
    let summary = pcs.put_back(false);

    assert!(summary.failed.is_empty() && summary.different.is_empty(), "{summary:?}");
    let plan = pcs.plan();
    let waiting: Vec<_> = plan.report.items.iter().filter_map(|item| item.obstacle.as_ref()).collect();
    assert_eq!(waiting, [&Message::TasksByHand, &Message::HostsByHand]);
    assert_eq!(summary.returned.len() + waiting.len(), plan.report.items.len());
    for saved in
        [r".ssh\id_ed25519", r"Desktop\tax-2026.pdf", r"Second Brain\Ideas.md", r"projects\shop-api\data\orders.sqlite"]
    {
        let (content, file) = before.iter().find(|(_, file)| file.ends_with(saved)).unwrap();
        assert_eq!(&fs::read(file).unwrap(), content, "{saved}");
    }
    let returned = list(&pcs.old.home);
    let is_known = |file: &&PathBuf| before.iter().any(|(_, known)| known == *file);
    assert!(returned.iter().all(|file| is_known(&file)), "something new appeared");

    let git = |args: &[&str]| {
        let repo = pcs.old.home.join(r"projects\shop-api");
        Command::new("git").arg("-C").arg(repo).args(args).output().unwrap()
    };
    assert!(git(&["fsck", "--strict"]).status.success());
    assert_eq!(String::from_utf8_lossy(&git(&["log", "--oneline", "origin/main..main"]).stdout).lines().count(), 2);
}

#[test]
fn folders_of_windows_are_found_under_another_user_name() {
    let pcs = TwoPcs::new();
    let desktop = folder(Category::Files, &pcs.old.home.join("Desktop"));
    let saves = folder(Category::Games, &pcs.old.home.join(r"Documents\My Games\Skyrim"));
    let keys = folder(Category::Secrets, &pcs.old.home.join(".ssh"));
    pcs.save(&[&desktop, &saves, &keys]);
    let summary = pcs.put_back(false);
    assert_eq!(summary.returned.len(), 3, "{summary:?}");
    for file in [r"OneDrive\Desktop\tax-2026.pdf", r"Documents\My Games\Skyrim\save1.ess", r".ssh\id_ed25519"] {
        assert!(pcs.new.home.join(file).is_file(), "{file}");
    }
}

#[test]
fn a_file_that_differs_stays_until_the_user_decides() {
    let pcs = TwoPcs::new();
    let documents = pcs.old.home.join("Documents");
    put(&documents.join("plan.txt"), "saved");
    let mine = pcs.new.home.join(r"Documents\plan.txt");
    put(&mine, "written after the copy");
    pcs.save(&[&folder(Category::Files, &documents)]);

    let summary = pcs.put_back(false);
    assert_eq!(read(&mine), "written after the copy");
    assert!(summary.returned.is_empty(), "an item with other files was called returned");
    assert_eq!(summary.different[0].files, [mine.to_string_lossy()]);
    assert!(pcs.new.home.join(r"Documents\passwords.kdbx").is_file(), "the other files have to come back");

    let summary = pcs.put_back(true);
    assert_eq!(summary.returned.len(), 1);
    assert_eq!(read(&mine), "saved");
    let kept: Vec<_> = list(summary.replaced[0].as_ref()).iter().map(|file| read(file)).collect();
    assert_eq!(kept, ["written after the copy"]);
}

#[test]
fn the_second_time_changes_nothing() {
    let pcs = TwoPcs::new();
    pcs.save(&[&folder(Category::Code, &pcs.old.home.join(r"projects\shop-api"))]);
    assert_eq!(pcs.put_back(false).returned.len(), 1);
    let files = list(&pcs.new.home);
    let summary = pcs.put_back(true);
    assert_eq!((summary.returned.len(), summary.replaced.len()), (1, 0), "{summary:?}");
    assert_eq!(list(&pcs.new.home), files);
}

#[test]
fn files_that_are_in_place_do_not_count_for_the_speed() {
    let pcs = TwoPcs::new();
    let (first, second) = (pcs.old.home.join("first"), pcs.old.home.join("second"));
    put(&first.join("a.txt"), "12345");
    put(&second.join("b.txt"), "123");
    pcs.save(&[&folder(Category::Files, &first), &folder(Category::Files, &second)]);
    let plan = pcs.plan();
    let kept_during = |ids: &[String]| {
        let kept = AtomicU64::new(0);
        let note = |progress: BackupProgress| kept.store(progress.kept_bytes, Ordering::Relaxed);
        restore(&plan, ids, false, &AtomicBool::new(false), &note).unwrap();
        kept.into_inner()
    };
    let ids: Vec<_> = plan.report.items.iter().map(|item| item.id.clone()).collect();
    assert_eq!(kept_during(&ids[..1]), 0);
    assert_eq!(kept_during(&ids), 5);
}

#[test]
fn a_history_never_mixes_with_another_one() {
    let pcs = TwoPcs::new();
    pcs.save(&[&folder(Category::Code, &pcs.old.home.join(r"projects\shop-api"))]);
    let clone = pcs.new.home.join(r"projects\shop-api");
    put(&clone.join(r".git\HEAD"), "ref: refs/heads/other\n");
    let summary = pcs.put_back(false);
    assert_eq!(list(&clone.join(".git")).len(), 1, "files of the saved history were added to the new one");
    assert!(summary.different[0].files[0].ends_with(".git") && summary.returned.is_empty());

    let summary = pcs.put_back(true);
    assert_eq!(summary.returned.len(), 1, "{summary:?}");
    let git = Command::new("git").arg("-C").arg(&clone).args(["fsck", "--strict"]).output().unwrap();
    assert!(git.status.success());
    assert_eq!(list(summary.replaced[0].as_ref()).len(), 1);
}

#[test]
fn a_database_never_mixes_with_changes_of_another_one() {
    let pcs = TwoPcs::new();
    let notes = pcs.old.roaming.join("Anki2");
    put(&notes.join("deck.db"), "saved");
    put(&notes.join("deck.db-wal"), "saved changes");
    pcs.save(&[&folder(Category::Settings, &notes)]);
    let here = pcs.new.roaming.join("Anki2");
    put(&here.join("deck.db"), "new");
    let summary = pcs.put_back(false);
    assert_eq!(list(&here), [here.join("deck.db")]);
    assert_eq!(summary.different[0].file_count, 1);
}

#[test]
fn a_stopped_return_is_honest_and_can_go_on() {
    let pcs = TwoPcs::new();
    let [keys, documents] = [".ssh", "Documents"].map(|name| pcs.old.home.join(name));
    pcs.save(&[&folder(Category::Secrets, &keys), &folder(Category::Files, &documents)]);
    let plan = pcs.plan();
    let ids: Vec<_> = plan.report.items.iter().map(|item| item.id.clone()).collect();
    let is_cancelled = AtomicBool::new(false);
    let stop_at_second = |progress: BackupProgress| is_cancelled.store(progress.done == 1, Ordering::Relaxed);
    let summary = restore(&plan, &ids, false, &is_cancelled, &stop_at_second).unwrap();
    assert!(summary.cancelled && summary.failed.is_empty());
    assert_eq!(summary.returned, [ids[0].clone()]);
    assert_eq!(put_back(&plan, false).returned.len(), 2);
}

#[test]
fn a_file_that_nobody_can_read_is_not_called_returned() {
    let pcs = TwoPcs::new();
    let summary = pcs.save(&[&folder(Category::Secrets, &pcs.old.home.join(".ssh"))]);
    let saved = list(summary.folder.as_ref()).into_iter().find(|file| file.ends_with("id_ed25519")).unwrap();
    let _held = File::options().read(true).share_mode(0).open(saved).unwrap();
    let summary = pcs.put_back(false);
    assert!(summary.returned.is_empty());
    let expected = pcs.new.home.join(r".ssh\id_ed25519");
    assert_eq!(summary.failed[0].failure.files, [expected.to_string_lossy()]);
    assert!(!expected.exists() && !has_drafts(&pcs.new.home));
}

#[test]
fn the_newest_copy_wins_and_older_ones_add_what_it_lacks() {
    let pcs = TwoPcs::new();
    let (documents, keys) = (pcs.old.home.join("Documents"), pcs.old.home.join(".ssh"));
    put(&documents.join("plan.txt"), "first");
    pcs.save(&[&folder(Category::Files, &documents), &folder(Category::Secrets, &keys)]);
    put(&documents.join("plan.txt"), "second");
    pcs.save(&[&folder(Category::Files, &documents)]);
    let plan = pcs.plan();
    assert_eq!((plan.report.items.len(), plan.report.copy.item_count), (2, 2));
    assert_eq!(put_back(&plan, false).returned.len(), 2);
    assert_eq!(read(&pcs.new.home.join(r"Documents\plan.txt")), "second");
}

#[test]
fn a_file_that_was_locked_comes_from_an_earlier_copy() {
    let pcs = TwoPcs::new();
    let old = pcs.old.home.join(r"Documents\book");
    let [thesis, plan, database] = ["thesis.docx", "plan.txt", "a.db"].map(|name| old.join(name));
    for file in [&thesis, &plan, &database] {
        put(file, "first");
    }
    let finding = folder(Category::Files, &old);
    pcs.save(&[&finding]);
    put(&plan, "second");
    let lock = |file: &Path| File::options().read(true).share_mode(0).open(file).unwrap();
    let held = lock(&thesis);
    pcs.save(&[&finding]);
    let item = pcs.plan().report.items.remove(0);
    assert_eq!((item.is_complete, item.older_files), (true, 1));

    put(&old.join("a.db-wal"), "changes of the second time");
    let held_too = lock(&database);
    pcs.save(&[&finding]);
    drop((held, held_too));
    let item = pcs.plan().report.items.remove(0);
    assert_eq!((item.is_complete, item.older_files), (false, 1), "a database does not mix with later changes");

    assert_eq!(pcs.put_back(false).returned.len(), 1);
    let new = pcs.new.home.join(r"Documents\book");
    assert_eq!((read(&new.join("thesis.docx")), read(&new.join("plan.txt"))), ("first".into(), "second".into()));
    assert!(!new.join("a.db").exists());
}

#[test]
fn copies_of_two_pcs_on_one_drive_stay_apart() {
    let pcs = TwoPcs::new();
    pcs.save(&[&folder(Category::Files, &pcs.old.home.join("Documents"))]);
    let other_root = pcs.root.path().join("other");
    let other = create_sandbox(&other_root).unwrap();
    let documents = folder(Category::Files, &other.home.join("Documents"));
    let destination = pcs.copies();
    let not_cancelled = AtomicBool::new(false);
    create_backup(&[&documents], &other.pc(), &destination.to_string_lossy(), None, &not_cancelled, &|_| {}).unwrap();
    let sources = locate_sources(&pcs.copies());
    assert_eq!(sources.iter().map(|source| source.copies.len()).collect::<Vec<_>>(), [1, 1]);
    assert_ne!(sources[0].id(), sources[1].id());
}

#[test]
fn a_copy_is_found_by_any_folder_around_it_or_in_it() {
    let pcs = TwoPcs::new();
    let summary = pcs.save(&[&folder(Category::Secrets, &pcs.old.home.join(".ssh"))]);
    let copy = Path::new(&summary.folder);
    let usual = pcs.root.path().join("wipecheck-backup");
    fs::rename(pcs.copies(), &usual).unwrap();
    let copy = usual.join(copy.file_name().unwrap());
    for chosen in [pcs.root.path(), &usual, &copy, &copy.join("secrets")] {
        assert_eq!(locate_sources(chosen).len(), 1, "{}", chosen.display());
    }
    assert!(locate_sources(&pcs.new.home).is_empty());
}

#[test]
fn what_is_missing_in_the_copy_is_named() {
    let pcs = TwoPcs::new();
    let (keys, desktop) = (pcs.old.home.join(".ssh"), pcs.old.home.join("Desktop"));
    let summary = pcs.save(&[&folder(Category::Secrets, &keys), &folder(Category::Files, &desktop)]);
    let place = summary.places.values().find(|place| place.starts_with("files")).unwrap();
    fs::remove_dir_all(Path::new(&summary.folder).join(place)).unwrap();
    let report = pcs.plan().report;
    assert_eq!(report.items.len(), 1);
    assert_eq!(report.absent, [Message::from("Desktop".to_owned())]);
}

#[test]
fn files_of_a_drive_that_is_gone_get_a_place_on_this_pc() {
    let pcs = TwoPcs::new();
    pcs.save(&[&folder(Category::Files, &pcs.old.home.join("Documents"))]);
    let [mut source] = locate_sources(&pcs.copies()).try_into().unwrap();
    let entry = &mut source.copies[0].entries[0];
    entry.original_path = r"Q:\Work\Reports".to_owned();
    entry.root = Some(entry.original_path.clone());

    let plan = RestorePlan::new(&source, &pcs.new, &Choices::default());
    assert_eq!(plan.report.items[0].path, pcs.new.home.join(r"Drive Q\Work\Reports").to_string_lossy());
    assert_eq!(plan.report.drives[0].drive, "Q:");
    let chosen = pcs.new.home.join("Old drive");
    let mut choices = Choices::default();
    choices.moved.insert("Q:".to_owned(), chosen.clone());
    let plan = RestorePlan::new(&source, &pcs.new, &choices);
    assert_eq!(put_back(&plan, false).returned.len(), 1);
    assert!(chosen.join(r"Work\Reports\passwords.kdbx").is_file());

    source.folder = r"Z:\wipecheck-backup".into();
    assert!(matches!(source.check_folder(Path::new(r"Z:\Files"), &pcs.new), Err(Message::OnCopyDrive { .. })));
    assert!(source.check_folder(&chosen, &pcs.new).is_ok());
}

#[test]
fn names_that_windows_changes_come_back_unchanged() {
    let pcs = TwoPcs::new();
    let notes = pcs.old.home.join("Notes");
    put(&notes.join("a.txt"), "demo");
    fs::write(format!(r"\\?\{}\draft.", notes.display()), "with a dot").unwrap();
    pcs.save(&[&folder(Category::Files, &notes)]);
    assert_eq!(pcs.put_back(false).returned.len(), 1);
    let here = format!(r"\\?\{}\Notes\draft.", pcs.new.home.display());
    assert_eq!(fs::read_to_string(&here).unwrap(), "with a dot");
    assert_eq!(pcs.put_back(false).returned.len(), 1);
    fs::remove_file(here).unwrap();
    fs::remove_file(format!(r"\\?\{}\draft.", notes.display())).unwrap();
    for copy in list(&pcs.copies()).iter().filter(|file| file.to_string_lossy().ends_with("draft.")) {
        fs::remove_file(format!(r"\\?\{}", copy.display())).unwrap();
    }
}

/// Other systems and tools can make such names, and Windows itself takes both for the same folder.
#[test]
fn folders_whose_names_differ_only_in_a_dot_at_the_end_are_not_mixed_up() {
    let pcs = TwoPcs::new();
    let place = |home: &Path| PathBuf::from(format!(r"\\?\{}\Documents\dots", home.display()));
    let old = place(&pcs.old.home);
    for (folder, content) in [("name", "one"), ("name.", "two")] {
        fs::create_dir_all(old.join(folder)).unwrap();
        fs::write(old.join(folder).join("a.txt"), content).unwrap();
    }
    let summary = pcs.save(&[&folder(Category::Files, &pcs.old.home.join(r"Documents\dots"))]);
    assert_eq!((summary.saved.len(), pcs.put_back(false).returned.len()), (1, 1));
    let new = place(&pcs.new.home);
    let texts = ["name", "name."].map(|folder| fs::read_to_string(new.join(folder).join("a.txt")).unwrap());
    assert_eq!(texts, ["one", "two"]);
    for home in [old, new] {
        fs::remove_dir_all(home.join("name.")).unwrap();
    }
}
