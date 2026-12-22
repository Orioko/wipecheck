//! Programs of the old PC come back through winget. Every winget here is a script that installs nothing.

#[path = "common/scan_all.rs"]
mod scan_all;
#[path = "common/two_pcs.rs"]
mod two_pcs;

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use scan_all::scan_all;
use two_pcs::{TwoPcs, list, put, read};
use wipecheck_core::model::Category;
use wipecheck_core::winget::{InstallOutcome, InstallProgress, ProgramsReport, install_programs};
use wipecheck_core::{Finding, Message};

fn fake_winget(folder: &Path, script: &str) -> PathBuf {
    let program = folder.join("fake.cmd");
    fs::write(&program, format!("@echo off\r\n{script}\r\n")).unwrap();
    program
}

fn save_programs(pcs: &TwoPcs) {
    let findings = scan_all(&pcs.old).findings;
    let is_list = |finding: &&Finding| finding.item.category == Category::Apps;
    let summary = pcs.save(&[findings.iter().find(is_list).unwrap()]);
    assert!(summary.failed.is_empty());
}

fn names(report: &ProgramsReport, is_wanted: impl Fn(&&wipecheck_core::winget::ProgramChoice) -> bool) -> Vec<String> {
    report.programs.iter().filter(is_wanted).map(|program| program.name.clone()).collect()
}

#[test]
fn a_copy_knows_which_programs_can_come_back() {
    let mut pcs = TwoPcs::new();
    pcs.new.apps =
        pcs.old.apps.iter().filter(|app| ["Firefox", "Wacom Tablet"].contains(&app.name.as_str())).cloned().collect();
    save_programs(&pcs);
    let report = pcs.plan().report;
    let programs = report.programs.unwrap();
    assert!(report.has_program_list && programs.has_winget);
    assert_eq!(programs.programs.len(), 7);
    assert_eq!(names(&programs, |program| program.is_component), ["Microsoft Visual C++ v14 Redistributable (x64)"]);
    assert_eq!(names(&programs, |program| program.is_installed), ["Firefox"]);
    assert_eq!(programs.by_hand, ["Epson Scan 2"]);

    let saved = list(&pcs.copies());
    let checksums = saved.iter().find(|file| file.ends_with("checksums.sha256")).unwrap();
    for name in ["installed-programs.txt", "programs.json", "winget.json"] {
        assert!(saved.iter().any(|file| file.ends_with(name)) && read(checksums).contains(name), "{name}");
    }
}

#[test]
fn without_winget_a_copy_still_has_the_names() {
    for script in [None, Some("exit /b 1"), Some("echo damaged> %3")] {
        let mut pcs = TwoPcs::new();
        pcs.old.winget = script.map(|script| fake_winget(pcs.root.path(), script));
        save_programs(&pcs);
        let report = pcs.plan().report;
        assert!(report.has_program_list && report.programs.is_none(), "{script:?}");
    }
}

#[test]
fn only_programs_of_the_copy_can_be_installed() {
    let mut pcs = TwoPcs::new();
    let log = pcs.root.path().join("log.txt");
    save_programs(&pcs);
    pcs.new.winget = Some(fake_winget(pcs.root.path(), &format!("echo %*>> \"{}\"", log.display())));
    let is_cancelled = AtomicBool::new(false);
    let install = |pcs: &TwoPcs, ids: &[&str]| {
        let ids: Vec<_> = ids.iter().map(|id| (*id).to_owned()).collect();
        pcs.plan().install(&ids, &is_cancelled, &|_| {})
    };
    assert_eq!(install(&pcs, &["Some.Other", "--manifest"]), Err(Message::NothingSelected));
    assert!(!log.exists());
    assert_eq!(install(&pcs, &["Some.Other", "Mozilla.Firefox"]), Ok(()));
    let said = read(&log);
    assert!(said.starts_with("install --id Mozilla.Firefox --source winget "), "{said}");
    assert_eq!(said.lines().count(), 1);

    pcs.new.winget = None;
    assert_eq!(install(&pcs, &["Mozilla.Firefox"]), Err(Message::WingetMissing));
    pcs.new.winget = Some(pcs.root.path().join("gone.exe"));
    assert_eq!(install(&pcs, &["Mozilla.Firefox"]), Err(Message::WingetMissing));
}

#[test]
fn every_program_tells_how_it_went() {
    let folder = tempfile::tempdir().unwrap();
    let codes = [
        ("A.Good", 0, InstallOutcome::Installed),
        ("A.Old", -1_978_335_135, InstallOutcome::AlreadyThere),
        ("A.Restart", -1_978_334_967, InstallOutcome::NeedsRestart),
        ("A.Offline", -1_978_335_224, InstallOutcome::Failed { message: Message::InstallOffline }),
        ("A.Refused", -2_147_023_673, InstallOutcome::Failed { message: Message::InstallDeclined }),
        ("A.Broken", 1, InstallOutcome::Failed { message: Message::InstallFailed { code: "0x00000001".into() } }),
    ];
    let script: String = codes.iter().map(|(id, code, _)| format!("if %3=={id} exit /b {code}\r\n")).collect();
    let winget = fake_winget(folder.path(), &script);
    let heard = RefCell::new(Vec::new());
    let notify = |progress: InstallProgress| heard.borrow_mut().push((progress.id, progress.outcome));
    install_programs(&winget, &codes.clone().map(|(id, ..)| id), &AtomicBool::new(false), &notify).unwrap();
    let expected =
        codes.into_iter().flat_map(|(id, _, outcome)| [(id.to_owned(), None), (id.to_owned(), Some(outcome))]);
    assert_eq!(heard.into_inner(), expected.collect::<Vec<_>>());
}

#[test]
fn stopping_waits_for_the_program_that_is_being_installed() {
    let folder = tempfile::tempdir().unwrap();
    let log = folder.path().join("log.txt");
    let winget = fake_winget(folder.path(), &format!("echo %3>> \"{}\"", log.display()));
    let is_cancelled = AtomicBool::new(false);
    let count = RefCell::new(0);
    let stop_during_the_first = |progress: InstallProgress| {
        *count.borrow_mut() += 1;
        assert_eq!(progress.id, "A.One");
        is_cancelled.store(true, Ordering::Relaxed);
    };
    install_programs(&winget, &["A.One", "A.Two"], &is_cancelled, &stop_during_the_first).unwrap();
    assert_eq!((read(&log).trim(), count.into_inner()), ("A.One", 2));
}

#[test]
fn a_copy_that_was_changed_by_others_gives_no_strange_ids() {
    let pcs = TwoPcs::new();
    save_programs(&pcs);
    let file = list(&pcs.copies()).into_iter().find(|file| file.ends_with("programs.json")).unwrap();
    put(&file, r#"{"programs":[{"id":"A.B & calc","name":"Firefox"},{"id":"A.C","name":"C"}],"byHand":[]}"#);
    assert_eq!(names(&pcs.plan().report.programs.unwrap(), |_| true), ["C"]);
}
