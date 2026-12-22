use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::Path;

use super::trusted::is_trusted;
use crate::message::Message;
use crate::process::hidden_command;

/// The settings of a repository can also name programs, so everything that starts them is off.
const READ_ONLY_FLAGS: [&str; 10] = [
    "--no-pager",
    "--no-optional-locks",
    "-c",
    "core.fsmonitor=false",
    "-c",
    "core.hooksPath=NUL",
    "-c",
    "log.showSignature=false",
    "-c",
    "core.quotepath=false",
];
/// Git downloads missing parts of a repository by itself. No protocol has this name, so none is allowed.
const OFFLINE: [(&str, &str); 2] = [("GIT_NO_LAZY_FETCH", "1"), ("GIT_ALLOW_PROTOCOL", "none")];

/// Commands that read the content of files need the switches of `turn_filters_off`.
pub fn git(repo: &Path, args: &[impl AsRef<OsStr>]) -> Result<String, Message> {
    let mut command = hidden_command("git");
    command.args(READ_ONLY_FLAGS).envs(OFFLINE);
    if is_trusted(repo) {
        command.arg("-c").arg(format!("safe.directory={}", repo.to_string_lossy().replace('\\', "/")));
    }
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
