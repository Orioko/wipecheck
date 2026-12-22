use std::fs;
use std::io::{ErrorKind, Result};
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDateTime};

use super::manifest::is_manifest_in;
use crate::files::paths::base_name;

const PREFIX: &str = "wipecheck-";
const DATE: &str = "%Y-%m-%d-%H-%M-%S";
const DATE_LENGTH: usize = "2026-01-31-12-00-00".len();

/// Every copy gets a folder of its own, also the second one within the same second.
pub fn create_folder(destination: &Path) -> Result<PathBuf> {
    fs::create_dir_all(destination)?;
    let name = format!("{PREFIX}{}", Local::now().format(DATE));
    let mut folder = destination.join(&name);
    let mut attempt = 1;
    loop {
        match fs::create_dir(&folder) {
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                attempt += 1;
                folder = destination.join(format!("{name}-{attempt}"));
            }
            created => return created.map(|()| folder),
        }
    }
}

fn has_name_of_copy(name: &str) -> bool {
    let Some(rest) = name.strip_prefix(PREFIX) else { return false };
    let Some((date, attempt)) = rest.split_at_checked(DATE_LENGTH) else { return false };
    let is_attempt = |text: &str| text.strip_prefix('-').is_some_and(|number| number.parse::<u32>().is_ok());
    NaiveDateTime::parse_from_str(date, DATE).is_ok() && (attempt.is_empty() || is_attempt(attempt))
}

/// Nothing inside a copy is searched, so a project with a similar name must not be taken for one.
pub fn is_copy(folder: &Path) -> bool {
    has_name_of_copy(&base_name(folder)) && is_manifest_in(folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_name_with_a_date_belongs_to_a_copy() {
        for name in ["wipecheck-2026-12-22-18-00-37", "wipecheck-2026-12-22-18-00-37-2"] {
            assert!(has_name_of_copy(name), "{name}");
        }
        for name in [
            "wipecheck",
            "wipecheck-extension",
            "wipecheck-2026-12-22",
            "wipecheck-2026-13-40-18-00-37",
            "wipecheck-2026-12-22-18-00-37-new",
            "wipecheck-копия-проекта-сайта",
        ] {
            assert!(!has_name_of_copy(name), "{name}");
        }
    }
}
