use std::fs;
use std::path::{self, Path, PathBuf};

use crate::files::paths::is_same_or_inside;
use crate::finding::{CopyPlan, Finding};
use crate::message::Message;
use crate::system::drives::free_bytes;
use crate::system::this_pc::is_this_pc;

fn sources_of(finding: &Finding) -> &[PathBuf] {
    match &finding.copy {
        Some(CopyPlan::Paths { paths, .. }) => paths,
        _ => &[],
    }
}

/// Follows links and other ways to write a path. The part that does not exist yet stays as it is.
fn resolve(path: &Path) -> PathBuf {
    let find = |folder: &Path| Some(fs::canonicalize(folder).ok()?.join(path.strip_prefix(folder).ok()?));
    path.ancestors().find_map(find).unwrap_or_else(|| path.to_owned())
}

/// The computer of a network path such as `\\nas\files`.
fn host_of(path: &str) -> Option<&str> {
    let share = path
        .strip_prefix(r"\\?\UNC\")
        .or_else(|| path.strip_prefix(r"\\").filter(|rest| !rest.starts_with(['?', '.'])))?;
    share.split('\\').next()
}

/// The drive with Windows is either wiped or left behind, and a folder of another drive can lead back to it.
pub fn check_drive(destination: &Path, system_drive: &str) -> Result<(), Message> {
    let place = resolve(destination).to_string_lossy().to_uppercase();
    if host_of(&place).is_some_and(is_this_pc) {
        return Err(Message::LeadsToThisPc);
    }
    if place.trim_start_matches(r"\\?\").starts_with(&system_drive.to_uppercase()) {
        return Err(Message::OnWindowsDrive { drive: system_drive.to_owned() });
    }
    Ok(())
}

pub fn check_destination(destination: &str, findings: &[&Finding]) -> Result<PathBuf, Message> {
    let entered = Path::new(destination.trim());
    if !entered.is_absolute() {
        return Err(Message::NotFullPath);
    }
    let destination = path::absolute(entered)?;
    let sources = findings.iter().flat_map(|finding| sources_of(finding));
    let place = resolve(&destination);
    if let Some(source) = sources.into_iter().find(|source| is_same_or_inside(&place, &resolve(source))) {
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
