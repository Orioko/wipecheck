use std::path::Path;

use super::command::git;
use super::filters::turn_filters_off;
use super::hidden_changes::count_hidden_changes;
use super::ignored::{IgnoredFiles, sort_ignored};
use super::parse::{count_status_entries, worktree_heads};
use super::remotes::offsite_remotes;
use super::tags::count_tagged;
use crate::message::Message;

#[derive(Clone, Debug, Default)]
pub struct RepoState {
    pub has_commits: bool,
    pub has_remote: bool,
    pub unpushed_commits: u64,
    pub other_branch_commits: u64,
    pub tagged_commits: u64,
    pub uncommitted_files: u64,
    pub stashes: u64,
    pub ignored: IgnoredFiles,
}

fn count_unpushed(repo: &Path, refs: &[String], remotes: &[String]) -> Result<u64, Message> {
    if refs.is_empty() {
        return Ok(0);
    }
    let mut args = ["rev-list", "--count", "--ignore-missing"].map(str::to_owned).to_vec();
    args.extend_from_slice(refs);
    args.push("--not".to_owned());
    args.extend(remotes.iter().map(|remote| format!("--remotes={remote}")));
    git(repo, &args)?.trim().parse().map_err(|_| Message::GitUnexpectedAnswer)
}

/// Reads commits and stashes only. Much faster than a full check, because files are not compared.
pub fn inspect_history(repo: &Path) -> Result<RepoState, Message> {
    let remotes = offsite_remotes(&git(repo, &["remote", "-v"])?);
    let is_empty = git(repo, &["rev-list", "--max-count=1", "--all"])?.trim().is_empty();
    if is_empty {
        return Ok(RepoState { has_remote: !remotes.is_empty(), ..RepoState::default() });
    }
    let current = git(repo, &["rev-parse", "--verify", "--quiet", "HEAD"]).map(|commit| commit.trim().to_owned()).ok();
    let mut everything = worktree_heads(&git(repo, &["worktree", "list", "--porcelain"])?);
    everything.push("--branches".to_owned());

    let unpushed_commits = count_unpushed(repo, current.as_slice(), &remotes)?;
    let all_unpushed = count_unpushed(repo, &everything, &remotes)?;
    Ok(RepoState {
        has_commits: true,
        has_remote: !remotes.is_empty(),
        unpushed_commits,
        other_branch_commits: all_unpushed.saturating_sub(unpushed_commits),
        tagged_commits: if remotes.is_empty() { 0 } else { count_tagged(repo, &everything, &remotes)? },
        stashes: git(repo, &["stash", "list", "--format=%H"]).map_or(0, |list| list.lines().count() as u64),
        ..RepoState::default()
    })
}

fn add_files(repo: &Path, history: RepoState) -> Result<RepoState, Message> {
    let quiet = turn_filters_off(repo)?;
    let status = ["status", "--porcelain=v1", "-z", "--untracked-files=normal", "--ignore-submodules=dirty"];
    let status_args: Vec<_> = quiet.iter().map(String::as_str).chain(status).collect();
    let ((status, hidden), ignored) = rayon::join(
        || rayon::join(|| git(repo, &status_args), || count_hidden_changes(repo, &quiet)),
        || git(repo, &["ls-files", "-z", "--others", "--ignored", "--exclude-standard", "--directory"]),
    );
    let uncommitted_files = count_status_entries(&status?) + hidden?;
    Ok(RepoState { uncommitted_files, ignored: sort_ignored(&ignored?), ..history })
}

pub fn inspect_repo(repo: &Path) -> Result<RepoState, Message> {
    add_files(repo, inspect_history(repo)?)
}

/// The commits of a worktree are counted in the repository that it belongs to.
pub fn inspect_worktree(repo: &Path) -> Result<RepoState, Message> {
    add_files(repo, RepoState { has_commits: true, has_remote: true, ..RepoState::default() })
}
