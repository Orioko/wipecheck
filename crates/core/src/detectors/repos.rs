use std::path::{Path, PathBuf};

use rayon::prelude::*;

use super::repo_summary::{RepoSummary, summarize};
use crate::context::ScanContext;
use crate::files::paths::{base_name, is_inside, is_same_path};
use crate::finding::Finding;
use crate::git::{RepoRole, describe_ignored, find_role};
use crate::message::Message;
use crate::model::{Category, Fate};

fn repo_finding(path: &Path, summary: RepoSummary, nested: Vec<PathBuf>, context: &ScanContext) -> Finding {
    let fate = if summary.needs_care { context.fate_of(path) } else { Fate::Redownload };
    let reason = match context.cloud_of(path) {
        Some(cloud) if summary.needs_care => {
            Message::RepoInCloud { cloud: cloud.to_owned(), state: Box::new(summary.reason) }
        }
        _ => summary.reason,
    };
    Finding::new(Category::Code, base_name(path), path, fate, reason)
        .private_title()
        .detail(summary.detail)
        .manual_step(summary.manual_step)
        .size(context.measure_folder(path, &nested).ok().map(|size| size.bytes))
        .copy_folder(path, nested)
}

/// A repository can be cloned again without the files that Git ignores, so they are listed on their own.
fn ignored_finding(path: &Path, ignored: &[PathBuf], nested: &[PathBuf], context: &ScanContext) -> Option<Finding> {
    let ignored: Vec<_> = ignored.iter().filter(|file| !context.skipped.covers(file)).cloned().collect();
    let size = context.measure_paths(&ignored, nested);
    if size.files == 0 {
        return None;
    }
    let relative = |file: &PathBuf| file.strip_prefix(path).unwrap_or(file).to_string_lossy().replace('\\', "/");
    let title = Message::IgnoredFilesOf { name: base_name(path) };
    Some(
        Finding::new(Category::Code, title, path, context.fate_of(path), Message::IgnoredNotOnline)
            .private_title()
            .detail(describe_ignored(&ignored.iter().map(relative).collect::<Vec<_>>()))
            .size(Some(size.bytes))
            .copy_paths(path, ignored, nested.to_vec()),
    )
}

/// The history can be in a folder of its own, even on another drive, so it is judged and copied on its own.
fn history_finding(path: &Path, history: &Path, state: &Message, context: &ScanContext) -> Finding {
    let title = Message::HistoryOf { path: path.to_string_lossy().into_owned() };
    Finding::new(Category::Code, title, history, context.fate_of(history), state.clone())
        .private_title()
        .size(context.measure_folder(history, &[]).ok().map(|size| size.bytes))
        .copy_folder(history, Vec::new())
}

fn to_findings(path: &Path, role: &RepoRole, submodules: &[&Path], context: &ScanContext) -> Vec<Finding> {
    if context.is_cancelled() {
        return Vec::new();
    }
    let is_submodule = |other: &Path| submodules.iter().any(|submodule| is_same_path(submodule, other));
    let all_repos = context.tree.repos.iter().map(|repo| &repo.path);
    let other_repos = all_repos.filter(|other| is_inside(other, path) && !is_submodule(other));
    let nested: Vec<PathBuf> = other_repos.cloned().collect();

    let summary = summarize(path, role, submodules);
    if summary.needs_care {
        let history = match role {
            RepoRole::Detached { history } => Some(history_finding(path, history, &summary.reason, context)),
            _ => None,
        };
        return [repo_finding(path, summary, nested, context)].into_iter().chain(history).collect();
    }
    let ignored = ignored_finding(path, &summary.ignored_data, &nested, context);
    let repo = (*role != RepoRole::Worktree).then(|| repo_finding(path, summary, nested, context));
    repo.into_iter().chain(ignored).collect()
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let repos = &context.tree.repos;
    let roles: Vec<_> = repos.par_iter().map(|repo| find_role(repo, context.tree)).collect();
    let submodules_of = |path: &Path| -> Vec<&Path> {
        let is_owned = |role: &RepoRole| matches!(role, RepoRole::Submodule { owner } if is_same_path(owner, path));
        repos.iter().zip(&roles).filter(|(_, role)| is_owned(role)).map(|(repo, _)| repo.path.as_path()).collect()
    };
    repos
        .par_iter()
        .zip(&roles)
        .filter(|(_, role)| !matches!(role, RepoRole::Submodule { .. }))
        .flat_map_iter(|(repo, role)| to_findings(&repo.path, role, &submodules_of(&repo.path), context))
        .collect()
}
