pub fn count_status_entries(output: &str) -> u64 {
    let mut entries = output.split('\0').filter(|entry| !entry.is_empty());
    let mut count = 0;
    while let Some(entry) = entries.next() {
        count += 1;
        let is_rename = entry.chars().take(2).any(|code| matches!(code, 'R' | 'C'));
        if is_rename {
            entries.next();
        }
    }
    count
}

/// Commits checked out in the worktrees, from the output of `git worktree list --porcelain`.
pub fn worktree_heads(output: &str) -> Vec<String> {
    let commits = output.lines().filter_map(|line| line.strip_prefix("HEAD "));
    commits.filter(|commit| commit.chars().any(|digit| digit != '0')).map(str::to_owned).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rename_counts_once() {
        assert_eq!(count_status_entries(" M a.ts\0R  new.ts\0old.ts\0?? b.ts\0"), 3);
        assert_eq!(count_status_entries(""), 0);
    }

    #[test]
    fn an_empty_worktree_has_no_commit() {
        let output = "worktree D:/a\nHEAD 0000000000\n\nworktree D:/b\nHEAD 1f00ab\ndetached\n";
        assert_eq!(worktree_heads(output), ["1f00ab"]);
    }
}
