use std::path::Path;

use crate::context::ScanContext;
use crate::files::paths::base_name;
use crate::files::probe::file_size;
use crate::finding::{CopyPlan, Finding};
use crate::model::Category;

fn describe(file: &Path) -> &'static str {
    let is_keepass = file.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("kdbx"));
    if is_keepass { "KeePass password database" } else { "Certificate or signing key" }
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let to_finding = |file: &std::path::PathBuf| {
        let reason = match context.cloud_of(file) {
            Some(cloud) => format!("{}, in {cloud}", describe(file)),
            None => describe(file).to_owned(),
        };
        let root = file.parent().unwrap_or(file).to_owned();
        Finding::new(Category::Secrets, base_name(file), file, context.fate_of(file), reason)
            .private_title()
            .size(Some(file_size(file)))
            .sensitive(true)
            .copy(CopyPlan::Files { root, paths: vec![file.clone()] })
    };
    context.tree.key_files.iter().map(to_finding).collect()
}
