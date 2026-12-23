//! The folders of clouds as a whole. A cloud can stop syncing without a word, so its folder is always on the list, and
//! files that are known to wait for the upload are listed as what they are: the only copy.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use rayon::prelude::*;

use crate::cloud::Uploads;
use crate::context::ScanContext;
use crate::files::paths::base_name;
use crate::files::skipped::is_made_by_windows;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::{Category, Fate};
use crate::system::NamedPath;

/// Every new account starts with a few empty folders. What cannot be read may hold something, but the folder
/// of an account that is gone may be missing.
fn has_files(folder: &Path) -> bool {
    let entries: Vec<_> = match fs::read_dir(folder) {
        Ok(entries) => entries.flatten().collect(),
        Err(error) => return error.kind() != ErrorKind::NotFound,
    };
    let is_file = |entry: &&fs::DirEntry| entry.file_type().is_ok_and(|kind| kind.is_file());
    entries.iter().filter(is_file).any(|entry| !is_made_by_windows(&entry.file_name().to_string_lossy()))
        || entries.iter().any(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()) && has_files(&entry.path()))
}

fn to_findings(root: &NamedPath, context: &ScanContext) -> Vec<Finding> {
    let NamedPath { name: cloud, path } = root;
    if context.skipped.covers(path) || !has_files(path) {
        return Vec::new();
    }
    let uploads =
        context.system.uploads.look_through(cloud, path, &context.tree.copies, context.skipped, context.is_cancelled);
    let reason = if uploads.as_ref().is_some_and(Uploads::is_complete) {
        Message::UploadsDone { cloud: cloud.clone() }
    } else {
        Message::CloudFolder { cloud: cloud.clone() }
    };
    let whole = Finding::new(Category::Files, base_name(path), path, Fate::Cloud, reason).private_title();
    let waiting = uploads.filter(|uploads| !uploads.waiting.is_empty()).map(|uploads| {
        let title = Message::NotUploaded { cloud: cloud.clone() };
        let reason = Message::WaitingUploads { count: uploads.waiting.len() as u64, cloud: cloud.clone() };
        Finding::new(Category::Files, title, path, Fate::Lost, reason)
            .size(Some(uploads.waiting_bytes))
            .changed(uploads.newest_waiting)
            .copy_files(path, uploads.waiting)
    });
    [Some(whole), waiting].into_iter().flatten().collect()
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    context.system.cloud_roots.par_iter().flat_map_iter(|root| to_findings(root, context)).collect()
}
