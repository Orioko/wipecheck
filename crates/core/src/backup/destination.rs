use std::path::{self, Path, PathBuf};

use crate::files::paths::is_same_or_inside;
use crate::finding::{CopyPlan, Finding};
use crate::message::Message;
use crate::system::drives::free_bytes;

fn sources_of(finding: &Finding) -> &[PathBuf] {
    match &finding.copy {
        Some(CopyPlan::Paths { paths, .. }) => paths,
        _ => &[],
    }
}

pub fn check_destination(destination: &str, findings: &[&Finding]) -> Result<PathBuf, Message> {
    let entered = Path::new(destination.trim());
    if !entered.is_absolute() {
        return Err(Message::NotFullPath);
    }
    let destination = path::absolute(entered)?;
    let sources = findings.iter().flat_map(|finding| sources_of(finding));
    if let Some(source) = sources.into_iter().find(|source| is_same_or_inside(&destination, source)) {
        return Err(Message::InsideCopiedFolder { path: source.to_string_lossy().into_owned() });
    }
    let root = destination.ancestors().last().unwrap_or(&destination);
    let free =
        free_bytes(root).ok_or_else(|| Message::DriveNotAvailable { path: root.to_string_lossy().into_owned() })?;
    let needed: u64 = findings.iter().filter_map(|finding| finding.item.size_bytes).sum();
    if needed > free {
        return Err(Message::NotEnoughSpace);
    }
    Ok(destination)
}
