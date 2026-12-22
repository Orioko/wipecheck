use super::inspect::RepoState;
use crate::message::Message;

const SHOWN_NAMES: usize = 3;

pub fn is_at_risk(state: &RepoState) -> bool {
    let is_only_copy = state.has_commits && !state.has_remote;
    let unsaved = state.unpushed_commits
        + state.other_branch_commits
        + state.tagged_commits
        + state.uncommitted_files
        + state.stashes;
    is_only_copy || unsaved > 0
}

pub fn describe_repo(state: &RepoState) -> Message {
    let mut parts = Vec::new();
    if !state.has_commits {
        parts.push(Message::NothingCommitted);
    } else if !state.has_remote {
        parts.push(Message::OnlyCopy);
    } else {
        if state.unpushed_commits > 0 {
            parts.push(Message::UnpushedCommits { count: state.unpushed_commits });
        }
        if state.other_branch_commits > 0 {
            parts.push(Message::OtherBranchCommits { count: state.other_branch_commits });
        }
        if state.tagged_commits > 0 {
            parts.push(Message::TaggedCommits { count: state.tagged_commits });
        }
    }
    if state.uncommitted_files > 0 {
        parts.push(Message::UncommittedFiles { count: state.uncommitted_files });
    }
    if state.stashes > 0 {
        parts.push(Message::Stashes { count: state.stashes });
    }
    if parts.is_empty() { Message::LooksPushed } else { Message::List { parts } }
}

pub fn describe_ignored(names: &[String]) -> Option<Message> {
    list_names(names).map(|names| Message::IgnoredData { names })
}

pub fn describe_builds(names: &[String]) -> Option<Message> {
    list_names(names).map(|names| Message::IgnoredBuilds { names })
}

fn list_names(names: &[String]) -> Option<Box<Message>> {
    (!names.is_empty()).then(|| Box::new(Message::names(names, SHOWN_NAMES)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_branches_are_not_mixed_with_the_current_one() {
        let pushed = RepoState { has_commits: true, has_remote: true, ..RepoState::default() };
        let state = RepoState { other_branch_commits: 340, stashes: 1, ..pushed.clone() };
        assert_eq!(describe_repo(&state).to_string(), "340 commits only on other local branches, 1 stash");
        assert!(is_at_risk(&state));
        assert!(!is_at_risk(&pushed));
    }

    #[test]
    fn long_lists_of_ignored_data_are_cut() {
        let names = ["a/", "b/", "c/", "d/", "e/"].map(str::to_owned);
        assert_eq!(
            describe_ignored(&names).unwrap().to_string(),
            "Ignored by git, so not online: a/, b/, c/ and 2 more"
        );
        assert_eq!(describe_ignored(&[]), None);
    }
}
