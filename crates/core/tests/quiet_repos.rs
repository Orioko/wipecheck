//! Repositories where Git itself sees nothing to do, although some work is only on this PC.

mod common;
#[path = "common/scan_all.rs"]
mod scan_all;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use common::{long_path, save};
use scan_all::scan_all;
use tempfile::TempDir;
use wipecheck_core::Finding;
use wipecheck_core::model::Fate;
use wipecheck_core::sandbox::create_sandbox;
use wipecheck_core::sandbox::repos::{commit, create_repo, git, push_to_fake_remote};
use wipecheck_core::system::SystemInfo;

/// A repository that is pushed completely.
struct Lab {
    _guard: TempDir,
    root: PathBuf,
    system: SystemInfo,
    repo: PathBuf,
}

fn lab() -> Lab {
    let guard = TempDir::new().unwrap();
    let root = long_path(&guard);
    let system = create_sandbox(&root).unwrap();
    let repo = system.home.join(r"projects\quiet");
    create_repo(&repo).unwrap();
    push_to_fake_remote(&repo, &root.join(r"remotes\quiet")).unwrap();
    Lab { _guard: guard, root, system, repo }
}

impl Lab {
    fn git(&self, args: &[&str]) {
        git(&self.repo, args).unwrap();
    }

    fn check(&self) -> Finding {
        let path = self.repo.to_string_lossy();
        let findings = scan_all(&self.system).findings;
        findings.into_iter().find(|found| found.item.path == path && found.item.title.to_string() == "quiet").unwrap()
    }
}

fn reason(finding: &Finding) -> String {
    assert_eq!(finding.item.fate, Fate::Lost, "{}", finding.item.reason);
    finding.item.reason.to_string()
}

#[test]
fn changes_that_git_was_told_not_to_watch_count() {
    for flag in ["--skip-worktree", "--assume-unchanged"] {
        let lab = lab();
        lab.git(&["update-index", flag, "README.md"]);
        assert_eq!(lab.check().item.fate, Fate::Redownload, "{flag} alone changes nothing");
        fs::write(lab.repo.join("README.md"), "only on this PC\n").unwrap();
        assert_eq!(reason(&lab.check()), "1 uncommitted file", "{flag}");
    }
}

#[test]
fn a_file_that_a_sparse_checkout_leaves_out_is_no_change() {
    let lab = lab();
    lab.git(&["update-index", "--skip-worktree", "README.md"]);
    fs::remove_file(lab.repo.join("README.md")).unwrap();
    assert_eq!(lab.check().item.fate, Fate::Redownload);
}

/// All that is left of a deleted branch is a tag.
fn lab_with_own_tag() -> Lab {
    let lab = lab();
    lab.git(&["switch", "--quiet", "-c", "try"]);
    commit(&lab.repo, "experiment.ts").unwrap();
    lab.git(&["tag", "keep-this"]);
    lab.git(&["switch", "--quiet", "main"]);
    lab.git(&["branch", "--quiet", "-D", "try"]);
    lab
}

#[test]
fn a_commit_that_only_an_own_tag_leads_to_counts() {
    assert_eq!(reason(&lab_with_own_tag().check()), "1 commit only under a local tag");
}

#[test]
fn an_own_tag_counts_after_a_change_of_address() {
    let lab = lab_with_own_tag();
    lab.git(&["config", "user.name", "Demo"]);
    lab.git(&["config", "user.email", "new@example.com"]);
    lab.git(&["reflog", "expire", "--expire=now", "--expire-unreachable=now", "--all"]);
    assert_eq!(reason(&lab.check()), "1 commit only under a local tag");
}

#[test]
fn a_tag_of_another_person_came_from_the_server() {
    let lab = lab();
    let other = lab.root.join("other");
    git(&lab.root, &["clone", "--quiet", &lab.root.join(r"remotes\quiet").to_string_lossy(), "other"]).unwrap();
    let release = ["commit", "--quiet", "--allow-empty", "-m", "Release"];
    let by_other = ["-c", "user.name=Other", "-c", "user.email=other@example.com", "-c", "commit.gpgsign=false"];
    let output = Command::new("git").current_dir(&other).args(by_other).args(release).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    git(&other, &["tag", "v1"]).unwrap();
    lab.git(&["fetch", "--quiet", &other.to_string_lossy(), "refs/tags/v1:refs/tags/v1"]);
    assert_eq!(lab.check().item.fate, Fate::Redownload);
}

#[test]
fn a_push_to_a_folder_of_this_pc_saves_nothing() {
    let lab = lab();
    commit(&lab.repo, "later.ts").unwrap();
    lab.git(&["remote", "add", "usb", "mirrors/usb.git"]);
    lab.git(&["update-ref", "refs/remotes/usb/main", "HEAD"]);
    assert_eq!(reason(&lab.check()), "1 unpushed commit");
}

#[test]
fn a_branch_with_the_name_of_a_cache_folder_survives_the_copy() {
    let lab = lab();
    lab.git(&["switch", "--quiet", "-c", "venv/upgrade"]);
    commit(&lab.repo, "upgrade.ts").unwrap();
    lab.git(&["switch", "--quiet", "main"]);
    let copy = save(&lab.check(), &lab.root);
    git(&copy, &["rev-parse", "--verify", "venv/upgrade"]).unwrap();
}

#[test]
fn the_history_of_the_home_folder_is_copied_from_where_it_is() {
    let guard = TempDir::new().unwrap();
    let root = long_path(&guard);
    let system = create_sandbox(&root).unwrap();
    let history = system.home.join("dotfiles-history");
    let place = format!("--separate-git-dir={}", history.display());
    git(&system.home, &["init", "--quiet", "--initial-branch=main", &place]).unwrap();
    git(&system.home, &["add", ".gitconfig"]).unwrap();
    git(&system.home, &["commit", "--quiet", "-m", "dotfiles"]).unwrap();
    let findings = scan_all(&system).findings;
    let found = findings.iter().find(|found| found.item.title.to_string().starts_with("Git history")).unwrap();
    assert!(found.item.size_bytes.is_some_and(|bytes| bytes > 0));
    assert!(save(found, &root).join("objects").is_dir());
}
