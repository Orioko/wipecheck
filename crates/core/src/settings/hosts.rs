use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use super::document::Document;

pub const HOSTS: &str = "hosts";
const OF_WINDOWS: &str = "localhost";
/// Docker writes its own names again.
const OF_DOCKER: &str = ".docker.internal";

fn is_own(line: &str) -> bool {
    let line = line.split('#').next().unwrap_or_default();
    line.split_whitespace().skip(1).any(|name| name != OF_WINDOWS && !name.ends_with(OF_DOCKER))
}

/// Lines that Windows does not have at the start.
pub fn count_own_lines(file: &Path) -> io::Result<usize> {
    let content = match fs::read(file) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(0),
        content => content?,
    };
    Ok(String::from_utf8_lossy(&content).lines().filter(|line| is_own(line)).count())
}

pub fn read_hosts(file: &Path) -> io::Result<Vec<Document>> {
    Ok(vec![Document { name: HOSTS.to_owned(), content: fs::read(file)? }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_lines_of_the_user_count() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let text = "# 127.0.0.1 localhost\r\n\r\n10.0.0.5 nas # at home\r\n127.0.0.1 localhost\r\n::1\r\n\
                    192.168.0.2 host.docker.internal\r\n  ::1 shop.local api.local\r\n";
        fs::write(&file, text).unwrap();
        assert_eq!(count_own_lines(file.path()).unwrap(), 2);
        assert_eq!(count_own_lines(Path::new("gone")).unwrap(), 0);
        let unreadable = tempfile::tempdir().unwrap();
        assert!(count_own_lines(unreadable.path()).is_err(), "nobody knows what is in it");
    }
}
