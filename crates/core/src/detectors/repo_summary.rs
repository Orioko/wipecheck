use std::path::{Path, PathBuf};

use crate::git::{
    RepoRole, RepoState, describe_builds, describe_ignored, describe_repo, inspect_repo, inspect_worktree, is_at_risk,
};
use crate::message::Message;

const OTHER_OWNER: &str = "dubious ownership";

pub struct RepoSummary {
    pub needs_care: bool,
    pub reason: Message,
    pub detail: Option<Message>,
    pub manual_step: Option<Message>,
    pub ignored_data: Vec<PathBuf>,
}

impl RepoSummary {
    fn from_error(repo: &Path, error: Message) -> Self {
        let is_of_other_account = matches!(&error, Message::Plain { text } if text.contains(OTHER_OWNER));
        let summary = Self {
            needs_care: true,
            reason: Message::RepoNotChecked,
            detail: Some(error),
            manual_step: None,
            ignored_data: Vec::new(),
        };
        if !is_of_other_account {
            return summary;
        }
        let folder = repo.to_string_lossy().replace('\\', "/");
        Self {
            reason: Message::RepoOfOtherAccount,
            detail: Some(format!("git config --global --add safe.directory \"{folder}\"").into()),
            manual_step: Some(Message::TrustRepoHint),
            ..summary
        }
    }

    fn from_state(repo: &Path, role: &RepoRole, state: &RepoState) -> Self {
        let needs_care = is_at_risk(state);
        let described = describe_repo(state);
        let is_worktree = *role == RepoRole::Worktree;
        let ignored =
            if needs_care { describe_ignored(&state.ignored.data) } else { describe_builds(&state.ignored.builds) };
        Self {
            needs_care,
            reason: if is_worktree { Message::WorktreeState { state: Box::new(described) } } else { described },
            detail: ignored,
            manual_step: (state.has_remote && state.other_branch_commits > 0).then_some(Message::OldBranchesHint),
            ignored_data: state.ignored.data.iter().map(|name| repo.join(name.replace('/', "\\"))).collect(),
        }
    }

    fn add_submodules(mut self, repo: &Path, submodules: Vec<(&Path, Self)>) -> Self {
        let mut at_risk = Vec::new();
        for (path, submodule) in submodules {
            self.ignored_data.extend(submodule.ignored_data);
            if submodule.needs_care {
                let name = path.strip_prefix(repo).unwrap_or(path).to_string_lossy().replace('\\', "/");
                at_risk.push(Message::SubmoduleAtRisk { name, state: Box::new(submodule.reason) });
            }
        }
        let more = at_risk.len().saturating_sub(1) as u64;
        let Some(first) = at_risk.into_iter().next() else { return self };
        let submodules =
            if more == 0 { first } else { Message::SubmodulesAtRisk { first: Box::new(first), count: more } };
        self.reason = if self.needs_care {
            Message::RepoAndSubmodules { state: Box::new(self.reason), submodules: Box::new(submodules) }
        } else {
            submodules
        };
        self.needs_care = true;
        self
    }
}

fn summarize_one(repo: &Path, role: &RepoRole) -> RepoSummary {
    let state = if *role == RepoRole::Worktree { inspect_worktree(repo) } else { inspect_repo(repo) };
    match state {
        Ok(state) => RepoSummary::from_state(repo, role, &state),
        Err(error) => RepoSummary::from_error(repo, error),
    }
}

/// Submodules are judged together with their repository, because a copy needs both to keep the history.
pub fn summarize(repo: &Path, role: &RepoRole, submodules: &[&Path]) -> RepoSummary {
    let checked = submodules.iter().map(|path| (*path, summarize_one(path, &RepoRole::Standalone))).collect();
    summarize_one(repo, role).add_submodules(repo, checked)
}
