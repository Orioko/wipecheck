use std::env;
use std::path::PathBuf;
use std::process::Command;

use crate::message::Message;

pub fn open_docker() -> Result<(), Message> {
    let programs = env::var_os("ProgramFiles").map(PathBuf::from).unwrap_or_default();
    let program = programs.join(r"Docker\Docker\Docker Desktop.exe");
    if !program.is_file() {
        return Err(Message::ProgramNotFound { app: "Docker Desktop".into() });
    }
    Command::new(program).spawn()?;
    Ok(())
}
