use std::path::PathBuf;

use rayon::prelude::*;

use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::files::paths::{base_name, is_inside, is_same_or_inside};
use crate::files::probe::list_folders;
use crate::files::skipped::{is_regenerable, is_tool_cache};
use crate::finding::Finding;
use crate::model::Category;
use crate::text::plural;

const SHOWN_NAMES: usize = 8;

fn list_hidden(context: &ScanContext) -> Vec<PathBuf> {
    let is_listed = |folder: &PathBuf| context.claimed_paths.iter().any(|claimed| is_same_or_inside(folder, claimed));
    let mut folders = list_folders(&context.system.home);
    folders.retain(|folder| {
        let name = base_name(folder);
        name.starts_with('.') && !is_tool_cache(&name) && !is_regenerable(&name) && !is_listed(folder)
    });
    folders
}

fn describe_names(folders: &[PathBuf]) -> String {
    let shown = folders.iter().take(SHOWN_NAMES).map(|folder| base_name(folder)).collect::<Vec<_>>().join(", ");
    match folders.len().saturating_sub(SHOWN_NAMES) {
        0 => shown,
        count => format!("{shown} and {count} more"),
    }
}

/// Dozens of tools keep a small folder in the home folder, so they make one item instead of dozens.
pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let home = &context.system.home;
    let hidden = list_hidden(context);
    let listed_inside = context.claimed_paths.iter().filter(|path| hidden.iter().any(|folder| is_inside(path, folder)));
    let mut exclude: Vec<PathBuf> = listed_inside.cloned().collect();
    exclude.extend(hidden.iter().map(|folder| folder.join("extensions")));

    let measure = |folder: PathBuf| {
        let size = measure_folder(&folder, &exclude).ok().filter(|size| size.files > 0)?;
        Some((folder, size.bytes))
    };
    let (folders, sizes): (Vec<_>, Vec<_>) = hidden.into_par_iter().filter_map(measure).unzip();
    if folders.is_empty() {
        return Vec::new();
    }
    let reason = format!("{} with settings, history or tokens of your tools", plural(folders.len() as u64, "folder"));
    vec![
        Finding::new(Category::Settings, "Hidden folders of other apps", home, context.fate_of(home), reason)
            .detail(Some(describe_names(&folders)))
            .size(Some(sizes.iter().sum()))
            .sensitive(true)
            .copy_paths(home, folders, exclude),
    ]
}
