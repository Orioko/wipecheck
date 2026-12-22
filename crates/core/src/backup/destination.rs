use std::path::{self, Path, PathBuf};

use crate::files::paths::is_same_or_inside;
use crate::finding::{CopyPlan, Finding};
use crate::system::drives::free_bytes;

fn source_of(finding: &Finding) -> Option<&Path> {
    match &finding.copy {
        Some(CopyPlan::Folder { path, .. }) => Some(path),
        _ => None,
    }
}

pub fn check_destination(destination: &str, findings: &[&Finding]) -> Result<PathBuf, String> {
    let entered = Path::new(destination.trim());
    if !entered.is_absolute() {
        return Err(r"Enter a full path, for example E:\backup".to_owned());
    }
    let destination = path::absolute(entered).map_err(|error| error.to_string())?;
    let sources = findings.iter().filter_map(|finding| source_of(finding));
    if let Some(source) = sources.into_iter().find(|source| is_same_or_inside(&destination, source)) {
        return Err(format!("This folder is inside {}, which is being copied. Pick another one.", source.display()));
    }
    let root = destination.ancestors().last().unwrap_or(&destination);
    let free = free_bytes(root).ok_or_else(|| format!("Drive {} is not available", root.display()))?;
    let needed: u64 = findings.iter().filter_map(|finding| finding.item.size_bytes).sum();
    if needed > free {
        return Err("There is not enough free space on this drive".to_owned());
    }
    Ok(destination)
}
