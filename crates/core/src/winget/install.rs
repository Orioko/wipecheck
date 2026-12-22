use std::io::ErrorKind;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use super::command;
use super::outcome::{InstallOutcome, InstallProgress};
use crate::message::Message;

/// The user agrees to the licences by pressing the button.
const SILENT: [&str; 5] =
    ["--exact", "--silent", "--no-upgrade", "--accept-package-agreements", "--accept-source-agreements"];

fn install(winget: &Path, id: &str) -> Result<InstallOutcome, Message> {
    let output =
        command(winget, &["install", "--id", id]).args(SILENT).output().map_err(|error| match error.kind() {
            ErrorKind::NotFound => Message::WingetMissing,
            _ => error.into(),
        })?;
    Ok(InstallOutcome::of_code(output.status.code().unwrap_or(-1)))
}

/// One after another. An installer that is cut short leaves half a program, so stopping waits for the current one.
pub fn install_programs(
    winget: &Path,
    ids: &[&str],
    is_cancelled: &AtomicBool,
    notify: &dyn Fn(InstallProgress),
) -> Result<(), Message> {
    for id in ids {
        if is_cancelled.load(Ordering::Relaxed) {
            break;
        }
        notify(InstallProgress { id: (*id).to_owned(), outcome: None });
        let outcome = install(winget, id)?;
        notify(InstallProgress { id: (*id).to_owned(), outcome: Some(outcome) });
    }
    Ok(())
}
