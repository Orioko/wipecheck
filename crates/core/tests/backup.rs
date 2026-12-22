#[path = "common/scan_all.rs"]
mod scan_all;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

use scan_all::scan_all;
use tempfile::TempDir;
use wipecheck_core::backup::{check_drive, create_backup};
use wipecheck_core::model::{BackupSummary, Fate};
use wipecheck_core::sandbox::create_sandbox;
use wipecheck_core::system::Pc;
use wipecheck_core::{Finding, Message};

static NOT_CANCELLED: AtomicBool = AtomicBool::new(false);

struct Saved {
    root: TempDir,
    findings: Vec<Finding>,
    summary: BackupSummary,
}

static SAVED: LazyLock<Saved> = LazyLock::new(|| {
    let root = TempDir::new().unwrap();
    let findings = scan_all(&create_sandbox(root.path()).unwrap()).findings;
    let at_risk: Vec<_> = findings.iter().filter(|finding| finding.item.fate == Fate::Lost).collect();
    let destination = root.path().join("backup");
    let summary =
        create_backup(&at_risk, &Pc::default(), &destination.to_string_lossy(), None, &NOT_CANCELLED, &|_| {}).unwrap();
    Saved { root, findings, summary }
});

fn saved_folder(category: &str, title: &str) -> PathBuf {
    let entries = fs::read_dir(Path::new(&SAVED.summary.folder).join(category)).unwrap();
    let mut folders = entries.map(|entry| entry.unwrap().path());
    folders.find(|folder| folder.file_name().unwrap().to_string_lossy().starts_with(title)).unwrap()
}

fn finding(title: &str) -> &'static Finding {
    SAVED.findings.iter().find(|finding| finding.item.title.to_string() == title).unwrap()
}

#[test]
fn every_item_is_copied_and_listed_in_the_manifest() {
    assert!(SAVED.summary.failed.is_empty(), "{:?}", SAVED.summary.failed);
    let manifest = fs::read_to_string(Path::new(&SAVED.summary.folder).join("manifest.json")).unwrap();
    let manifest: Vec<serde_json::Value> = serde_json::from_str(&manifest).unwrap();
    assert_eq!(manifest.len(), SAVED.summary.saved.len());
    assert!(manifest.iter().all(|entry| entry["complete"] == true && entry["originalPath"].is_string()));
}

#[test]
fn a_saved_repository_keeps_its_history_and_ignored_data() {
    let repo = saved_folder("code", "shop-api");
    let git = |args: &[&str]| Command::new("git").arg("-C").arg(&repo).args(args).output().unwrap();
    let log = git(&["log", "--oneline", "origin/main..main"]);
    assert_eq!(String::from_utf8_lossy(&log.stdout).lines().count(), 2);
    assert!(git(&["fsck", "--strict"]).status.success());
    assert!(repo.join(r"data\orders.sqlite").is_file());
    assert!(!repo.join("node_modules").exists());
}

#[test]
fn secrets_are_copied_byte_for_byte() {
    let original = Path::new(&finding("SSH key").item.path).join("id_ed25519");
    let copy = saved_folder("secrets", "SSH key").join("id_ed25519");
    assert_eq!(fs::read(copy).unwrap(), fs::read(original).unwrap());
}

#[test]
fn bad_destinations_are_rejected_before_anything_is_written() {
    let desktop = finding("Desktop");
    let try_saving = |destination: &str| {
        create_backup(&[desktop], &Pc::default(), destination, None, &NOT_CANCELLED, &|_| {}).unwrap_err().to_string()
    };
    assert!(try_saving("backup").contains("full path"));

    let inside = Path::new(&desktop.item.path).join("copy");
    assert!(try_saving(&inside.to_string_lossy()).contains("inside"));
    let sneaky = SAVED.root.path().join(r"other\..\home\Desktop\copy");
    assert!(try_saving(&sneaky.to_string_lossy()).contains("inside"));
    assert!(!inside.exists());
}

#[test]
fn the_drive_with_windows_is_refused_in_any_spelling() {
    let home = SAVED.root.path().canonicalize().unwrap().to_string_lossy().into_owned();
    let plain = home.trim_start_matches(r"\\?\");
    let drive = &plain[..2];
    for place in [plain, &plain.to_lowercase(), &home, &format!(r"{plain}\not\there\yet")] {
        assert!(check_drive(Path::new(place), drive).is_err(), "{place}");
    }
    assert_eq!(check_drive(Path::new(plain), "0:"), Ok(()));
}

#[test]
fn links_to_other_folders_are_reported_because_their_content_is_not_copied() {
    let root = TempDir::new().unwrap();
    let system = create_sandbox(root.path()).unwrap();
    let desktop_folder = system.home.join("Desktop");
    let outside = root.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("only-here.txt"), "demo").unwrap();
    fs::create_dir_all(desktop_folder.join("inside")).unwrap();
    for (link, target) in [("to-outside", &outside), ("to-inside", &desktop_folder.join("inside"))] {
        let link = desktop_folder.join(link);
        assert!(
            Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(target).output().unwrap().status.success()
        );
    }

    let findings = scan_all(&system).findings;
    let desktop = findings.iter().find(|finding| finding.item.title.to_string() == "Desktop").unwrap();
    let destination = root.path().join("backup");
    let summary =
        create_backup(&[desktop], &Pc::default(), &destination.to_string_lossy(), None, &NOT_CANCELLED, &|_| {})
            .unwrap();
    let [link] = summary.links.as_slice() else { panic!("{:?}", summary.links) };
    assert!(link.path.ends_with("to-outside") && link.target.ends_with("outside"));
    let manifest = fs::read_to_string(Path::new(&summary.folder).join("manifest.json")).unwrap();
    assert!(manifest.contains("to-outside"));
}

#[test]
fn a_linked_file_is_saved_with_its_content() {
    let root = TempDir::new().unwrap();
    let system = create_sandbox(root.path()).unwrap();
    let outside = root.path().join("outside.txt");
    fs::write(&outside, "linked").unwrap();
    let desktop_folder = system.home.join("Desktop");
    if std::os::windows::fs::symlink_file(&outside, desktop_folder.join("link.txt")).is_err() {
        eprintln!("skipped: this Windows account may not create links");
        return;
    }
    std::os::windows::fs::symlink_file(root.path().join("gone"), desktop_folder.join("broken.txt")).unwrap();

    let findings = scan_all(&system).findings;
    let desktop = findings.iter().find(|finding| finding.item.title.to_string() == "Desktop").unwrap();
    assert_eq!(desktop.item.size_bytes, Some(320_006));
    let summary = create_backup(
        &[desktop],
        &Pc::default(),
        &root.path().join("backup").to_string_lossy(),
        None,
        &NOT_CANCELLED,
        &|_| {},
    )
    .unwrap();
    assert!(summary.failed.is_empty(), "{:?}", summary.failed);
    let copy = fs::read_dir(Path::new(&summary.folder).join("files")).unwrap().next().unwrap().unwrap();
    assert_eq!(fs::read_to_string(copy.path().join("link.txt")).unwrap(), "linked");
}

#[test]
fn a_locked_file_is_reported_and_the_rest_is_copied() {
    use std::os::windows::fs::OpenOptionsExt;

    let root = TempDir::new().unwrap();
    let system = create_sandbox(root.path()).unwrap();
    fs::write(system.home.join(r"Desktop\notes.txt"), "demo").unwrap();
    let findings = scan_all(&system).findings;
    let desktop = findings.iter().find(|finding| finding.item.title.to_string() == "Desktop").unwrap();
    let locked = system.home.join(r"Desktop\tax-2026.pdf");
    let _lock = fs::OpenOptions::new().read(true).share_mode(0).open(locked).unwrap();

    let destination = root.path().join("backup");
    let summary =
        create_backup(&[desktop], &Pc::default(), &destination.to_string_lossy(), None, &NOT_CANCELLED, &|_| {})
            .unwrap();
    assert!(summary.saved.is_empty());
    assert!(summary.failed[0].message.to_string().starts_with("1 file could not be copied"));
    assert!(summary.failed[0].files[0].ends_with("tax-2026.pdf"));
    let category = fs::read_dir(Path::new(&summary.folder).join("files")).unwrap().next().unwrap().unwrap();
    assert!(category.path().join("notes.txt").is_file());
}

#[test]
fn one_locked_file_does_not_hold_back_its_neighbours() {
    use std::os::windows::fs::OpenOptionsExt;

    let root = TempDir::new().unwrap();
    let system = create_sandbox(root.path()).unwrap();
    let project = system.home.join(r"projects\shop-api");
    fs::write(project.join(".env.staging"), "KEY=demo").unwrap();
    let findings = scan_all(&system).findings;
    let secrets =
        findings.iter().find(|finding| finding.item.reason.to_string() == "2 .env files, kept out of git").unwrap();
    let _lock = fs::OpenOptions::new().read(true).share_mode(0).open(project.join(".env")).unwrap();

    let destination = root.path().join("backup").to_string_lossy().into_owned();
    let summary = create_backup(&[secrets], &Pc::default(), &destination, None, &NOT_CANCELLED, &|_| {}).unwrap();
    assert_eq!(summary.failed[0].file_count, 1);
    let expected = Message::FilesNotCopied { count: 1, error: Box::new(Message::UsedByAnotherProgram) };
    assert_eq!(summary.failed[0].message, expected);
    let saved = fs::read_dir(Path::new(&summary.folder).join("secrets")).unwrap().next().unwrap().unwrap().path();
    assert!(saved.join(".env.staging").is_file());
    let manifest = fs::read_to_string(Path::new(&summary.folder).join("manifest.json")).unwrap();
    assert!(manifest.contains("notCopied") && manifest.contains(".env"));
}

#[test]
fn a_stopped_copy_keeps_finished_items_and_says_what_is_missing() {
    let findings: Vec<_> = SAVED.findings.iter().filter(|finding| finding.copy.is_some()).collect();
    let is_cancelled = AtomicBool::new(false);
    let stop_at_third = |progress: wipecheck_core::model::BackupProgress| {
        if progress.done == 2 {
            is_cancelled.store(true, Ordering::Relaxed);
        }
    };
    let destination = SAVED.root.path().join("stopped").to_string_lossy().into_owned();
    let summary = create_backup(&findings, &Pc::default(), &destination, None, &is_cancelled, &stop_at_third).unwrap();
    assert!(summary.cancelled);
    assert_eq!(summary.saved.len(), 2);
    let manifest = fs::read_to_string(Path::new(&summary.folder).join("manifest.json")).unwrap();
    let manifest: Vec<serde_json::Value> = serde_json::from_str(&manifest).unwrap();
    assert_eq!(manifest.len(), findings.len());
    assert_eq!(manifest.iter().filter(|entry| entry["complete"] == true).count(), 2);
}

#[test]
fn progress_counts_bytes_up_to_the_announced_total() {
    let root = TempDir::new().unwrap();
    let system = create_sandbox(root.path()).unwrap();
    fs::write(system.home.join(r"Desktop\video.mp4"), vec![7; 60_000_000]).unwrap();
    let findings = scan_all(&system).findings;
    let find = |title: &str| findings.iter().find(|finding| finding.item.title.to_string() == title).unwrap();
    let steps = std::sync::Mutex::new(Vec::new());
    let destination = root.path().join("backup").to_string_lossy().into_owned();
    let record = |progress: wipecheck_core::model::BackupProgress| steps.lock().unwrap().push(progress);
    create_backup(&[find("Desktop"), find("SSH key")], &Pc::default(), &destination, None, &NOT_CANCELLED, &record)
        .unwrap();
    let steps = steps.into_inner().unwrap();
    let second_item = steps.iter().find(|step| step.done == 1).unwrap();
    assert_eq!(Some(second_item.copied_bytes), find("Desktop").item.size_bytes);
    assert!(steps.iter().all(|step| step.copied_bytes <= step.total_bytes));
}

#[test]
fn every_file_of_a_copy_is_in_the_list_of_checksums() {
    fn list(folder: &Path) -> Vec<PathBuf> {
        let paths = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path());
        paths.flat_map(|path| if path.is_dir() { list(&path) } else { vec![path] }).collect()
    }
    let folder = Path::new(&SAVED.summary.folder);
    let own = ["manifest.json", "pc.json", "checksums.sha256"];
    let relative = |file: &PathBuf| file.strip_prefix(folder).unwrap().to_string_lossy().replace('\\', "/");
    let mut files: Vec<_> = list(folder).iter().map(relative).filter(|file| !own.contains(&file.as_str())).collect();
    files.sort();
    let checksums = fs::read_to_string(folder.join("checksums.sha256")).unwrap();
    let mut listed: Vec<_> = checksums.lines().map(|line| line.split_once("  ").unwrap().1).collect();
    listed.sort();
    assert_eq!(listed, files);
}
