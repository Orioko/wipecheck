use std::fs;
use std::path::{Path, PathBuf};

use chrono::Local;
use serde::Serialize;

use super::destination::check_destination;
use crate::files::copy::{copy_files, copy_folder};
use crate::finding::{CopyPlan, Finding};
use crate::model::{BackupSummary, FailedCopy, Progress, ReportItem};
use crate::text::plural;

const FORBIDDEN_CHARACTERS: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
const ID_LENGTH: usize = 6;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ManifestEntry<'a> {
    title: &'a str,
    original_path: &'a str,
    saved_in: String,
    complete: bool,
}

fn folder_for(item: &ReportItem) -> PathBuf {
    let title = item.title.replace(FORBIDDEN_CHARACTERS, "");
    Path::new(item.category.name()).join(format!("{} ({})", title.trim(), &item.id[..ID_LENGTH]))
}

fn copy_plan(plan: &CopyPlan, target: &Path) -> Result<(), String> {
    match plan {
        CopyPlan::Folder { path, exclude } => match copy_folder(path, target, exclude) {
            Ok(0) => Ok(()),
            Ok(failed) => Err(format!(
                "{} could not be copied. Close the app that uses this folder and try again.",
                plural(failed, "file")
            )),
            Err(error) => Err(error.to_string()),
        },
        CopyPlan::Files { root, paths } => copy_files(root, paths, target).map_err(|error| error.to_string()),
        CopyPlan::Text { file_name, content } => fs::create_dir_all(target)
            .and_then(|()| fs::write(target.join(file_name), content))
            .map_err(|error| error.to_string()),
    }
}

pub fn create_backup(
    findings: &[&Finding],
    destination: &str,
    notify: &dyn Fn(Progress),
) -> Result<BackupSummary, String> {
    let destination = check_destination(destination, findings)?;
    let folder = destination.join(format!("wipecheck-{}", Local::now().format("%Y-%m-%d-%H-%M-%S")));
    fs::create_dir_all(&folder).map_err(|error| error.to_string())?;

    let mut manifest = Vec::new();
    let mut failed = Vec::new();
    for (done, finding) in findings.iter().enumerate() {
        let Some(plan) = &finding.copy else { continue };
        let item = &finding.item;
        notify(Progress { label: item.title.clone(), done, total: findings.len() });
        let saved_in = folder_for(item);
        let result = copy_plan(plan, &folder.join(&saved_in));
        manifest.push(ManifestEntry {
            title: &item.title,
            original_path: &item.path,
            saved_in: saved_in.to_string_lossy().into_owned(),
            complete: result.is_ok(),
        });
        if let Err(message) = result {
            failed.push(FailedCopy { title: item.title.clone(), message });
        }
    }
    let json = serde_json::to_string_pretty(&manifest).map_err(|error| error.to_string())?;
    fs::write(folder.join("manifest.json"), json).map_err(|error| error.to_string())?;
    Ok(BackupSummary { folder: folder.to_string_lossy().into_owned(), copied: manifest.len() - failed.len(), failed })
}
