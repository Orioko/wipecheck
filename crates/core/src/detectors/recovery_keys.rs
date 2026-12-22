use std::path::Path;

use crate::context::ScanContext;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::{Category, Fate};

fn to_finding(drive: String) -> Finding {
    let title = Message::RecoveryKey { drive: drive.clone() };
    Finding::new(Category::Secrets, title, Path::new(""), Fate::Lost, Message::RecoveryKeyNeeded)
        .manual_step(Some(Message::RecoveryKeyHint { name: drive }))
}

/// This Windows opens an encrypted drive by itself, so it is easy to forget that the next one asks for the key.
/// The drive with Windows is left out, because it is wiped or stays behind.
pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let system_drive = context.system.system_drive.to_uppercase();
    let letter = |root: &std::path::PathBuf| root.to_string_lossy().trim_end_matches('\\').to_uppercase();
    context.system.encrypted_drives.iter().map(letter).filter(|drive| *drive != system_drive).map(to_finding).collect()
}
