use std::path::Path;

use super::command::git;
use super::parse::{count_status_entries, has_offsite_remote, pick_ignored_data};
use crate::tree::RepoLocation;

#[derive(Clone, Debug, Default)]
pub struct RepoState {
    pub has_commits: bool,
    pub has_remote: bool,
    pub unpushed_commits: u64,
    pub other_branch_commits: u64,
    pub uncommitted_files: u64,
    pub stashes: u64,
    pub ignored_data: Vec<String>,
}

fn count_unpushed(repo: &Path, refs: &[&str]) -> Result<u64, String> {
    let args = [&["rev-list", "--count"], refs, &["--not", "--remotes"]].concat();
    git(repo, &args)?.trim().parse().map_err(|_| "Git returned an unexpected commit count".to_owned())
}

fn has_commits(repo: &Path) -> bool {
    git(repo, &["rev-parse", "--verify", "--quiet", "HEAD"]).is_ok()
}

/// Reads commits and stashes only. Much faster than a full check, because files are not compared.
pub fn inspect_history(repo: &Path) -> Result<RepoState, String> {
    let remotes = git(repo, &["remote", "-v"])?;
    if !has_commits(repo) {
        return Ok(RepoState::default());
    }
    let unpushed_commits = count_unpushed(repo, &["HEAD"])?;
    Ok(RepoState {
        has_commits: true,
        has_remote: has_offsite_remote(&remotes),
        unpushed_commits,
        other_branch_commits: count_unpushed(repo, &["HEAD", "--branches"])? - unpushed_commits,
        stashes: git(repo, &["stash", "list", "--format=%H"]).map_or(0, |list| list.lines().count() as u64),
        ..RepoState::default()
    })
}

pub fn inspect_repo(location: &RepoLocation) -> Result<RepoState, String> {
    let repo = location.path.as_path();
    let history = if location.is_linked {
        RepoState { has_commits: has_commits(repo), has_remote: true, ..RepoState::default() }
    } else {
        inspect_history(repo)?
    };
    let (status, ignored) = rayon::join(
        || git(repo, &["status", "--porcelain=v1", "-z"]),
        || git(repo, &["ls-files", "-z", "--others", "--ignored", "--exclude-standard", "--directory"]),
    );
    Ok(RepoState {
        uncommitted_files: count_status_entries(&status?),
        ignored_data: pick_ignored_data(&ignored?),
        ..history
    })
}
