use std::path::{Path, PathBuf};

use super::command::git;
use crate::files::paths::{is_inside, is_same_path, nearest_parent};
use crate::tree::{RepoLocation, TreeFindings};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RepoRole<'a> {
    Standalone,
    /// Both the files and the history are inside the repository at `owner`.
    Submodule {
        owner: &'a Path,
    },
    /// The files are here, the history belongs to another repository on the list.
    Worktree,
    /// The history is in a folder that does not belong to any repository on the list.
    Detached {
        history: PathBuf,
    },
}

fn git_folders(repo: &Path) -> Option<(PathBuf, PathBuf)> {
    let args = ["rev-parse", "--path-format=absolute", "--git-dir", "--git-common-dir"];
    let output = git(repo, &args).ok()?;
    let mut folders = output.lines().map(|line| PathBuf::from(line.replace('/', "\\")));
    Some((folders.next()?, folders.next()?))
}

/// The folder with the commits. `.git` can be a file that only points to it.
pub fn find_history(repo: &RepoLocation) -> PathBuf {
    let linked = if repo.is_linked { git_folders(&repo.path) } else { None };
    linked.map_or_else(|| repo.path.join(".git"), |(_, history)| history)
}

pub fn find_role<'a>(repo: &RepoLocation, tree: &'a TreeFindings) -> RepoRole<'a> {
    if !repo.is_linked {
        return RepoRole::Standalone;
    }
    let Some((own_folder, history)) = git_folders(&repo.path) else { return RepoRole::Standalone };
    if is_inside(&history, &repo.path) {
        return RepoRole::Standalone;
    }
    let is_worktree = !is_same_path(&own_folder, &history);
    let owner = nearest_parent(&history, tree.repos.iter().chain(&tree.root_repos).map(|known| &known.path));
    match owner {
        Some(_) if is_worktree => RepoRole::Worktree,
        Some(owner) if is_inside(&repo.path, owner) && !tree.is_root_repo(owner) => RepoRole::Submodule { owner },
        _ => RepoRole::Detached { history },
    }
}
