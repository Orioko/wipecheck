use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use chrono::Local;

use crate::files::probe::file_size;
use crate::finding::Finding;
use crate::message::Message;
use crate::process::hidden_command;

fn archive_path(name: &str, folder: &Path) -> PathBuf {
    let safe_name: String = name.chars().map(|letter| if letter.is_alphanumeric() { letter } else { '-' }).collect();
    folder.join(format!("wsl-{safe_name}-{}.tar", Local::now().format("%Y-%m-%d-%H-%M-%S")))
}

const PAUSE: Duration = Duration::from_millis(100);

/// An export can take an hour, and it must not go on when the program has closed.
fn run_until_cancelled(command: &mut Command, is_cancelled: &AtomicBool) -> io::Result<Output> {
    let mut child = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    while child.try_wait()?.is_none() {
        if is_cancelled.load(Ordering::Relaxed) {
            child.kill()?;
            break;
        }
        thread::sleep(PAUSE);
    }
    child.wait_with_output()
}

/// The exit code alone is not trusted: without a file on the disk nothing is saved.
/// The archive gets its name at the end, so a file that was cut short never looks like a finished one.
fn export_with(program: &OsStr, name: &str, archive: &Path, is_cancelled: &AtomicBool) -> Result<(), Message> {
    let draft = archive.with_extension("unfinished");
    let mut command = hidden_command(program);
    command.args(["--export", name]).arg(&draft).env("WSL_UTF8", "1");
    let output = run_until_cancelled(&mut command, is_cancelled)?;
    if output.status.success() && file_size(&draft) > 0 {
        return Ok(fs::rename(&draft, archive)?);
    }
    let _ = fs::remove_file(&draft);
    let said = if output.stderr.is_empty() { output.stdout } else { output.stderr };
    let said = String::from_utf8_lossy(&said);
    let first_line = said.lines().map(str::trim).find(|line| !line.is_empty());
    Err(first_line.map_or(Message::WslExportFailed, |line| line.to_owned().into()))
}

/// Saves a whole Linux system as one archive and returns the path of the archive.
pub fn export_wsl(finding: &Finding, destination: &Path, is_cancelled: &AtomicBool) -> Result<PathBuf, Message> {
    let Some(Message::WslExportHint { name }) = &finding.item.manual_step else { return Err(Message::NothingSelected) };
    if !destination.is_absolute() {
        return Err(Message::NotFullPath);
    }
    fs::create_dir_all(destination)?;
    let archive = archive_path(name, destination);
    export_with(OsStr::new("wsl.exe"), name, &archive, is_cancelled)?;
    Ok(archive)
}

#[cfg(test)]
mod tests {
    use super::*;

    static NOT_CANCELLED: AtomicBool = AtomicBool::new(false);

    fn fake_wsl(folder: &Path, script: &str) -> PathBuf {
        let program = folder.join("wsl.cmd");
        fs::write(&program, format!("@echo off\r\n{script}\r\n")).unwrap();
        program
    }

    #[test]
    fn an_export_counts_only_with_an_archive() {
        let folder = tempfile::tempdir().unwrap();
        let archive = archive_path("Ubuntu 24.04", folder.path());
        assert!(archive.to_string_lossy().contains("wsl-Ubuntu-24-04-"));

        let silent = fake_wsl(folder.path(), "exit /b 0");
        assert_eq!(export_with(silent.as_os_str(), "Ubuntu", &archive, &NOT_CANCELLED), Err(Message::WslExportFailed));
        let refused = fake_wsl(folder.path(), "echo There is no such distribution.\r\nexit /b 1");
        assert_eq!(
            export_with(refused.as_os_str(), "Ubuntu", &archive, &NOT_CANCELLED),
            Err("There is no such distribution.".to_owned().into())
        );
        assert!(!archive.with_extension("unfinished").exists());
        let cut_short = fake_wsl(folder.path(), "echo part> %3\r\nexit /b 1");
        assert!(export_with(cut_short.as_os_str(), "Ubuntu", &archive, &NOT_CANCELLED).is_err());
        assert!(!archive.exists() && !archive.with_extension("unfinished").exists());
        let working = fake_wsl(folder.path(), "echo files of %2> %3");
        assert_eq!(export_with(working.as_os_str(), "Ubuntu", &archive, &NOT_CANCELLED), Ok(()));
        assert!(fs::read_to_string(&archive).unwrap().contains("files of Ubuntu"));
    }

    #[test]
    fn a_cancelled_export_stops_and_leaves_nothing_behind() {
        let folder = tempfile::tempdir().unwrap();
        let archive = archive_path("Ubuntu", folder.path());
        let slow = fake_wsl(folder.path(), "echo part> %3\r\nfor /l %%i in (0,0,1) do @rem");
        let is_cancelled = AtomicBool::new(false);
        thread::scope(|scope| {
            let export = scope.spawn(|| export_with(slow.as_os_str(), "Ubuntu", &archive, &is_cancelled));
            while !archive.with_extension("unfinished").exists() {
                thread::sleep(PAUSE);
            }
            is_cancelled.store(true, Ordering::Relaxed);
            assert!(export.join().unwrap().is_err());
        });
        assert!(!archive.exists() && !archive.with_extension("unfinished").exists());
    }
}
