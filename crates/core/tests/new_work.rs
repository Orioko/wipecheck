//! What the user leaves out of the report comes back with new work in it, so findings have to show that.

#[path = "common/scan_all.rs"]
mod scan_all;
#[path = "common/two_pcs.rs"]
mod two_pcs;

use std::fs::File;
use std::path::Path;
use std::time::{Duration, SystemTime};

use scan_all::scan_all;
use two_pcs::{TwoPcs, put};
use wipecheck_core::system::SystemInfo;

fn changed_at(system: &SystemInfo, folder: &Path) -> Option<String> {
    let found = scan_all(system).findings;
    let found = found.into_iter().find(|found| found.item.path == folder.to_string_lossy());
    found.unwrap_or_else(|| panic!("{} is missing", folder.display())).item.changed_at
}

/// Puts a file of tomorrow into a folder and says whether the finding has noticed it.
fn notices(system: &SystemInfo, folder: &Path, file: &str) -> bool {
    let before = changed_at(system, folder);
    let file = folder.join(file);
    put(&file, "new work");
    let tomorrow = SystemTime::now() + Duration::from_secs(24 * 60 * 60);
    File::options().write(true).open(file).unwrap().set_modified(tomorrow).unwrap();
    changed_at(system, folder) > before
}

#[test]
fn a_new_file_makes_an_item_newer() {
    let pcs = TwoPcs::new();
    let home = &pcs.old.home;
    assert!(notices(&pcs.old, &home.join("Documents"), "letter.txt"));
    put(&home.join("notes.txt"), "text");
    assert!(notices(&pcs.old, home, "ideas.txt"));
}

#[test]
fn what_programs_write_to_the_home_folder_is_no_new_work() {
    let pcs = TwoPcs::new();
    put(&pcs.old.home.join("notes.txt"), "text");
    assert!(!notices(&pcs.old, &pcs.old.home, ".program_history"));
}
