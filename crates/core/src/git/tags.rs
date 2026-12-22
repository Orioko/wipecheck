//! A tag can be all that is left of a deleted branch. Git does not say whether the server has the tag too.

use std::collections::HashSet;
use std::path::Path;

use super::command::git;
use crate::message::Message;

/// Names and addresses that were used for work in this repository. People change an address more often than a name.
fn own_signatures(repo: &Path) -> HashSet<String> {
    let configured =
        ["user.email", "user.name"].map(|key| git(repo, &["config", "--get-all", key]).unwrap_or_default());
    let used = git(repo, &["log", "--walk-reflogs", "--all", "--format=%gE"]).unwrap_or_default();
    let lines = configured.iter().chain([&used]).flat_map(|text| text.lines());
    lines.map(|signature| signature.trim().to_lowercase()).filter(|signature| !signature.is_empty()).collect()
}

/// Counts commits that only a tag leads to. `known` are the commits of branches and worktrees.
///
/// Tags of other people come from the server. Own ones may have never been pushed, so they count.
pub fn count_tagged(repo: &Path, known: &[String], remotes: &[String]) -> Result<u64, Message> {
    let mut args = ["log", "--ignore-missing", "--format=%cE%x09%cN", "--tags", "--not"].map(str::to_owned).to_vec();
    args.extend_from_slice(known);
    args.extend(remotes.iter().map(|remote| format!("--remotes={remote}")));
    let committers = git(repo, &args)?;
    if committers.trim().is_empty() {
        return Ok(0);
    }
    let own = own_signatures(repo);
    let is_own = |committer: &&str| {
        own.is_empty() || committer.to_lowercase().split('\t').any(|signature| own.contains(signature.trim()))
    };
    Ok(committers.lines().filter(is_own).count() as u64)
}
