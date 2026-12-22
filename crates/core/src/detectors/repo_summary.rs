use std::path::{Path, PathBuf};

use crate::git::{
    RepoRole, RepoState, describe_builds, describe_ignored, describe_repo, inspect_repo, inspect_worktree, is_at_risk,
};
use crate::text::plural;

const OLD_BRANCHES_HINT: &str = "These may be old branches that were squashed when merged.";
const DETACHED_HINT: &str = "The history of this repository is in another folder. Save that folder too.";
const OTHER_OWNER: &str = "dubious ownership";

pub struct RepoSummary {
    pub needs_care: bool,
    pub reason: String,
    pub detail: Option<String>,
    pub manual_step: Option<&'static str>,
    pub ignored_data: Vec<PathBuf>,
}

impl RepoSummary {
    fn from_error(repo: &Path, error: String) -> Self {
        let mut summary = Self {
            needs_care: true,
            reason: "Git could not check this repository, so treat it as at risk".to_owned(),
            detail: Some(error),
            manual_step: None,
            ignored_data: Vec::new(),
        };
        if summary.detail.as_ref().is_some_and(|error| error.contains(OTHER_OWNER)) {
            let folder = repo.to_string_lossy().replace('\\', "/");
            summary.reason =
                "Not checked: the folder belongs to another Windows account, often from an older install".to_owned();
            summary.detail = Some(format!("git config --global --add safe.directory \"{folder}\""));
            summary.manual_step = Some("If it is yours, run the command above and scan again.");
        }
        summary
    }

    fn from_state(repo: &Path, role: &RepoRole, state: &RepoState) -> Self {
        let needs_care = is_at_risk(state);
        let prefix = if *role == RepoRole::Worktree { "Worktree: " } else { "" };
        let ignored =
            if needs_care { describe_ignored(&state.ignored.data) } else { describe_builds(&state.ignored.builds) };
        let (detail, manual_step) = match role {
            RepoRole::Detached { history } if needs_care => (Some(history.display().to_string()), Some(DETACHED_HINT)),
            _ => (ignored, (state.has_remote && state.other_branch_commits > 0).then_some(OLD_BRANCHES_HINT)),
        };
        Self {
            needs_care,
            reason: format!("{prefix}{}", describe_repo(state)),
            detail,
            manual_step,
            ignored_data: state.ignored.data.iter().map(|name| repo.join(name.replace('/', "\\"))).collect(),
        }
    }

    fn add_submodules(mut self, repo: &Path, submodules: Vec<(&Path, Self)>) -> Self {
        let mut at_risk = Vec::new();
        for (path, submodule) in submodules {
            self.ignored_data.extend(submodule.ignored_data);
            if submodule.needs_care {
                let name = path.strip_prefix(repo).unwrap_or(path).to_string_lossy().replace('\\', "/");
                at_risk.push(format!("Submodule {name}: {}", submodule.reason));
            }
        }
        let Some(first) = at_risk.first() else { return self };
        let more = match at_risk.len() as u64 - 1 {
            0 => String::new(),
            count => format!(" and {} at risk", plural(count, "more submodule")),
        };
        self.reason =
            if self.needs_care { format!("{}. {first}{more}", self.reason) } else { format!("{first}{more}") };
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
