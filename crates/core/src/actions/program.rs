use std::path::PathBuf;

use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

use crate::message::Message;

const APP_PATHS: &str = r"Software\Microsoft\Windows\CurrentVersion\App Paths";

fn registered_path(program: &str) -> Option<PathBuf> {
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].into_iter().find_map(|root| {
        let key = RegKey::predef(root).open_subkey(format!(r"{APP_PATHS}\{program}")).ok()?;
        let path: String = key.get_value("").ok()?;
        Some(PathBuf::from(path.trim_matches('"'))).filter(|path| path.is_file())
    })
}

pub fn find_program(name: &'static str, program: &str) -> Result<PathBuf, Message> {
    registered_path(program).ok_or(Message::ProgramNotFound { app: name.into() })
}
