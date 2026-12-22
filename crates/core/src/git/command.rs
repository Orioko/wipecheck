use std::ffi::OsStr;
use std::io::ErrorKind;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const READ_ONLY_FLAGS: [&str; 5] = ["--no-optional-locks", "-c", "core.fsmonitor=false", "-c", "core.quotepath=false"];

pub fn git(repo: &Path, args: &[impl AsRef<OsStr>]) -> Result<String, String> {
    let output = Command::new("git")
        .args(READ_ONLY_FLAGS)
        .arg("-C")
        .arg(repo)
        .args(args)
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => "Git is not installed".to_owned(),
            _ => error.to_string(),
        })?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let errors = String::from_utf8_lossy(&output.stderr);
    Err(errors.trim().lines().next().unwrap_or("Git stopped without an explanation").to_owned())
}
