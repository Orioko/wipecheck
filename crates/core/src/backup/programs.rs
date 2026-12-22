//! The list of programs for people, for winget and for this program.

use std::fs;
use std::path::Path;

use crate::files::checked_copy::write_checked;
use crate::files::copy::CopyOutcome;
use crate::files::monitor::CopyMonitor;
use crate::finding::ProgramList;
use crate::model::FailedFile;
use crate::winget::{Listed, list_programs};

pub const PROGRAM_LIST: &str = "installed-programs.txt";
pub const PROGRAMS: &str = "programs.json";
const WINGET_LIST: &str = "winget.json";

fn save_file(content: &[u8], target: &Path, name: &str, monitor: &CopyMonitor, outcome: &mut CopyOutcome) {
    let file = target.join(name);
    match fs::create_dir_all(target).and_then(|()| write_checked(content, &file, monitor)) {
        Ok(checksum) => outcome.checksums.push((file, checksum)),
        Err(error) => {
            outcome.failed.push(FailedFile { path: file.to_string_lossy().into_owned(), error: (&error).into() });
        }
    }
}

/// Without an answer from winget the copy has only the names, and the user hears about it when putting the copy back.
fn ask_winget(list: &ProgramList, monitor: &CopyMonitor) -> Option<Listed> {
    list_programs(list.winget.as_ref()?, &list.names, &|| monitor.is_cancelled()).ok()?
}

pub fn save_programs(list: &ProgramList, target: &Path, monitor: &CopyMonitor) -> CopyOutcome {
    let mut outcome = CopyOutcome::default();
    save_file(list.text.as_bytes(), target, PROGRAM_LIST, monitor, &mut outcome);
    if let Some(listed) = ask_winget(list, monitor)
        && let Ok(programs) = serde_json::to_vec_pretty(&listed.saved)
    {
        save_file(&programs, target, PROGRAMS, monitor, &mut outcome);
        save_file(&listed.export, target, WINGET_LIST, monitor, &mut outcome);
    }
    outcome
}
