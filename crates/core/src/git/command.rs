use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::Path;

use crate::message::Message;
use crate::process::hidden_command;

const READ_ONLY_FLAGS: [&str; 5] = ["--no-optional-locks", "-c", "core.fsmonitor=false", "-c", "core.quotepath=false"];

pub fn git(repo: &Path, args: &[impl AsRef<OsStr>]) -> Result<String, Message> {
    let mut command = hidden_command("git");
    command.args(READ_ONLY_FLAGS);
    let output = command.arg("-C").arg(repo).args(args).output().map_err(|error| match error.kind() {
        ErrorKind::NotFound => Message::GitMissing,
        _ => error.into(),
    })?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let errors = String::from_utf8_lossy(&output.stderr);
    Err(errors.trim().lines().next().map_or(Message::GitSilent, |line| line.to_owned().into()))
}
