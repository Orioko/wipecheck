//! Places outside of the usual folders, and what must not be mixed up with them.

mod common;
#[path = "common/scan_all.rs"]
mod scan_all;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;

use common::{long_path, save};
use scan_all::scan_all;
use tempfile::TempDir;
use wipecheck_core::backup::create_backup;
use wipecheck_core::model::Fate;
use wipecheck_core::sandbox::create_sandbox;
use wipecheck_core::system::drives::{Drive, DriveKind};
use wipecheck_core::system::{Pc, SystemInfo};
use wipecheck_core::{CopyPlan, Finding, Message, SkippedFolders, scan};

/// The folder `disk` plays a drive, and `disk\Users\home` is the profile on it.
struct Lab {
    _guard: TempDir,
    disk: PathBuf,
    system: SystemInfo,
}

fn lab() -> Lab {
    let guard = TempDir::new().unwrap();
    let disk = long_path(&guard).join("disk");
    let mut system = create_sandbox(&disk.join("Users")).unwrap();
    system.drives = vec![Drive {
        root: disk.clone(),
        label: String::new(),
        kind: DriveKind::Fixed,
        is_portable: false,
        is_beside_windows: Some(false),
        free_bytes: 1 << 40,
        total_bytes: 1 << 41,
    }];
    Lab { _guard: guard, disk, system }
}

fn put(file: &Path, content: &str) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, content).unwrap();
}

fn is_copied(findings: &[Finding], file: &Path) -> bool {
    findings.iter().any(|found| match &found.copy {
        Some(CopyPlan::Paths { paths, exclude, .. }) => {
            paths.iter().any(|path| file.starts_with(path)) && !exclude.iter().any(|path| file.starts_with(path))
        }
        _ => false,
    })
}

fn find<'a>(findings: &'a [Finding], title: &str) -> &'a Finding {
    findings.iter().find(|found| found.item.title.to_string() == title).unwrap_or_else(|| panic!("{title} is missing"))
}

#[test]
fn nothing_is_silently_left_out() {
    let lab = lab();
    let home = &lab.system.home;
    let files = [
        lab.disk.join(r"Users\Public\Documents\family.docx"),
        lab.disk.join(r"Users\Public\note.txt"),
        lab.disk.join(r"Users\alex\Documents\thesis.docx"),
        lab.disk.join(r"Users\Shared files\plan.docx"),
        lab.disk.join(r"Recovery\photos\img.jpg"),
        lab.disk.join(r"Intel\market-research.docx"),
        home.join(r"3D Objects\model.blend"),
        home.join(r"Contacts\alex.contact"),
        home.join(r"Saved Games\slot1.sav"),
        home.join(r".gemini\extensions\mine\tool.js"),
        home.join(r".gradle\gradle.properties"),
        home.join(r".cargo\config.toml"),
    ];
    for file in &files {
        put(file, "the only copy");
    }
    let findings = scan_all(&lab.system).findings;
    for file in &files {
        assert!(is_copied(&findings, file), "{} is in no item", file.display());
    }
}

#[test]
fn another_account_is_reported_as_not_checked() {
    let lab = lab();
    put(&lab.disk.join(r"Users\alex\NTUSER.DAT"), "registry");
    put(&lab.disk.join(r"Users\alex\AppData\Roaming\game\one.sav"), "save");
    put(&lab.disk.join(r"Users\Default\NTUSER.DAT"), "registry");
    let result = scan_all(&lab.system);
    let [problem] = result.report.problems.as_slice() else { panic!("{:?}", result.report.problems) };
    assert!(problem.path.ends_with("alex"));
    assert_eq!(problem.message, Message::OtherAccount);
}

#[test]
fn files_that_windows_makes_do_not_fill_a_folder() {
    let lab = lab();
    put(&lab.system.home.join(r"3D Objects\desktop.ini"), "[.ShellClassInfo]");
    put(&lab.disk.join(r"Users\Public\Desktop\Some program.lnk"), "shortcut");
    put(&lab.disk.join(r"Users\Public\Libraries\RecordedTV.library-ms"), "library");
    put(&lab.disk.join(r"Users\Public\Music\desktop.ini"), "[.ShellClassInfo]");
    let findings = scan_all(&lab.system).findings;
    let titles: Vec<_> = findings.iter().map(|found| found.item.title.to_string()).collect();
    assert!(!titles.iter().any(|title| title == "3D Objects" || title.starts_with("Public")), "{titles:?}");
}

#[test]
fn an_earlier_copy_is_named_but_neither_searched_nor_copied_again() {
    let lab = lab();
    put(&lab.disk.join(r"Work\.env"), "KEY=demo");
    put(&lab.disk.join(r"Work\a.txt"), "1");
    let copy_all = |findings: &[Finding]| {
        let lost: Vec<_> =
            findings.iter().filter(|found| found.item.can_copy && found.item.fate == Fate::Lost).collect();
        let destination = lab.disk.join("wipecheck-backup");
        create_backup(&lost, &Pc::default(), &destination.to_string_lossy(), None, &AtomicBool::new(false), &|_| {})
            .unwrap()
    };
    let before = scan_all(&lab.system).findings;
    let summary = copy_all(&before);

    let after = scan_all(&lab.system).findings;
    let earlier = find(&after, "Earlier copy by Wipecheck");
    assert_eq!((earlier.item.path.as_str(), earlier.item.can_copy), (summary.folder.as_str(), false));
    assert_eq!(after.len(), before.len() + 1);
    assert!(copy_all(&after).failed.is_empty());
}

#[test]
fn a_project_with_a_similar_name_is_no_copy() {
    let lab = lab();
    let work = lab.disk.join("Work");
    put(&work.join(r"wipecheck-extension\manifest.json"), r#"{"manifest_version": 3}"#);
    put(&work.join(r"wipecheck-extension\.env"), "KEY=demo");
    put(&work.join(r"wipecheck-2026-12-22-18-00-37\manifest.json"), r#"[{"name": "page"}]"#);
    put(&work.join(r"wipecheck-2026-12-22-18-00-37\thesis.txt"), "1");
    let findings = scan_all(&lab.system).findings;
    assert!(!findings.iter().any(|found| found.item.title.to_string() == "Earlier copy by Wipecheck"));
    for file in [r"wipecheck-extension\.env", r"wipecheck-2026-12-22-18-00-37\thesis.txt"] {
        assert!(is_copied(&findings, &work.join(file)), "{file}");
    }
}

#[test]
fn a_link_to_a_folder_that_nobody_looks_into_is_mentioned() {
    let lab = lab();
    let hidden = lab.system.roaming.join(r"tool\work");
    put(&hidden.join("thesis.txt"), "only here");
    let only_link = lab.disk.join("Papers");
    fs::create_dir_all(&only_link).unwrap();
    let links = [only_link.join("work"), lab.system.home.join("work")];
    for link in &links {
        let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(&hidden).output().unwrap();
        assert!(made.status.success());
    }
    let harmless = lab.system.home.join("same-work");
    fs::create_dir_all(lab.system.home.join("projects")).unwrap();
    let mut made = Command::new("cmd");
    made.args(["/c", "mklink", "/J"]).arg(&harmless).arg(lab.system.home.join("projects"));
    assert!(made.output().unwrap().status.success());

    let problems = scan_all(&lab.system).report.problems;
    assert!(!problems.iter().any(|problem| problem.path == harmless.to_string_lossy()), "{problems:?}");
    for place in [&only_link, &links[1]] {
        let is_named = |path: &str| path == place.to_string_lossy();
        let found = problems.iter().find(|problem| is_named(&problem.path));
        assert_eq!(found.map(|found| &found.message), Some(&Message::LinkedFolders { count: 1 }), "{problems:?}");
    }
}

#[test]
fn the_newest_notes_are_copied_with_the_database() {
    let lab = lab();
    let notes = lab.system.local.join(r"Packages\Microsoft.MicrosoftStickyNotes_8wekyb3d8bbwe\LocalState");
    put(&notes.join("plum.sqlite"), "old");
    put(&notes.join("plum.sqlite-wal"), "new");
    let findings = scan_all(&lab.system).findings;
    let found = find(&findings, "Sticky Notes");
    assert_eq!(found.item.size_bytes, Some(6));
    assert!(save(found, lab.disk.parent().unwrap()).join("plum.sqlite-wal").is_file());
}

#[test]
fn skipped_folders_are_left_out_of_sizes_and_texts() {
    let lab = lab();
    let vault = lab.system.home.join("Second Brain");
    let repo = lab.system.home.join(r"projects\landing-page");
    put(&vault.join(r"attachments\big.bin"), &"x".repeat(10_000));
    put(&repo.join(r"data\big.bin"), &"x".repeat(10_000));
    let skipped = SkippedFolders::new(vec![vault.join("attachments"), repo.join("data")]);
    let findings = scan(&lab.system, &skipped, &AtomicBool::new(false), &|_| {}).unwrap().findings;
    assert_eq!(find(&findings, "Second Brain").item.size_bytes, Some(5));
    assert!(!findings.iter().any(|found| found.item.title.to_string() == "landing-page (ignored files)"));
}
