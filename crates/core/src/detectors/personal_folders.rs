use rayon::prelude::*;

use super::folder_finding::folder_finding;
use crate::context::ScanContext;
use crate::finding::Finding;
use crate::message::Message;
use crate::system::NamedPath;

fn title_of(folder: &NamedPath) -> Message {
    match folder.name.as_str() {
        "Desktop" => Message::Desktop,
        "Documents" => Message::Documents,
        "Downloads" => Message::Downloads,
        "Pictures" => Message::Pictures,
        "Videos" => Message::Videos,
        "Music" => Message::Music,
        _ => folder.name.clone().into(),
    }
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let folders = context.system.folders.par_iter().filter(|folder| folder.path.is_dir());
    folders.filter_map(|folder| folder_finding(&folder.path, title_of(folder), context)).collect()
}
