use std::collections::BTreeMap;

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

fn host_of(url: &str) -> &str {
    let address = url.split_once("://").map_or(url, |(_, address)| address);
    let authority = address.split('/').next().unwrap_or_default();
    let host = authority.rsplit('@').next().unwrap_or_default();
    host.split(':').next().unwrap_or_default()
}

fn is_local_url(url: &str) -> bool {
    let starts_with_drive = matches!(url.as_bytes(), [letter, b':', b'\\' | b'/', ..] if letter.is_ascii_alphabetic());
    starts_with_drive
        || url.starts_with(['\\', '/', '.'])
        || url.to_lowercase().starts_with("file:")
        || matches!(host_of(url), "localhost" | "127.0.0.1")
}

/// Names of the remotes that are not on this PC, from the output of `git remote -v`.
pub fn offsite_remotes(output: &str) -> Vec<String> {
    let mut remotes: BTreeMap<&str, bool> = BTreeMap::new();
    for (name, url) in output.lines().filter_map(|line| line.split_once('\t')) {
        let is_offsite = !url.trim().is_empty() && !is_local_url(url);
        *remotes.entry(name).or_insert(true) &= is_offsite;
    }
    remotes.into_iter().filter(|(_, is_offsite)| *is_offsite).map(|(name, _)| name.to_owned()).collect()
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
    fn a_remote_on_the_same_machine_is_not_a_backup() {
        for url in ["https://example.com/a.git", "git@example.com:a.git", "ssh://git@example.com:22/a.git"] {
            assert_eq!(offsite_remotes(&format!("origin\t{url} (fetch)")), ["origin"], "{url}");
        }
        for url in
            [r"D:\git\a.git", "../a.git", "file:///D:/a.git", "http://localhost:3000/a.git", "git@127.0.0.1:a.git"]
        {
            assert!(offsite_remotes(&format!("origin\t{url} (fetch)")).is_empty(), "{url}");
        }
        assert!(offsite_remotes("").is_empty());
    }

    #[test]
    fn a_remote_that_pushes_to_this_pc_does_not_count() {
        let output =
            "origin\thttps://example.com/a.git (fetch)\norigin\tD:\\a.git (push)\nfork\tgit@example.com:b.git (push)";
        assert_eq!(offsite_remotes(output), ["fork"]);
    }

    #[test]
    fn an_empty_worktree_has_no_commit() {
        let output = "worktree D:/a\nHEAD 0000000000\n\nworktree D:/b\nHEAD 1f00ab\ndetached\n";
        assert_eq!(worktree_heads(output), ["1f00ab"]);
    }
}
