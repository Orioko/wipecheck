//! Folders next to the own profile: the public one, which every account can use, and those of other accounts.

use std::fs;
use std::path::{Path, PathBuf};

use rayon::prelude::*;

use super::folder_finding::folder_finding;
use super::loose_files::loose_finding;
use crate::context::ScanContext;
use crate::files::paths::{base_name, is_inside, is_same_path};
use crate::files::probe::{list_files, list_folders};
use crate::files::skipped::is_made_by_windows;
use crate::finding::Finding;
use crate::message::Message;

/// Templates for new accounts.
const TEMPLATES: [&str; 2] = ["default", "defaultuser0"];
const PUBLIC: &str = "public";
const SERVICE_FOLDERS: [&str; 4] = ["accountpictures", "appdata", "libraries", "xboxgamingapp"];

fn is_named(folder: &Path, names: &[&str]) -> bool {
    names.contains(&base_name(folder).to_lowercase().as_str())
}

/// Installers put shortcuts on the desktop of all accounts.
fn holds_only_shortcuts(folder: &Path) -> bool {
    let is_shortcut = |file: &PathBuf| {
        let name = base_name(file).to_lowercase();
        name.ends_with(".lnk") || name.ends_with(".url") || is_made_by_windows(&name)
    };
    list_folders(folder).is_empty() && list_files(folder).iter().all(is_shortcut)
}

/// Windows does not let one account look into the folder of another.
fn is_account(folder: &Path) -> bool {
    fs::read_dir(folder).is_err() || folder.join("NTUSER.DAT").is_file()
}

fn folders_in(profile: &Path, context: &ScanContext) -> Vec<Finding> {
    let mut folders = list_folders(profile);
    folders.retain(|folder| !is_named(folder, &SERVICE_FOLDERS) && !holds_only_shortcuts(folder));
    let title = |folder: &Path| Message::from(format!(r"{}\{}", base_name(profile), base_name(folder)));
    let found = folders.par_iter().filter_map(|folder| folder_finding(folder, title(folder), context));
    found.chain(loose_finding(base_name(profile).into(), profile, context)).map(Finding::private_title).collect()
}

fn list_neighbours(context: &ScanContext) -> Vec<PathBuf> {
    let home = &context.system.home;
    let Some(profiles) = home.parent() else { return Vec::new() };
    if !context.system.drives.iter().any(|drive| is_inside(profiles, &drive.root)) {
        return Vec::new();
    }
    let mut folders = list_folders(profiles);
    folders.retain(|folder| !is_same_path(folder, home) && !is_named(folder, &TEMPLATES));
    folders
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let check = |folder: &PathBuf| {
        if !context.skipped.covers(folder) && !is_named(folder, &[PUBLIC]) && is_account(folder) {
            context.report_problem(folder, Message::OtherAccount);
        }
        folders_in(folder, context)
    };
    list_neighbours(context).iter().flat_map(check).collect()
}
