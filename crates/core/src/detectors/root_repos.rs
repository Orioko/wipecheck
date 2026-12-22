//! A repository can span the home folder or a whole drive. Only its history is listed here,
//! because the other detectors already cover the files.

use crate::context::ScanContext;
use crate::finding::Finding;
use crate::git::{describe_repo, find_history, inspect_history, is_at_risk};
use crate::message::Message;
use crate::model::{Category, Fate};
use crate::tree::RepoLocation;

fn to_finding(repo: &RepoLocation, context: &ScanContext) -> Result<Option<Finding>, Message> {
    let state = inspect_history(&repo.path)?;
    if !is_at_risk(&state) {
        return Ok(None);
    }
    let history = find_history(repo);
    let title = Message::HistoryOf { path: repo.path.to_string_lossy().into_owned() };
    let size = context.measure_folder(&history, &[]).ok().map(|size| size.bytes);
    let finding = Finding::new(Category::Code, title, &history, Fate::Lost, describe_repo(&state));
    Ok(Some(finding.private_title().size(size).copy_folder(&history, Vec::new())))
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let check = |repo: &RepoLocation| {
        to_finding(repo, context).unwrap_or_else(|error| {
            context.report_problem(&repo.path, error);
            None
        })
    };
    context.tree.root_repos.iter().filter_map(check).collect()
}
