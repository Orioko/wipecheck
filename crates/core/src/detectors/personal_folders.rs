use rayon::prelude::*;

use super::folder_finding::folder_finding;
use crate::context::ScanContext;
use crate::finding::Finding;

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let folders = context.system.folders.par_iter().filter(|folder| folder.path.is_dir());
    folders.filter_map(|folder| folder_finding(&folder.path, folder.name.clone(), context)).collect()
}
