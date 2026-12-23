use std::path::{Path, PathBuf};
use std::slice;

use crate::context::ScanContext;
use crate::files::paths::base_name;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::Category;

fn describe(file: &Path) -> Message {
    let is_keepass = file.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("kdbx"));
    if is_keepass { Message::KeepassDatabase } else { Message::Certificate }
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let to_finding = |file: &PathBuf| {
        let reason = match context.cloud_of(file) {
            Some(cloud) => describe(file).in_cloud(cloud),
            None => describe(file),
        };
        Finding::new(Category::Secrets, base_name(file), file, context.fate_of(file), reason)
            .private_title()
            .measured(&context.measure_paths(slice::from_ref(file), &[]))
            .sensitive(true)
            .copy_files(file.parent().unwrap_or(file), vec![file.clone()])
    };
    context.tree.key_files.iter().map(to_finding).collect()
}
