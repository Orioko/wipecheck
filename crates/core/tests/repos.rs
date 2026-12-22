//! Work that looks saved online but is not.

mod common;
#[path = "common/scan_all.rs"]
mod scan_all;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use common::{long_path, save};
use scan_all::scan_all;
use tempfile::TempDir;
use wipecheck_core::Finding;
use wipecheck_core::model::Fate;
use wipecheck_core::sandbox::create_sandbox;
use wipecheck_core::sandbox::repos::{commit, create_repo, git, push_to_fake_remote};

struct Scanned {
    _guard: TempDir,
    root: PathBuf,
    findings: Vec<Finding>,
}

static SCANNED: LazyLock<Scanned> = LazyLock::new(|| {
    let guard = TempDir::new().unwrap();
    let root = long_path(&guard);
    let system = create_sandbox(&root).unwrap();
    let projects = system.home.join("projects");
    add_submodule(&projects, &root).unwrap();
    add_local_remote(&projects, &root).unwrap();
    add_worktrees(&projects, &root).unwrap();
    add_ignored_data(&projects).unwrap();
    add_separate_history(&projects, &root).unwrap();
    Scanned { _guard: guard, findings: scan_all(&system).findings, root }
});

fn add_submodule(projects: &Path, root: &Path) -> io::Result<()> {
    let library = root.join("library");
    create_repo(&library)?;
    push_to_fake_remote(&library, &root.join(r"remotes\library"))?;
    let site = projects.join("site");
    create_repo(&site)?;
    let address = root.join(r"remotes\library");
    git(&site, &["submodule", "add", "--quiet", &address.to_string_lossy(), "libs/library"])?;
    let submodule = site.join(r"libs\library");
    commit(&submodule, "only-here.ts")?;
    git(&submodule, &["remote", "set-url", "origin", "https://example.com/library.git"])?;
    commit(&site, "index.ts")?;
    push_to_fake_remote(&site, &root.join(r"remotes\site"))
}

fn add_local_remote(projects: &Path, root: &Path) -> io::Result<()> {
    let repo = projects.join("usb-only");
    create_repo(&repo)?;
    push_to_fake_remote(&repo, &root.join(r"remotes\usb-only"))?;
    commit(&repo, "later.ts")?;
    let usb = root.join(r"remotes\usb");
    fs::create_dir_all(&usb)?;
    git(&usb, &["init", "--quiet", "--bare"])?;
    git(&repo, &["remote", "add", "usb", &usb.to_string_lossy()])?;
    git(&repo, &["push", "--quiet", "usb", "main"])
}

fn add_worktrees(projects: &Path, root: &Path) -> io::Result<()> {
    let repo = projects.join("branchy");
    create_repo(&repo)?;
    push_to_fake_remote(&repo, &root.join(r"remotes\branchy"))?;
    let detached = projects.join("branchy-detached");
    git(&repo, &["worktree", "add", "--quiet", "--detach", &detached.to_string_lossy()])?;
    commit(&detached, "experiment.ts")?;
    let clean = projects.join("branchy-clean");
    git(&repo, &["worktree", "add", "--quiet", "-b", "clean", &clean.to_string_lossy()])
}

fn add_ignored_data(projects: &Path) -> io::Result<()> {
    let repo = projects.join("landing-page");
    for file in [r"data\app.sqlite", r"dist\index.js"] {
        fs::create_dir_all(repo.join(file).parent().unwrap())?;
        fs::write(repo.join(file), "demo")?;
    }
    Ok(())
}

fn add_separate_history(projects: &Path, root: &Path) -> io::Result<()> {
    let histories = root.join("histories");
    fs::create_dir_all(&histories)?;
    let history = histories.join("letters.git");
    let repo = projects.join("letters");
    fs::create_dir_all(&repo)?;
    git(&repo, &["init", "--quiet", "--initial-branch=main", "--separate-git-dir", &history.to_string_lossy()])?;
    commit(&repo, "letter.txt")
}

fn find(title: &str) -> &'static Finding {
    let finding = SCANNED.findings.iter().find(|finding| finding.item.title.to_string() == title);
    finding.unwrap_or_else(|| panic!("{title} is missing"))
}

fn log(repo: &Path) -> String {
    let output = Command::new("git").arg("-C").arg(repo).args(["log", "--format=%s", "--all"]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn a_commit_in_a_submodule_puts_the_whole_repository_at_risk() {
    let site = find("site");
    assert_eq!(site.item.fate, Fate::Lost);
    assert_eq!(site.item.reason.to_string(), "Submodule libs/library: 1 unpushed commit");
    assert!(!SCANNED.findings.iter().any(|finding| finding.item.path.ends_with(r"libs\library")));

    let copy = save(site, &SCANNED.root);
    assert!(log(&copy.join(r"libs\library")).contains("only-here.ts"));
}

#[test]
fn a_commit_pushed_only_to_this_pc_is_not_saved() {
    let repo = find("usb-only");
    assert_eq!(repo.item.fate, Fate::Lost);
    assert_eq!(repo.item.reason.to_string(), "1 unpushed commit");
}

#[test]
fn a_commit_in_a_detached_worktree_belongs_to_the_main_repository() {
    let repo = find("branchy");
    assert_eq!(repo.item.fate, Fate::Lost);
    let saved = save(repo, &SCANNED.root);
    let commit = fs::read_to_string(SCANNED.root.join(r"home\projects\branchy\.git\worktrees\branchy-detached\HEAD"));
    let check = Command::new("git").arg("-C").arg(saved).args(["cat-file", "-e", commit.unwrap().trim()]).status();
    assert!(check.unwrap().success());
}

#[test]
fn a_history_in_another_folder_is_judged_and_saved_on_its_own() {
    assert_eq!(find("letters").item.fate, Fate::Lost);
    let folder = SCANNED.root.join(r"histories\letters.git");
    let history = SCANNED.findings.iter().find(|finding| Path::new(&finding.item.path) == folder).unwrap();
    assert_eq!(history.item.fate, Fate::Lost);
    assert!(history.item.title.to_string().starts_with("Git history of"));
    assert!(log(&save(history, &SCANNED.root)).contains("letter.txt"));
}

#[test]
fn a_worktree_without_changes_is_not_listed() {
    assert!(!SCANNED.findings.iter().any(|finding| finding.item.title.to_string() == "branchy-clean"));
}

#[test]
fn files_that_git_ignores_can_be_saved_from_a_pushed_repository() {
    let repo = find("landing-page");
    assert_eq!(repo.item.fate, Fate::Redownload);
    assert_eq!(repo.item.detail.as_ref().unwrap().to_string(), "Ignored by git, looks like build output: dist/");

    let ignored = find("landing-page (ignored files)");
    assert_eq!(ignored.item.fate, Fate::Lost);
    assert_eq!(ignored.item.size_bytes, Some(4));
    let copy = save(ignored, &SCANNED.root);
    assert!(copy.join(r"data\app.sqlite").is_file());
    assert!(!copy.join("dist").exists());
}
