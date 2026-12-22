//! Where the files of a copy would go. Only plans are made here, because the copies name folders of a real drive.

#[path = "common/two_pcs.rs"]
mod two_pcs;

use std::fs::{self, File};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;

use serde_json::{Value, json};
use tempfile::TempDir;
use two_pcs::{TwoPcs, folder, list, put, read};
use wipecheck_core::Message;
use wipecheck_core::model::Category;
use wipecheck_core::restore::{MovedDrives, RestorePlan, RestoreReport, locate_sources};

/// Makes a copy by hand. Every item gets one file.
fn write_copy(copy: &Path, entries: &[Value]) {
    for entry in entries {
        let saved_in = entry["savedIn"].as_str().unwrap();
        let name = entry["file"].as_str().unwrap_or("file.txt");
        if !saved_in.contains("..") {
            put(&copy.join(saved_in).join(name), "saved");
        }
    }
    put(&copy.join("manifest.json"), &Value::from(entries).to_string());
}

fn report_of(copy: &Path, pcs: &TwoPcs) -> RestoreReport {
    let sources = locate_sources(copy);
    RestorePlan::new(&sources[0], &pcs.new, &MovedDrives::new()).report
}

fn old_entry(path: &str, saved_in: &str, file: &str) -> Value {
    json!({
        "title": "Demo", "originalPath": path, "savedIn": saved_in, "file": file,
        "complete": true, "notCopied": [], "linksNotFollowed": [],
    })
}

#[test]
fn copies_of_the_first_versions_still_find_their_places() {
    let (root, pcs) = (TempDir::new().unwrap(), TwoPcs::new());
    write_copy(
        root.path(),
        &[
            old_entry(r"C:\Users\sam", r"settings\Hidden folders (1)", ".npmrc"),
            old_entry(r"C:\Users\sam\Desktop", r"files\Desktop (2)", "tax.pdf"),
            old_entry(
                r"C:\Users\sam\AppData\Roaming\Code\User\settings.json",
                r"settings\VS Code (3)",
                "settings.json",
            ),
            old_entry(r"C:\Users\sam\Documents\key.kdbx", r"secrets\key.kdbx (4)", "key.kdbx"),
            old_entry("", r"apps\Installed programs (5)", "installed-programs.txt"),
        ],
    );
    let report = report_of(root.path(), &pcs);
    let home = |path: &str| pcs.new.home.join(path).to_string_lossy().into_owned();
    let paths: Vec<_> = report.items.iter().map(|item| item.path.clone()).collect();
    let expected = [
        pcs.new.home.to_string_lossy().into_owned(),
        home(r"OneDrive\Desktop"),
        home(r"AppData\Roaming\Code\User\settings.json"),
        home(r"Documents\key.kdbx"),
    ];
    assert_eq!(paths, expected);
    assert!(report.has_program_list && report.items.iter().all(|item| item.obstacle.is_none()));
}

#[test]
fn a_changed_list_cannot_reach_the_folders_of_windows() {
    let (root, pcs) = (TempDir::new().unwrap(), TwoPcs::new());
    let drive = pcs.new.system_drive.clone();
    let places = [
        format!(r"{drive}\Windows\System32"),
        format!(r"{drive}\Program Files\Git"),
        format!(r"{drive}\Users\All Users\Microsoft"),
        format!(r"{drive}\projects\..\Windows"),
        r"\\nas\share".to_owned(),
        r"projects\demo".to_owned(),
        r"\\?\C:\Windows".to_owned(),
    ];
    let entries: Vec<_> =
        places.iter().enumerate().map(|(index, path)| old_entry(path, &format!(r"code\{index}"), "a")).collect();
    write_copy(root.path(), &entries);
    for item in report_of(root.path(), &pcs).items {
        assert_eq!(item.obstacle, Some(Message::PlaceUnknown), "{}", item.old_path);
    }
}

#[test]
fn a_changed_list_cannot_read_outside_of_the_copy() {
    let (root, pcs) = (TempDir::new().unwrap(), TwoPcs::new());
    put(&root.path().join(r"outside\secret.txt"), "secret");
    let entries = [
        old_entry(r"C:\Users\sam\Desktop", r"..\outside", "secret.txt"),
        old_entry(r"C:\Users\sam\Documents", r"files\Documents (1)", "a.txt"),
    ];
    write_copy(&root.path().join("copy"), &entries);
    let report = report_of(&root.path().join("copy"), &pcs);
    assert_eq!((report.items.len(), report.absent.len()), (1, 1));
    assert!(report.items[0].old_path.ends_with("Documents"));
}

#[test]
fn an_older_whole_item_is_better_than_one_that_was_cut_short() {
    let (root, pcs) = (TempDir::new().unwrap(), TwoPcs::new());
    let mut cut_short = old_entry(r"C:\Users\sam\Desktop", r"files\Desktop (1)", "a.txt");
    cut_short["complete"] = false.into();
    let [older, newer] = ["10", "20"].map(|day| root.path().join(format!("wipecheck-2026-12-{day}-10-00-00")));
    write_copy(&older, &[old_entry(r"C:\Users\sam\Desktop", r"files\Desktop (1)", "a.txt")]);
    write_copy(&newer, &[cut_short.clone()]);
    let report = report_of(root.path(), &pcs);
    assert_eq!((report.items.len(), report.items[0].copied_at.as_str()), (1, "2026-12-10T10:00:00"));

    cut_short["notCopied"] = json!([{ "path": "locked.txt", "error": "in use" }]);
    write_copy(&newer, &[cut_short]);
    let report = report_of(root.path(), &pcs);
    assert_eq!(report.items[0].copied_at, "2026-12-20T10:00:00");
    assert!(!report.items[0].is_complete);
}

#[test]
fn a_changed_list_cannot_add_programs_that_start_with_windows() {
    let pcs = TwoPcs::new();
    let startup = r"Microsoft\Windows\Start Menu\Programs\Startup";
    let roaming = pcs.old.roaming.to_string_lossy().into_owned();
    let direct = pcs.old.roaming.join(startup).to_string_lossy().into_owned();
    let entries =
        [old_entry(&direct, r"files\Documents (1)", "a.cmd"), old_entry(&roaming, r"settings\Editor (2)", "a.json")];
    write_copy(&pcs.copies(), &entries);
    put(&pcs.copies().join(r"settings\Editor (2)").join(startup).join("b.cmd"), "saved");
    put(&pcs.copies().join("pc.json"), &serde_json::to_string(&pcs.old.pc()).unwrap());
    let summary = pcs.put_back(true);
    assert_eq!((summary.returned.len(), summary.failed.len()), (0, 2));
    assert!(list(&pcs.new.roaming.join(startup)).is_empty());
}

#[test]
fn a_browser_has_to_make_its_profile_first() {
    let pcs = TwoPcs::new();
    let firefox = pcs.old.roaming.join(r"Mozilla\Firefox\Profiles\old1.default-release");
    let chrome = pcs.old.local.join(r"Google\Chrome\User Data");
    put(&firefox.join("places.sqlite"), "saved history");
    put(&chrome.join(r"Profile 3\Bookmarks"), "saved");
    let findings =
        [&firefox, &chrome.join("Default"), &chrome.join("Profile 3")].map(|path| folder(Category::Browsers, path));
    pcs.save(&findings.iter().collect::<Vec<_>>());
    let obstacles: Vec<_> = pcs.plan().report.items.into_iter().map(|item| item.obstacle).collect();
    let missing = |app: &'static str| Some(Message::ProfileMissing { app: app.into() });
    assert_eq!(obstacles, [missing("Firefox"), None, missing("Chrome")]);

    let new_profile = pcs.new.roaming.join(r"Mozilla\Firefox\Profiles\new2.default-release");
    put(&new_profile.join("places.sqlite"), "new history");
    put(&new_profile.join("prefs.js"), "new");
    let item = pcs.plan().report.items.remove(0);
    assert_eq!((item.obstacle, item.path.as_str()), (None, &*new_profile.to_string_lossy()));

    let summary = pcs.put_back(false);
    assert!(summary.different.iter().any(|different| different.id == item.id), "a new profile is not the saved one");
    assert_eq!(read(&new_profile.join("places.sqlite")), "new history");
    pcs.put_back(true);
    assert_eq!(list(&new_profile), [new_profile.join("places.sqlite")]);
    assert_eq!(read(&new_profile.join("places.sqlite")), "saved history");
}

#[test]
fn a_running_browser_would_write_over_the_files() {
    let pcs = TwoPcs::new();
    let bookmarks = r"Google\Chrome\User Data\Default\Bookmarks";
    pcs.save(&[&folder(Category::Browsers, pcs.old.local.join(bookmarks).parent().unwrap())]);
    let lock = pcs.new.local.join(r"Google\Chrome\User Data\lockfile");
    let held = File::options().write(true).create(true).truncate(true).share_mode(0).open(&lock).unwrap();
    assert_eq!(pcs.plan().report.items[0].open_app.as_deref(), Some("Chrome"));
    let summary = pcs.put_back(true);
    assert_eq!(summary.failed[0].failure.message, Message::AppStillOpen { app: "Chrome".into() });
    assert!(summary.returned.is_empty());
    assert_eq!(read(&pcs.new.local.join(bookmarks)), "{}");
    drop(held);
    fs::remove_file(lock).unwrap();
    assert_eq!(pcs.put_back(true).returned.len(), 1);
}

#[test]
fn a_locked_drive_is_not_a_missing_one() {
    let (root, mut pcs) = (TempDir::new().unwrap(), TwoPcs::new());
    write_copy(root.path(), &[old_entry(r"Q:\Work", r"files\Work (1)", "a.txt")]);
    pcs.new.closed_drives.push(r"Q:\".into());
    let report = report_of(root.path(), &pcs);
    assert_eq!(report.items[0].obstacle, Some(Message::DriveNotOpen));
    assert!(report.drives.is_empty());
}
