use crate::files::skipped::is_regenerable;
use crate::tree::is_env_file;

const TOOL_FOLDERS: [&str; 4] = [".husky", ".idea", ".vs", ".godot"];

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

fn is_local_url(url: &str) -> bool {
    let starts_with_drive = matches!(url.as_bytes(), [letter, b':', b'\\' | b'/', ..] if letter.is_ascii_alphabetic());
    starts_with_drive || url.starts_with(['\\', '/', '.']) || url.to_lowercase().starts_with("file:")
}

pub fn has_offsite_remote(output: &str) -> bool {
    output.lines().filter_map(|line| line.split('\t').nth(1)).any(|url| !url.trim().is_empty() && !is_local_url(url))
}

pub fn pick_ignored_data(output: &str) -> Vec<String> {
    output.split('\0').filter(|entry| is_ignored_data(entry)).map(str::to_owned).collect()
}

fn is_ignored_data(entry: &str) -> bool {
    let (folders, name) = entry.rsplit_once('/').unwrap_or(("", entry));
    let is_rebuilt = folders.split('/').any(|folder| is_regenerable(folder) || TOOL_FOLDERS.contains(&folder));
    !entry.is_empty() && !is_rebuilt && !is_env_file(name)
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
        assert!(has_offsite_remote("origin\thttps://example.com/a.git (fetch)"));
        assert!(has_offsite_remote("origin\tgit@example.com:a.git (fetch)"));
        assert!(!has_offsite_remote("origin\tD:\\git\\a.git (fetch)"));
        assert!(!has_offsite_remote("origin\t../a.git (fetch)"));
        assert!(!has_offsite_remote(""));
    }

    #[test]
    fn ignored_data_skips_what_can_be_rebuilt() {
        let output = "node_modules/\0data/\0web/node_modules/\0.idea/a.xml\0.env\0db.sqlite\0";
        assert_eq!(pick_ignored_data(output), ["data/", "db.sqlite"]);
    }
}
