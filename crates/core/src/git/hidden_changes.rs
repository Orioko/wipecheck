//! Git can be told not to look at a tracked file, and then `git status` is silent about its changes.

use std::path::Path;

use super::command::git;
use crate::message::Message;

/// A command line has a limited length.
const FILES_AT_ONCE: usize = 50;
const LINK: &str = "120000";

struct TrackedFile<'a> {
    name: &'a str,
    content: &'a str,
}

/// Takes the output of `git ls-files -v --stage -z`: `S 100644 <hash> 0<tab>name`. A small letter stands for
/// `assume-unchanged` and `S` for `skip-worktree`.
fn list_unwatched(output: &str) -> Vec<TrackedFile<'_>> {
    output.split('\0').filter_map(parse_unwatched).collect()
}

fn parse_unwatched(entry: &str) -> Option<TrackedFile<'_>> {
    let (info, name) = entry.split_once('\t')?;
    let mut info = info.split(' ');
    let (tag, mode, content) = (info.next()?, info.next()?, info.next()?);
    let is_unwatched = tag == "S" || tag.chars().all(|letter| letter.is_ascii_lowercase());
    (is_unwatched && mode != LINK).then_some(TrackedFile { name, content })
}

/// A sparse checkout leaves such files out of the folder, so a missing file is no change.
/// `quiet` comes from `turn_filters_off`.
pub fn count_hidden_changes(repo: &Path, quiet: &[String]) -> Result<u64, Message> {
    let tracked = git(repo, &["ls-files", "-v", "--stage", "-z"])?;
    let mut files = list_unwatched(&tracked);
    files.retain(|file| repo.join(file.name).is_file());
    let mut changed = 0;
    for files in files.chunks(FILES_AT_ONCE) {
        let names = files.iter().map(|file| file.name);
        let quiet = quiet.iter().map(String::as_str);
        let output = git(repo, &quiet.chain(["hash-object", "--"]).chain(names).collect::<Vec<_>>())?;
        let mut current = output.lines();
        changed += files.iter().filter(|file| current.next() != Some(file.content)).count() as u64;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_files_that_git_does_not_watch_are_listed() {
        let output = "H 100644 a1 0\ta.ts\0S 100644 b2 0\tb c.ts\0h 100755 c3 0\td.ts\0S 120000 d4 0\tlink\0";
        let names: Vec<_> = list_unwatched(output).iter().map(|file| file.name.to_owned()).collect();
        assert_eq!(names, ["b c.ts", "d.ts"]);
    }
}
