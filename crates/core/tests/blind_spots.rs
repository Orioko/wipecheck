//! Places that are easy to forget: hidden folders, loose files and `LocalLow`.

mod common;
#[path = "common/scan_all.rs"]
mod scan_all;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use common::{long_path, save};
use scan_all::scan_all;
use tempfile::TempDir;
use wipecheck_core::Finding;
use wipecheck_core::model::{Category, Fate};
use wipecheck_core::sandbox::create_sandbox;
use wipecheck_core::sandbox::repos::create_repo;

struct Scanned {
    _guard: TempDir,
    root: PathBuf,
    findings: Vec<Finding>,
}

fn put(home: &Path, file: &str, bytes: usize) {
    let file = home.join(file);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, vec![0; bytes]).unwrap();
}

static SCANNED: LazyLock<Scanned> = LazyLock::new(|| {
    let guard = TempDir::new().unwrap();
    let root = long_path(&guard);
    let system = create_sandbox(&root).unwrap();
    let home = &system.home;
    create_repo(&home.join(".dotfiles")).unwrap();
    put(home, r".config\tool\settings.json", 100);
    put(home, r".config\tool\.env", 7);
    put(home, r".cursor\mcp.json", 50);
    put(home, r".cursor\extensions\theme\package.json", 9_000);
    put(home, r".cursor\extensions\extensions.json", 9_000);
    put(home, r".nuget\packages\library.dll", 9_000);
    put(home, r".gnupg\private-keys-v1.d\one.key", 300);
    put(home, "todo.txt", 20);
    put(home, "NTUSER.DAT", 9_000);
    put(home, r"AppData\LocalLow\Studio\Lantern\Saves\one.sav", 400);
    put(home, r"AppData\LocalLow\Studio\Lantern\Unity\analytics.json", 9_000);
    put(home, r"AppData\LocalLow\Studio\Only Logs\Player.log", 9_000);
    put(home, r"AppData\LocalLow\Microsoft\Cache\one.bin", 9_000);
    Scanned { _guard: guard, findings: scan_all(&system).findings, root }
});

fn find(category: Category, title: &str) -> &'static Finding {
    let mut findings = SCANNED.findings.iter();
    let found = findings.find(|finding| finding.item.category == category && finding.item.title.to_string() == title);
    found.unwrap_or_else(|| panic!("{title} is missing"))
}

#[test]
fn repositories_and_secrets_in_hidden_folders_are_found() {
    assert_eq!(find(Category::Code, ".dotfiles").item.fate, Fate::Lost);
    assert_eq!(find(Category::Secrets, "tool").item.reason.to_string(), "1 .env file");
    assert_eq!(find(Category::Secrets, "GPG keys").item.size_bytes, Some(300));
}

#[test]
fn other_hidden_folders_make_one_item_without_caches() {
    let hidden = find(Category::Settings, "Hidden folders of other apps");
    assert_eq!(hidden.item.detail.as_ref().unwrap().to_string(), ".config, .cursor");
    assert_eq!(hidden.item.size_bytes, Some(157));
    let copy = save(hidden, &SCANNED.root);
    assert!(copy.join(r".config\tool\settings.json").is_file());
    assert!(copy.join(r".cursor\mcp.json").is_file());
    assert!(!copy.join(r".cursor\extensions").exists());
}

#[test]
fn loose_files_are_listed_without_the_ones_that_belong_to_windows() {
    let files = find(Category::Files, "Files in your home folder");
    assert_eq!(files.item.size_bytes, Some(20));
    assert!(save(files, &SCANNED.root).join("todo.txt").is_file());
}

#[test]
fn unity_saves_are_told_from_logs_and_analytics() {
    assert_eq!(find(Category::Games, "Lantern").item.size_bytes, Some(400));
    assert!(
        !SCANNED
            .findings
            .iter()
            .any(|finding| ["Only Logs", "Cache"].contains(&finding.item.title.to_string().as_str()))
    );
}
