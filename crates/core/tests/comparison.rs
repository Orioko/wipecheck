//! What the last copy already has. Calling something saved that is only on this PC would be the worst mistake here.

#[path = "common/scan_all.rs"]
mod scan_all;
#[path = "common/two_pcs.rs"]
mod two_pcs;

use std::fs::{self, File};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::thread::sleep;
use std::time::{Duration, SystemTime};

use scan_all::scan_all;
use two_pcs::{TwoPcs, folder, list, put};
use wipecheck_core::compare::{ChangedItem, Comparison, Damage, OwnCopies, check_copies};
use wipecheck_core::model::{BackupSummary, Category};
use wipecheck_core::system::{InstalledApp, SystemInfo};
use wipecheck_core::{Finding, LockedKey, Message};

const PASSWORD: &str = "мой пароль 🔑";

fn own_copies(pcs: &TwoPcs) -> OwnCopies {
    OwnCopies::find(&pcs.old.pc(), &pcs.old.copy_places).unwrap()
}

fn compare(pcs: &TwoPcs, findings: &[Finding]) -> Comparison {
    own_copies(pcs).compare(findings, &AtomicBool::new(false)).report
}

/// A folder with two files that are older than every copy, so their times alone can prove that nothing has changed.
fn docs(pcs: &TwoPcs) -> (Finding, PathBuf) {
    let docs = pcs.old.home.join("docs");
    put(&docs.join("a.txt"), "first");
    put(&docs.join(r"deep\b.txt"), "second");
    sleep(Duration::from_millis(1_100));
    (folder(Category::Files, &docs), docs)
}

#[test]
fn an_empty_lock_of_a_running_program_is_not_missed() {
    let pcs = TwoPcs::new();
    let (finding, docs) = docs(&pcs);
    let hold = |name: &str, content: &str| {
        put(&docs.join(name), content);
        File::options().read(true).share_mode(0).open(docs.join(name)).unwrap()
    };
    let held = hold("LOCK", "");
    let summary = pcs.save(&[&finding]);
    assert!(summary.failed.is_empty(), "{:?}", summary.failed);
    assert_eq!(compare(&pcs, std::slice::from_ref(&finding)).saved, std::slice::from_ref(&finding.item.id));

    drop(held);
    let _held = hold("LOCK", "text");
    assert_eq!(pcs.save(&[&finding]).failed.len(), 1);
    assert!(compare(&pcs, &[finding]).saved.is_empty());
}

/// The only file with this name in the copy.
fn in_copy(summary: &BackupSummary, name: &str) -> PathBuf {
    let files = list(Path::new(&summary.folder));
    files.into_iter().find(|file| file.file_name().unwrap() == name).unwrap()
}

fn age(file: &Path) -> SystemTime {
    fs::metadata(file).unwrap().modified().unwrap()
}

fn set_time(file: &Path, time: SystemTime) {
    File::options().write(true).open(file).unwrap().set_modified(time).unwrap();
}

fn names(changed: &[ChangedItem]) -> Vec<String> {
    let files = changed.iter().flat_map(|item| &item.files);
    files.map(|file| Path::new(file).file_name().unwrap().to_string_lossy().into_owned()).collect()
}

#[test]
fn a_copy_of_everything_leaves_nothing_to_save() {
    let pcs = TwoPcs::new();
    let before = scan_all(&pcs.old);
    assert!(before.report.comparison.is_none());
    let to_copy: Vec<_> = before.findings.iter().filter(|finding| finding.copy.is_some()).collect();
    let summary = pcs.save(&to_copy);
    assert!(summary.failed.is_empty(), "{:?}", summary.failed);

    let after = scan_all(&pcs.old).report;
    let comparison = after.comparison.unwrap();
    assert!(comparison.changed.is_empty(), "{:?}", comparison.changed);
    for item in after.items.iter().filter(|item| item.can_copy) {
        assert!(comparison.saved.contains(&item.id), "{}", item.title);
    }
    assert_eq!(comparison.folders.len(), 1);
    assert_eq!(comparison.folders[0].path, summary.folder);
}

#[test]
fn every_change_takes_an_item_out_of_the_saved_ones() {
    let pcs = TwoPcs::new();
    let (docs, place) = docs(&pcs);
    pcs.save(&[&docs]);
    let findings = [docs];
    let is_saved = || compare(&pcs, &findings).saved.len() == 1;
    let changed = || names(&compare(&pcs, &findings).changed);
    assert!(is_saved());

    let a = place.join("a.txt");
    put(&a, "first");
    assert!(is_saved(), "the content is still the same");
    let time = age(&a);
    put(&a, "FIRST");
    set_time(&a, time);
    assert_eq!(changed(), ["a.txt"], "a container puts the old time back");
    put(&a, "first");
    put(&place.join(r"deep\c.txt"), "new");
    assert_eq!(changed(), ["c.txt"]);
    put(&place.join(r"other\d.txt"), "new");
    assert_eq!(changed(), ["c.txt", "d.txt"]);
    fs::remove_dir_all(place.join("other")).unwrap();
    fs::remove_dir_all(place.join("deep")).unwrap();
    assert!(is_saved(), "what was deleted on the PC is still in the copy");
}

#[test]
fn a_copy_that_has_lost_files_does_not_count() {
    let pcs = TwoPcs::new();
    let (docs, _) = docs(&pcs);
    let summary = pcs.save(&[&docs]);
    let findings = [docs];
    let saved = in_copy(&summary, "b.txt");
    let time = age(&saved);
    fs::write(&saved, "sec").unwrap();
    set_time(&saved, time);
    assert_eq!(names(&compare(&pcs, &findings).changed), ["b.txt"]);
    fs::remove_file(&saved).unwrap();
    assert_eq!(names(&compare(&pcs, &findings).changed), ["b.txt"]);
    fs::remove_dir_all(Path::new(&summary.folder).join("files")).unwrap();
    let comparison = compare(&pcs, &findings);
    assert!(comparison.saved.is_empty() && comparison.changed.is_empty() && comparison.folders.is_empty());
}

#[test]
fn a_copy_that_was_stopped_does_not_count() {
    let pcs = TwoPcs::new();
    let (docs, _) = docs(&pcs);
    let summary = pcs.save(&[&docs]);
    let list = Path::new(&summary.folder).join("manifest.json");
    let text = fs::read_to_string(&list).unwrap().replace(r#""complete": true"#, r#""complete": false"#);
    fs::write(&list, text).unwrap();
    assert!(compare(&pcs, &[docs]).saved.is_empty());
}

#[test]
fn an_earlier_copy_can_have_what_the_last_one_lacks() {
    let pcs = TwoPcs::new();
    let (docs, place) = docs(&pcs);
    pcs.save(&[&docs]);
    let summary = pcs.save(&[&docs]);
    fs::remove_file(in_copy(&summary, "a.txt")).unwrap();
    let failed = serde_json::json!([{ "path": place.join("a.txt"), "error": "in use" }]).to_string();
    let list = Path::new(&summary.folder).join("manifest.json");
    let text = fs::read_to_string(&list).unwrap().replace(r#""complete": true"#, r#""complete": false"#);
    fs::write(&list, text.replace(r#""notCopied": []"#, &format!(r#""notCopied": {failed}"#))).unwrap();

    let findings = [docs];
    let comparison = compare(&pcs, &findings);
    assert_eq!((comparison.saved.len(), comparison.folders.len()), (1, 2));
    put(&place.join("a.txt"), "newer");
    assert_eq!(names(&compare(&pcs, &findings).changed), ["a.txt"]);
}

#[test]
fn an_encrypted_copy_counts_as_far_as_it_can_be_seen() {
    let pcs = TwoPcs::new();
    let (docs, place) = docs(&pcs);
    let lock = LockedKey::new(PASSWORD.into()).unwrap();
    let summary = pcs.save_with(&[&docs], Some(&lock));
    let findings = [docs];
    let comparison = compare(&pcs, &findings);
    assert!(comparison.is_locked && comparison.saved.len() == 1 && comparison.folders[0].is_encrypted);

    put(&place.join("a.txt"), "first");
    assert_eq!(names(&compare(&pcs, &findings).changed), ["a.txt"], "only the password can show the content");
    let mut copies = own_copies(&pcs);
    assert_eq!(copies.unlock("wrong password"), Err(Message::WrongPassword));
    copies.unlock(PASSWORD).unwrap();
    let comparison = copies.compare(&findings, &AtomicBool::new(false)).report;
    assert!(!comparison.is_locked && comparison.saved.len() == 1);
    put(&place.join("a.txt"), "FIRST");
    assert_eq!(names(&copies.compare(&findings, &AtomicBool::new(false)).report.changed), ["a.txt"]);

    for (index, name) in ["wipecheck-key.age", "wipecheck-key-2.age"].iter().enumerate() {
        fs::write(Path::new(&summary.folder).join(name), "damaged").unwrap();
        assert_eq!(compare(&pcs, &findings).changed.len(), 1 - index, "nobody can open a copy without its key");
    }
}

#[test]
fn copies_of_another_windows_or_on_its_drive_do_not_count() {
    let pcs = TwoPcs::new();
    let (docs, _) = docs(&pcs);
    pcs.save(&[&docs]);
    let find = |system: &SystemInfo| OwnCopies::find(&system.pc(), &system.copy_places).is_some();
    assert!(find(&pcs.old));
    assert!(!find(&SystemInfo { installed_at: Some(3), ..pcs.old.clone() }));
    assert!(!find(&SystemInfo { installed_at: None, ..pcs.old.clone() }));

    fs::rename(pcs.copies(), pcs.old.home.join("backup")).unwrap();
    let report = scan_all(&pcs.old).report;
    assert!(report.items.iter().any(|item| item.title == Message::EarlierCopy));
    assert!(report.comparison.is_none(), "it goes away together with Windows");
}

#[test]
fn a_link_to_another_folder_is_named_because_its_files_are_in_no_copy() {
    let pcs = TwoPcs::new();
    let (docs, place) = docs(&pcs);
    let outside = pcs.old.home.join("outside");
    put(&outside.join("o.txt"), "outside");
    let link = place.join("link");
    let status = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&link).arg(&outside).output().unwrap().status;
    assert!(status.success());
    let summary = pcs.save(&[&docs]);
    let comparison = compare(&pcs, &[docs]);
    assert_eq!((comparison.saved.len(), comparison.links.len()), (1, 1));
    assert_eq!(comparison.links[0].path, summary.links[0].path);
}

#[test]
fn a_new_program_changes_the_list_of_programs() {
    let pcs = TwoPcs::new();
    let find =
        |system: &SystemInfo| scan_all(system).findings.into_iter().find(|one| one.item.category == Category::Apps);
    pcs.save(&[&find(&pcs.old).unwrap()]);
    assert_eq!(compare(&pcs, &[find(&pcs.old).unwrap()]).saved.len(), 1);
    let mut newer = pcs.old.clone();
    newer.apps.push(InstalledApp { name: "Krita".into(), version: "6".into(), folder: None });
    assert_eq!(compare(&pcs, &[find(&newer).unwrap()]).changed.len(), 1);
}

#[test]
fn copies_in_several_folders_count_together() {
    let mut pcs = TwoPcs::new();
    let (docs, _) = docs(&pcs);
    pcs.save(&[&docs]);
    let other = pcs.root.path().join("other");
    fs::rename(pcs.copies(), &other).unwrap();
    let notes = pcs.old.home.join("notes");
    put(&notes.join("n.txt"), "note");
    let notes = folder(Category::Files, &notes);
    pcs.save(&[&notes]);
    pcs.old.copy_places.push(other);
    let comparison = compare(&pcs, &[docs, notes]);
    assert_eq!((comparison.saved.len(), comparison.folders.len()), (2, 2));
}

#[test]
fn reading_the_copy_finds_what_is_damaged_or_gone() {
    let pcs = TwoPcs::new();
    let (docs, _) = docs(&pcs);
    let notes = pcs.old.home.join("notes");
    put(&notes.join("n.txt"), "note");
    let findings = [docs, folder(Category::Files, &notes)];
    let summary = pcs.save(&findings.iter().collect::<Vec<_>>());
    let is_cancelled = AtomicBool::new(false);
    let compared = own_copies(&pcs).compare(&findings, &is_cancelled);
    let mut damage = Damage::default();
    let mut check = || check_copies(&compared, &mut damage, &is_cancelled, &|_| {}).unwrap();
    let good = check();
    assert_eq!((good.file_count, good.bad_count, good.unknown_copies), (3, 0, 0));

    let (a, b) = (in_copy(&summary, "a.txt"), in_copy(&summary, "b.txt"));
    let time = age(&a);
    fs::write(&a, "FIRST").unwrap();
    set_time(&a, time);
    let away = b.with_extension("away");
    fs::rename(&b, &away).unwrap();
    let bad = check();
    assert_eq!((bad.bad_count, bad.bad_items.as_slice()), (2, &[findings[0].item.id.clone()][..]));
    is_cancelled.store(true, std::sync::atomic::Ordering::Relaxed);
    let stopped = check();
    assert_eq!((stopped.cancelled, stopped.bad_items.len()), (true, 1), "what was damaged stays damaged");

    fs::rename(&away, &b).unwrap();
    let mut again = own_copies(&pcs).compare(&findings, &AtomicBool::new(false));
    again.note_damage(&damage);
    assert_eq!(again.report.damaged, [findings[0].item.id.clone()], "another scan does not read the copy");
    fs::rename(&summary.folder, format!("{}-unplugged", summary.folder)).unwrap();
    let gone = check_copies(&compared, &mut damage, &is_cancelled, &|_| {});
    assert_eq!(gone.unwrap_err(), Message::CopyNotConnected);
}

#[test]
fn an_encrypted_copy_is_lost_with_its_keys() {
    let pcs = TwoPcs::new();
    let (docs, _) = docs(&pcs);
    let lock = LockedKey::new(PASSWORD.into()).unwrap();
    let summary = pcs.save_with(&[&docs], Some(&lock));
    let is_cancelled = AtomicBool::new(false);
    let compared = own_copies(&pcs).compare(&[docs], &is_cancelled);
    for (index, name) in ["wipecheck-key.age", "wipecheck-key-2.age"].iter().enumerate() {
        fs::write(Path::new(&summary.folder).join(name), "damaged").unwrap();
        let check = check_copies(&compared, &mut Damage::default(), &is_cancelled, &|_| {}).unwrap();
        assert_eq!((check.bad_count, check.bad_items.len()), (index + 1, index));
    }
}

#[test]
fn a_list_of_checksums_that_has_lost_lines_proves_nothing() {
    let pcs = TwoPcs::new();
    let (docs, _) = docs(&pcs);
    let notes = pcs.old.home.join("notes");
    put(&notes.join("n.txt"), "note");
    let findings = [docs, folder(Category::Files, &notes)];
    let summary = pcs.save(&findings.iter().collect::<Vec<_>>());
    let is_cancelled = AtomicBool::new(false);
    let compared = own_copies(&pcs).compare(&findings, &is_cancelled);
    let check = || check_copies(&compared, &mut Damage::default(), &is_cancelled, &|_| {}).unwrap();

    let file = Path::new(&summary.folder).join("checksums.sha256");
    let text = fs::read_to_string(&file).unwrap();
    let kept: Vec<_> = text.lines().filter(|line| !line.ends_with("b.txt")).collect();
    fs::write(&file, kept.join("\n")).unwrap();
    let short = check();
    assert_eq!((short.bad_count, short.bad_items), (1, vec![findings[0].item.id.clone()]));
    assert!(short.bad_files[0].ends_with("checksums.sha256"));
    fs::remove_file(&file).unwrap();
    let gone = check();
    assert_eq!((gone.bad_count, gone.bad_items.len(), gone.unknown_copies), (1, 2, 0));

    let list = Path::new(&summary.folder).join("manifest.json");
    let text = fs::read_to_string(&list).unwrap().replace("checkedFiles", "writtenByAnOlderVersion");
    fs::write(&list, text).unwrap();
    let compared = own_copies(&pcs).compare(&findings, &is_cancelled);
    let older = check_copies(&compared, &mut Damage::default(), &is_cancelled, &|_| {}).unwrap();
    assert_eq!((older.bad_count, older.bad_items.len(), older.unknown_copies), (0, 0, 1));
}

#[test]
fn a_folder_that_took_the_name_of_another_is_read() {
    let pcs = TwoPcs::new();
    let (slots, outside) = (pcs.old.home.join("slots"), pcs.old.home.join("outside"));
    let time = SystemTime::now() - Duration::from_secs(86_400);
    for (slot, content) in [(slots.join("one"), "level 1"), (outside.join("one"), "level 7")] {
        let file = slot.join(r"deep\save.dat");
        put(&file, content);
        set_time(&file, time);
    }
    sleep(Duration::from_millis(1_100));
    let slots_item = folder(Category::Files, &slots);
    pcs.save(&[&slots_item]);
    let findings = [slots_item];
    assert_eq!(compare(&pcs, &findings).saved.len(), 1);

    /* Files keep both of their times when the folder around them gets another name. */
    sleep(Duration::from_millis(2_100));
    fs::remove_dir_all(slots.join("one")).unwrap();
    fs::rename(outside.join("one"), slots.join("one")).unwrap();
    assert_eq!(names(&compare(&pcs, &findings).changed), ["save.dat"]);
}

#[test]
fn a_wrong_password_is_named_also_when_other_copies_have_none() {
    let mut pcs = TwoPcs::new();
    let (docs, _) = docs(&pcs);
    pcs.save(&[&docs]);
    let other = pcs.root.path().join("other");
    fs::rename(pcs.copies(), &other).unwrap();
    pcs.save_with(&[&docs], Some(&LockedKey::new(PASSWORD.into()).unwrap()));
    pcs.old.copy_places.push(other);
    let mut copies = own_copies(&pcs);
    assert_eq!(copies.unlock("wrong password"), Err(Message::WrongPassword));
    assert_eq!(copies.unlock(PASSWORD), Ok(()));
}
