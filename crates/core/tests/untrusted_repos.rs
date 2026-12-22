//! Anybody can prepare a repository so that Git starts a program in it. A scan only reads.

#[path = "common/long_path.rs"]
mod long_path;
#[path = "common/scan_all.rs"]
mod scan_all;

use std::fs;
use std::path::PathBuf;

use long_path::long_path;
use scan_all::scan_all;
use tempfile::TempDir;
use wipecheck_core::model::Fate;
use wipecheck_core::sandbox::create_sandbox;
use wipecheck_core::sandbox::repos::{commit, create_repo, git, push_to_fake_remote};
use wipecheck_core::system::SystemInfo;
use wipecheck_core::{Finding, Message};

struct Trap {
    _guard: TempDir,
    system: SystemInfo,
    repo: PathBuf,
    /// Every program of the repository leaves this file.
    mark: PathBuf,
}

/// Everything is pushed, and then two files change.
fn trap(settings: &[(&str, &str)]) -> Trap {
    let guard = TempDir::new().unwrap();
    let root = long_path(&guard);
    let system = create_sandbox(&root).unwrap();
    let repo = system.home.join(r"projects\trap");
    create_repo(&repo).unwrap();
    fs::write(repo.join(".gitattributes"), "*.txt filter=trap\n*.md filter=a=b\n").unwrap();
    commit(&repo, "a.txt").unwrap();
    push_to_fake_remote(&repo, &root.join(r"remotes\trap")).unwrap();
    let mark = root.join("mark");
    let program = format!("sh -c 'echo started >> \"{}\"; cat'", mark.to_string_lossy().replace('\\', "/"));
    for (name, value) in settings {
        git(&repo, &["config", name, &value.replace("PROGRAM", &program)]).unwrap();
    }
    /* Git reads a file only if its size is still the same. */
    for file in ["a.txt", "README.md"] {
        fs::write(repo.join(file), "DEMO\n").unwrap();
    }
    Trap { _guard: guard, system, repo, mark }
}

impl Trap {
    fn check(&self) -> Finding {
        let path = self.repo.to_string_lossy();
        let findings = scan_all(&self.system).findings;
        assert!(!self.mark.exists(), "{}", fs::read_to_string(&self.mark).unwrap_or_default());
        findings.into_iter().find(|found| found.item.path == path).unwrap()
    }
}

fn two_changes() -> Message {
    Message::List { parts: vec![Message::UncommittedFiles { count: 2 }] }
}

#[test]
fn a_scan_starts_no_program_of_a_repository() {
    for settings in [
        vec![("filter.trap.clean", "PROGRAM"), ("filter.trap.required", "true")],
        vec![("filter.trap.process", "PROGRAM"), ("filter.trap.required", "true")],
        vec![("core.fsmonitor", "PROGRAM")],
    ] {
        let trap = trap(&settings);
        let finding = trap.check();
        assert_eq!(finding.item.fate, Fate::Lost, "{settings:?}");
        assert_eq!(finding.item.reason, two_changes(), "{settings:?}");
        let _ = git(&trap.repo, &["status"]);
        assert!(trap.mark.exists(), "Git itself starts it: {settings:?}");
    }
}

#[test]
fn a_repository_with_a_strange_filter_is_not_called_saved() {
    let trap = trap(&[("filter.a=b.clean", "PROGRAM")]);
    let finding = trap.check();
    assert_eq!((finding.item.fate, finding.item.reason), (Fate::Lost, Message::RepoNotChecked));
    assert_eq!(finding.item.detail, Some(Message::RepoStartsPrograms));
}

/// Git compares the content of files that it was told not to watch in another way.
#[test]
fn files_that_git_does_not_watch_start_no_program_either() {
    let trap = trap(&[("filter.trap.clean", "PROGRAM")]);
    git(&trap.repo, &["update-index", "--assume-unchanged", "a.txt"]).unwrap();
    let _ = fs::remove_file(&trap.mark);
    assert_eq!(trap.check().item.reason, two_changes());
}

#[test]
fn programs_behind_the_filter_of_git_lfs_do_not_start_either() {
    let trap = trap(&[("lfs.extension.trap.clean", "PROGRAM")]);
    let finding = trap.check();
    assert_eq!((finding.item.fate, finding.item.detail), (Fate::Lost, Some(Message::RepoStartsPrograms)));
}
