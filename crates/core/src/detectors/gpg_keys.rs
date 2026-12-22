use std::path::Path;

use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::files::probe::{file_size, list_files};
use crate::finding::Finding;
use crate::model::{Category, Fate};

fn has_private_keys(folder: &Path) -> bool {
    !list_files(&folder.join("private-keys-v1.d")).is_empty() || file_size(&folder.join("secring.gpg")) > 0
}

fn to_finding(folder: &Path) -> Finding {
    let reason = "Without them you cannot sign commits or open what was encrypted for you";
    Finding::new(Category::Secrets, "GPG keys", folder, Fate::Lost, reason)
        .size(measure_folder(folder, &[]).ok().map(|size| size.bytes))
        .sensitive(true)
        .copy_folder(folder, Vec::new())
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let folders = [context.system.home.join(".gnupg"), context.system.roaming.join("gnupg")];
    folders.iter().filter(|folder| has_private_keys(folder)).map(|folder| to_finding(folder)).collect()
}
