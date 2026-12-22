use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

use crate::message::Message;

/// Explorer returns an error code even when it works, so only the start is checked.
fn start(command: &mut Command) -> Result<(), Message> {
    command.spawn()?;
    Ok(())
}

pub fn open_folder(folder: &Path) -> Result<(), Message> {
    if !folder.is_dir() {
        return Err(Message::NoLongerThere);
    }
    start(Command::new("explorer.exe").arg(folder))
}

/// Opens a folder, or the folder of a file with the file selected.
pub fn show_in_folder(path: &Path) -> Result<(), Message> {
    if path.is_dir() {
        return open_folder(path);
    }
    if !path.is_file() {
        return Err(Message::NoLongerThere);
    }
    start(Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", path.display())))
}

/// Opens a page from the disk in the default browser.
pub fn open_file(file: &Path) -> Result<(), Message> {
    if !file.is_file() {
        return Err(Message::NoLongerThere);
    }
    start(Command::new("explorer.exe").arg(file))
}

/// Opens a web page in the default browser, or a page of Windows Settings.
pub fn open_page(address: &'static str) -> Result<(), Message> {
    start(Command::new("explorer.exe").arg(address))
}
