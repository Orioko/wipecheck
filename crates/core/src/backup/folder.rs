use std::fs;
use std::io::{ErrorKind, Result};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local, NaiveDateTime};

use super::manifest::{find_manifest, read_manifest};
use crate::files::paths::base_name;

pub const COPY: &str = "wipecheck-";
const DATE: &str = "%Y-%m-%d-%H-%M-%S";
const DATE_LENGTH: usize = "2026-01-31-12-00-00".len();

/// A new folder with the date in its name, also for the second one within the same second.
pub fn create_folder(destination: &Path, prefix: &str) -> Result<PathBuf> {
    fs::create_dir_all(destination)?;
    let name = format!("{prefix}{}", Local::now().format(DATE));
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

/// When a copy was made, by the name of its folder. Copies of the same second are numbered.
fn read_name(name: &str) -> Option<(NaiveDateTime, u32)> {
    let (date, attempt) = name.strip_prefix(COPY)?.split_at_checked(DATE_LENGTH)?;
    let attempt = if attempt.is_empty() { 1 } else { attempt.strip_prefix('-')?.parse().ok()? };
    Some((NaiveDateTime::parse_from_str(date, DATE).ok()?, attempt))
}

/// A renamed folder still tells the time by its list.
pub fn made_at(folder: &Path) -> Option<(NaiveDateTime, u32)> {
    let by_list = || {
        let changed = fs::metadata(find_manifest(folder)?).ok()?.modified().ok()?;
        Some((DateTime::<Local>::from(changed).naive_local(), 1))
    };
    read_name(&base_name(folder)).or_else(by_list)
}

/// Nothing inside a copy is searched, so a project with a similar name must not be taken for one.
pub fn is_copy(folder: &Path) -> bool {
    read_name(&base_name(folder)).is_some() && read_manifest(folder).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_name_with_a_date_belongs_to_a_copy() {
        for name in ["wipecheck-2026-12-22-18-00-37", "wipecheck-2026-12-22-18-00-37-2"] {
            assert!(read_name(name).is_some(), "{name}");
        }
        for name in [
            "wipecheck",
            "wipecheck-extension",
            "wipecheck-2026-12-22",
            "wipecheck-2026-13-40-18-00-37",
            "wipecheck-2026-12-22-18-00-37-new",
            "wipecheck-копия-проекта-сайта",
            "wipecheck-replaced-2026-12-22-18-00-37",
        ] {
            assert!(read_name(name).is_none(), "{name}");
        }
    }
}
