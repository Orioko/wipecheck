//! Programs keep their data in `AppData`, and no list has all of them. Whatever the other detectors have left there is
//! shown, so the user can decide about it. `LocalLow` belongs to games, which have a check of their own.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rayon::prelude::*;

use super::folder_finding::listed_elsewhere;
use super::unreal_leftovers::list_leftovers;
use crate::context::ScanContext;
use crate::files::app_folders::{
    is_cache, is_local_service_of_microsoft, is_service_folder, is_service_of_microsoft, is_service_package,
    store_app_name,
};
use crate::files::measure::FolderSize;
use crate::files::paths::{base_name, drive_of, is_inside, is_same_or_inside};
use crate::files::probe::{list_folders, list_links};
use crate::finding::Finding;
use crate::message::Message;
use crate::model::{Category, Fate};
use crate::system::SystemInfo;

/// Caches are rarely deeper, as in `Partitions\main\Cache`.
const DEPTH_OF_CACHES: usize = 3;
/// Games from the store keep their saves here.
const SAVES: &str = r"SystemAppData\wgs";
const DATA_OF_STORE_APPS: [&str; 5] = ["LocalState", "RoamingState", r"LocalCache\Roaming", r"LocalCache\Local", SAVES];

/// One program often has a folder in both parts of `AppData`.
struct App {
    name: String,
    folders: Vec<PathBuf>,
}

/// Folders on different drives cannot be one item, because a copy has one place that it goes back to.
#[derive(Default)]
struct Apps(BTreeMap<(String, Option<String>), App>);

impl Apps {
    fn add(&mut self, name: &str, folder: PathBuf) {
        let new_app = || App { name: name.to_owned(), folders: Vec::new() };
        self.0.entry((name.to_lowercase(), drive_of(&folder))).or_insert_with(new_app).folders.push(folder);
    }

    fn add_all(&mut self, shelf: &Path, is_service: impl Fn(&str) -> bool) {
        for folder in list_folders(shelf) {
            let name = base_name(&folder);
            if !is_service(&name) {
                self.add(&name, folder);
            }
        }
    }

    /// Apps from the store have a folder for everything, and only some parts of it are data.
    fn add_store_apps(&mut self, packages: &Path) {
        for package in list_folders(packages) {
            let folder_name = base_name(&package);
            let Some(name) = store_app_name(&folder_name) else { continue };
            let parts: &[&str] = if is_service_package(&folder_name) { &[SAVES] } else { &DATA_OF_STORE_APPS };
            for part in parts.iter().map(|part| package.join(part)).filter(|part| part.is_dir()) {
                self.add(name, part);
            }
        }
    }
}

fn list_apps(system: &SystemInfo) -> Vec<App> {
    let mut apps = Apps::default();
    apps.add_all(&system.roaming, is_service_folder);
    apps.add_all(&system.local, is_service_folder);
    apps.add_all(&system.roaming.join("Microsoft"), is_service_of_microsoft);
    apps.add_all(&system.local.join("Microsoft"), is_local_service_of_microsoft);
    for shelf in [system.roaming.join("Google"), system.local.join("Google"), system.roaming.join("Mozilla")] {
        apps.add_all(&shelf, is_service_folder);
    }
    apps.add_store_apps(&system.local.join("Packages"));
    apps.0.into_values().collect()
}

/// Many programs are installed in their folder in `AppData` by the same installer.
fn is_program_of_squirrel(folder: &Path, name: &str) -> bool {
    (name == "packages" || name.starts_with("app-")) && folder.join("Update.exe").is_file()
}

fn list_caches(folder: &Path, depth: usize) -> Vec<PathBuf> {
    let is_useless = |inner: &PathBuf| {
        let name = base_name(inner);
        is_cache(&name) || is_program_of_squirrel(folder, &name)
    };
    let (mut caches, others): (Vec<_>, Vec<_>) = list_folders(folder).into_iter().partition(is_useless);
    if depth > 1 {
        caches.extend(others.iter().flat_map(|folder| list_caches(folder, depth - 1)));
    }
    caches
}

/// The folder around several others.
fn root_of(folders: &[PathBuf]) -> Option<&Path> {
    let (first, others) = folders.split_first()?;
    if others.is_empty() {
        return Some(first);
    }
    first.ancestors().find(|parent| others.iter().all(|folder| is_inside(folder, parent)))
}

/// Only folders can be left out when a folder is measured.
fn count_files(paths: &[PathBuf]) -> u64 {
    paths.iter().filter(|path| path.is_file()).count() as u64
}

fn has_other_files(folder: &Path, known: &[PathBuf], context: &ScanContext) -> bool {
    context.measure_folder(folder, known).is_ok_and(|size| size.files > count_files(known) || size.unreadable > 0)
}

/// A program can be installed in the same folder as its data, so only a folder of its own is left out.
fn to_finding(app: App, context: &ScanContext) -> Option<Finding> {
    let is_known = |folder: &PathBuf| {
        context.skipped.covers(folder)
            || context.browser_profiles.iter().any(|path| is_same_or_inside(path, folder))
            || context.claimed_paths.iter().any(|path| is_same_or_inside(folder, path))
    };
    let (mut paths, mut exclude, mut total) = (Vec::new(), Vec::new(), FolderSize::default());
    for folder in app.folders.into_iter().filter(|folder| !is_known(folder)) {
        let mut left_out = list_caches(&folder, DEPTH_OF_CACHES);
        left_out.extend(listed_elsewhere(&folder, context));
        let leftovers = list_leftovers(&folder);
        if !leftovers.is_empty() && !has_other_files(&folder, &[left_out.as_slice(), &leftovers].concat(), context) {
            continue;
        }
        let Some(size) = context.measure_or_report(&folder, &left_out) else { continue };
        if size.files <= count_files(&left_out) {
            continue;
        }
        total = total + size;
        exclude.extend(left_out);
        paths.push(folder);
    }
    let root = root_of(&paths)?.to_owned();
    Some(
        Finding::new(Category::Settings, app.name, paths.first()?, Fate::Unknown, Message::UnknownAppData)
            .private_title()
            .size(Some(total.bytes))
            .changed(total.changed)
            .copy_paths(&root, paths, exclude),
    )
}

fn report_links(context: &ScanContext) {
    let links = [&context.system.roaming, &context.system.local].into_iter().flat_map(|shelf| list_links(shelf));
    for (link, _) in links.filter(|(link, _)| !is_service_folder(&base_name(link)) && !context.skipped.covers(link)) {
        context.report_problem(&link, Message::LinkedFolders { count: 1 });
    }
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    report_links(context);
    list_apps(context.system).into_par_iter().filter_map(|app| to_finding(app, context)).collect()
}
