use std::collections::BTreeMap;

use crate::system::this_pc::is_this_pc;

/// `[::1]`, `[host:22]` or `host:22`.
fn without_port(host: &str) -> &str {
    let inner = host.strip_prefix('[').and_then(|rest| rest.split(']').next());
    match inner {
        Some(address) if address.matches(':').count() > 1 => address,
        Some(address) => address.split(':').next().unwrap_or_default(),
        None => host.split(':').next().unwrap_or_default(),
    }
}

/// `git@example.com:a.git`. Git takes an address for a path if there is no colon or if a slash comes first.
fn host_of_short_address(address: &str) -> Option<&str> {
    let user = address.split_once('@').filter(|(user, _)| !user.contains([':', '/']));
    let address = user.map_or(address, |(_, rest)| rest);
    let end = if address.starts_with('[') { address.find(']')? + 1 } else { address.find(':')? };
    (!address[..end].contains(['/', '\\'])).then(|| without_port(&address[..end]))
}

/// The computer that an address leads to, or nothing if it is a folder.
fn host_of(address: &str) -> Option<&str> {
    let starts_with_drive =
        matches!(address.as_bytes(), [letter, b':', b'\\' | b'/', ..] if letter.is_ascii_alphabetic());
    if starts_with_drive {
        return None;
    }
    let Some((scheme, rest)) = address.split_once("://") else { return host_of_short_address(address) };
    if scheme.eq_ignore_ascii_case("file") {
        return None;
    }
    let authority = rest.split('/').next()?;
    authority.rsplit('@').next().map(without_port)
}

/// Names of the remotes that are not on this PC, from the output of `git remote -v`.
pub fn offsite_remotes(output: &str) -> Vec<String> {
    let mut remotes: BTreeMap<&str, bool> = BTreeMap::new();
    for (name, line) in output.lines().filter_map(|line| line.split_once('\t')) {
        let address = line.rsplit_once(" (").map_or(line, |(address, _)| address);
        *remotes.entry(name).or_insert(true) &= host_of(address).is_some_and(|host| !is_this_pc(host));
    }
    remotes.into_iter().filter(|(_, is_offsite)| *is_offsite).map(|(name, _)| name.to_owned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_offsite(address: &str) -> bool {
        !offsite_remotes(&format!("origin\t{address} (fetch)")).is_empty()
    }

    #[test]
    fn a_server_is_offsite() {
        for address in [
            "https://example.com/a.git",
            "https://user:pass@example.com:8443/a.git",
            "git@example.com:a.git",
            "example.com:team/a@b.git",
            "ssh://git@example.com:22/a.git",
            "ssh://git@[2001:db8::1]:22/a.git",
            "[example.com:22]:a.git",
        ] {
            assert!(is_offsite(address), "{address}");
        }
    }

    #[test]
    fn a_remote_on_the_same_pc_is_not_a_backup() {
        for address in [
            r"D:\git\a.git",
            r"\\server\share\a.git",
            "../a.git",
            "a.git",
            "mirrors/a.git",
            "mirrors/odd:name.git",
            "~/mirrors/a.git",
            "file:///D:/a.git",
            "http://LocalHost:3000/a.git",
            "git@127.0.0.1:a.git",
            "ssh://git@[::1]/a.git",
            "git@[::1]:a.git",
            "",
        ] {
            assert!(!is_offsite(address), "{address}");
        }
    }

    #[test]
    fn a_remote_that_pushes_to_this_pc_does_not_count() {
        let output =
            "origin\thttps://example.com/a.git (fetch)\norigin\tD:\\a.git (push)\nfork\tgit@example.com:b.git (push)";
        assert_eq!(offsite_remotes(output), ["fork"]);
    }
}
