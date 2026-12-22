use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use rayon::prelude::*;

use crate::context::ScanContext;
use crate::files::paths::{base_name, nearest_parent};
use crate::files::probe::total_size;
use crate::finding::{CopyPlan, Finding};
use crate::git::git;
use crate::model::Category;
use crate::text::plural;

const SHOWN_FILES: usize = 4;

fn relative(root: &Path, file: &Path) -> String {
    file.strip_prefix(root).unwrap_or(file).to_string_lossy().into_owned()
}

fn drop_tracked(root: &Path, files: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let names: Vec<_> = files.iter().map(|file| relative(root, file).replace('\\', "/")).collect();
    let args = ["ls-files", "-z", "--"].into_iter().chain(names.iter().map(String::as_str)).collect::<Vec<_>>();
    let output = git(root, &args)?;
    let tracked: HashSet<_> = output.split('\0').collect();
    let untracked = files.iter().zip(&names).filter(|(_, name)| !tracked.contains(name.as_str()));
    Ok(untracked.map(|(file, _)| file.clone()).collect())
}

fn group_by_project(context: &ScanContext) -> BTreeMap<PathBuf, Vec<PathBuf>> {
    let mut projects: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
    for file in &context.tree.env_files {
        let repo = nearest_parent(file, context.tree.repos.iter().map(|repo| &repo.path));
        let Some(root) = repo.map(PathBuf::as_path).or_else(|| file.parent()) else { continue };
        projects.entry(root.to_owned()).or_default().push(file.clone());
    }
    projects
}

fn to_finding(root: &Path, files: &[PathBuf], context: &ScanContext) -> Option<Finding> {
    let is_repo = context.tree.repos.iter().any(|repo| repo.path == root);
    let untracked = if is_repo { drop_tracked(root, files).ok() } else { None };
    let is_kept_out_of_git = untracked.is_some();
    let files = untracked.unwrap_or_else(|| files.to_vec());
    if files.is_empty() {
        return None;
    }
    let count = plural(files.len() as u64, ".env file");
    let reason = if is_kept_out_of_git { format!("{count}, kept out of git") } else { count };
    let names = files.iter().take(SHOWN_FILES).map(|file| relative(root, file)).collect::<Vec<_>>();
    Some(
        Finding::new(Category::Secrets, base_name(root), root, context.fate_of(root), reason)
            .private_title()
            .detail(Some(names.join(", ")))
            .size(Some(total_size(&files)))
            .sensitive(true)
            .copy(CopyPlan::Files { root: root.to_owned(), paths: files }),
    )
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    group_by_project(context).par_iter().filter_map(|(root, files)| to_finding(root, files, context)).collect()
}
