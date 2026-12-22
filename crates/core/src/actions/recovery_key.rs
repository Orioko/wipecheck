use std::process::Command;

use winreg::RegKey;
use winreg::enums::HKEY_LOCAL_MACHINE;

use super::explorer::open_page;
use crate::message::Message;

const KEYS_ONLINE: &str = "https://aka.ms/myrecoverykey";

/// Windows Home calls itself `Core`. It has no page for BitLocker and keeps the keys in the Microsoft account.
fn is_home_edition() -> bool {
    let version = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let edition = version.and_then(|version| version.get_value::<String, _>("EditionID"));
    edition.is_ok_and(|edition| edition.starts_with("Core"))
}

pub fn find_recovery_key() -> Result<(), Message> {
    if is_home_edition() {
        return open_page(KEYS_ONLINE);
    }
    Command::new("control.exe").args(["/name", "Microsoft.BitLockerDriveEncryption"]).spawn()?;
    Ok(())
}
