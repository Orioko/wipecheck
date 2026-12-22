//! A repository can name programs that Git starts when it compares files, for example to encrypt them. Whoever has made
//! the repository chose them, so a scan must not start them. Programs from the settings of the user are left alone.

use std::collections::BTreeSet;
use std::path::Path;

use super::command::git;
use crate::message::Message;

const TRUSTED_SCOPES: [&str; 3] = ["system", "global", "command"];

fn is_plain(name: &str) -> bool {
    name.chars().all(|character| character.is_alphanumeric() || "-_. ".contains(character))
}

/// Takes the output of `git config -z --show-scope --name-only --list`: a scope and a name in turns.
fn list_own_settings(output: &str) -> impl Iterator<Item = &str> {
    let mut parts = output.split('\0');
    let entries = std::iter::from_fn(move || Some((parts.next()?, parts.next()?)));
    entries.filter(|(scope, _)| !TRUSTED_SCOPES.contains(scope)).map(|(_, name)| name)
}

fn list_filters(output: &str) -> BTreeSet<&str> {
    let names = list_own_settings(output).filter_map(|name| Some(name.strip_prefix("filter.")?.rsplit_once('.')?.0));
    names.collect()
}

/// Switches that turn the filters of the repository off. A file that needs one then counts as changed, never as saved.
pub fn turn_filters_off(repo: &Path) -> Result<Vec<String>, Message> {
    let output = git(repo, &["config", "-z", "--show-scope", "--name-only", "--list"])?;
    /* The filter of Git LFS usually belongs to the user, and it starts more programs that a repository can choose. */
    if list_own_settings(&output).any(|name| name.starts_with("lfs.extension.")) {
        return Err(Message::RepoStartsPrograms);
    }
    let mut switches = Vec::new();
    for filter in list_filters(&output) {
        /* Git would read another name than this one, and the program would start after all. */
        if !is_plain(filter) {
            return Err(Message::RepoStartsPrograms);
        }
        for setting in ["clean=", "smudge=", "process=", "required=false"] {
            switches.extend(["-c".to_owned(), format!("filter.{filter}.{setting}")]);
        }
    }
    Ok(switches)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_filters_of_the_repository_are_listed() {
        let output = "global\0filter.lfs.clean\0local\0core.bare\0local\0filter.a.b.clean\0worktree\0filter.c.process\0\
                      local\0filter.a.b.required\0command\0filter.d.clean\0";
        assert_eq!(list_filters(output).into_iter().collect::<Vec<_>>(), ["a.b", "c"]);
        assert!(list_filters("").is_empty());
    }

    #[test]
    fn names_that_git_reads_in_another_way_are_not_plain() {
        assert!(["lfs", "git-crypt", "my filter", "a.b"].into_iter().all(is_plain));
        assert!(["a=b", "a\nb", "a\u{fffd}", "a\"b"].iter().all(|name| !is_plain(name)));
    }
}
