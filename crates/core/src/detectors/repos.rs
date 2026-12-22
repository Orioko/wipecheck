use std::path::{Path, PathBuf};

use rayon::prelude::*;

use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::files::paths::{base_name, is_inside};
use crate::finding::Finding;
use crate::git::{describe_ignored, describe_repo, inspect_repo, is_at_risk};
use crate::model::{Category, Fate};
use crate::tree::RepoLocation;

const OLD_BRANCHES_HINT: &str = "These may be old branches that were squashed when merged.";
const OTHER_OWNER: &str = "dubious ownership";

struct RepoSummary {
    needs_care: bool,
    reason: String,
    detail: Option<String>,
    manual_step: Option<&'static str>,
}

fn summarize_failure(repo: &Path, error: String) -> RepoSummary {
    if !error.contains(OTHER_OWNER) {
        return RepoSummary {
            needs_care: true,
            reason: "Git could not check this repository, so treat it as at risk".to_owned(),
            detail: Some(error),
            manual_step: None,
        };
    }
    let folder = repo.to_string_lossy().replace('\\', "/");
    RepoSummary {
        needs_care: true,
        reason: "Not checked: the folder belongs to another Windows account, often from an older install".to_owned(),
        detail: Some(format!("git config --global --add safe.directory \"{folder}\"")),
        manual_step: Some("If it is yours, run the command above and scan again."),
    }
}

fn summarize(repo: &RepoLocation) -> RepoSummary {
    let state = match inspect_repo(repo) {
        Ok(state) => state,
        Err(error) => return summarize_failure(&repo.path, error),
    };
    let prefix = if repo.is_linked { "Worktree or submodule: " } else { "" };
    RepoSummary {
        needs_care: is_at_risk(&state),
        reason: format!("{prefix}{}", describe_repo(&state)),
        detail: describe_ignored(&state.ignored_data),
        manual_step: (state.has_remote && state.other_branch_commits > 0).then_some(OLD_BRANCHES_HINT),
    }
}

fn to_finding(repo: &RepoLocation, context: &ScanContext) -> Option<Finding> {
    let summary = summarize(repo);
    if repo.is_linked && !summary.needs_care {
        return None;
    }
    let path = repo.path.as_path();
    let all_repos = context.tree.repos.iter().map(|other| &other.path);
    let nested: Vec<PathBuf> = all_repos.filter(|other| is_inside(other, path)).cloned().collect();
    let fate = if summary.needs_care { context.fate_of(path) } else { Fate::Redownload };
    let reason = match context.cloud_of(path) {
        Some(cloud) if summary.needs_care => format!("In {cloud}. {}", summary.reason),
        _ => summary.reason,
    };
    Some(
        Finding::new(Category::Code, base_name(path), path, fate, reason)
            .private_title()
            .detail(summary.detail)
            .manual_step(summary.manual_step)
            .size(measure_folder(path, &nested).ok().map(|size| size.bytes))
            .copy_folder(path, nested),
    )
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    context.tree.repos.par_iter().filter_map(|repo| to_finding(repo, context)).collect()
}
