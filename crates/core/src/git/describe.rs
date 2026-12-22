use super::inspect::RepoState;
use crate::text::{plural, plural_as};

const SHOWN_NAMES: usize = 3;

pub fn is_at_risk(state: &RepoState) -> bool {
    let is_only_copy = state.has_commits && !state.has_remote;
    let unsaved = state.unpushed_commits + state.other_branch_commits + state.uncommitted_files + state.stashes;
    is_only_copy || unsaved > 0
}

pub fn describe_repo(state: &RepoState) -> String {
    let mut parts = Vec::new();
    if !state.has_commits {
        parts.push("Nothing is committed yet".to_owned());
    } else if !state.has_remote {
        parts.push("No online remote, this is the only copy".to_owned());
    } else {
        if state.unpushed_commits > 0 {
            parts.push(plural(state.unpushed_commits, "unpushed commit"));
        }
        if state.other_branch_commits > 0 {
            parts.push(format!("{} only on other local branches", plural(state.other_branch_commits, "commit")));
        }
    }
    if state.uncommitted_files > 0 {
        parts.push(plural(state.uncommitted_files, "uncommitted file"));
    }
    if state.stashes > 0 {
        parts.push(plural_as(state.stashes, "stash", "stashes"));
    }
    if parts.is_empty() { "Everything looks pushed, clone it again".to_owned() } else { parts.join(", ") }
}

pub fn describe_ignored(names: &[String]) -> Option<String> {
    list_names("Ignored by git, so not online", names)
}

pub fn describe_builds(names: &[String]) -> Option<String> {
    list_names("Ignored by git, looks like build output", names)
}

fn list_names(label: &str, names: &[String]) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    let shown = names.iter().take(SHOWN_NAMES).map(String::as_str).collect::<Vec<_>>().join(", ");
    let rest = match names.len().saturating_sub(SHOWN_NAMES) {
        0 => String::new(),
        count => format!(" and {count} more"),
    };
    Some(format!("{label}: {shown}{rest}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_branches_are_not_mixed_with_the_current_one() {
        let pushed = RepoState { has_commits: true, has_remote: true, ..RepoState::default() };
        let state = RepoState { other_branch_commits: 340, stashes: 1, ..pushed.clone() };
        assert_eq!(describe_repo(&state), "340 commits only on other local branches, 1 stash");
        assert!(is_at_risk(&state));
        assert!(!is_at_risk(&pushed));
    }

    #[test]
    fn long_lists_of_ignored_data_are_cut() {
        let names = ["a/", "b/", "c/", "d/", "e/"].map(str::to_owned);
        assert_eq!(describe_ignored(&names).unwrap(), "Ignored by git, so not online: a/, b/, c/ and 2 more");
        assert_eq!(describe_ignored(&[]), None);
    }
}
