use std::path::PathBuf;

use crate::context::ScanContext;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::Category;

/// A copy of a copy helps nobody, but the drive with it can still stay behind in the old PC.
pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let to_finding = |copy: &PathBuf| {
        let size = context.measure_folder(copy, &[]).ok().map(|size| size.bytes);
        Finding::new(Category::Files, Message::EarlierCopy, copy, context.fate_of(copy), Message::MadeByWipecheck)
            .size(size)
    };
    context.tree.copies.iter().map(to_finding).collect()
}
