use serde::Serialize;

use crate::message::Message;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum InstallOutcome {
    Installed,
    AlreadyThere,
    /// It works after the next start of Windows.
    NeedsRestart,
    Failed {
        message: Message,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InstallProgress {
    pub id: String,
    /// Nothing while the program is being installed.
    pub outcome: Option<InstallOutcome>,
}

/// See `returnCodes.md` in the documentation of winget.
fn explain(code: u32) -> Message {
    match code {
        0x8A15_0002 => Message::WingetTooOld,
        0x8A15_0008 | 0x8A15_000F | 0x8A15_0045 | 0x8A15_004B | 0x8A15_0107 => Message::InstallOffline,
        0x8A15_0014 | 0x8A15_0017 => Message::InstallNotInCatalogue,
        0x8A15_0101 | 0x8A15_0103 | 0x8A15_0111 => Message::InstallInUse,
        0x8A15_0102 | 0x8A15_010A => Message::InstallAfterRestart,
        0x8A15_010C | 0x8007_04C7 => Message::InstallDeclined,
        _ => Message::InstallFailed { code: format!("0x{code:08X}") },
    }
}

impl InstallOutcome {
    pub fn of_code(code: i32) -> Self {
        match code.cast_unsigned() {
            0 => Self::Installed,
            0x8A15_002B | 0x8A15_0061 | 0x8A15_010D | 0x8A15_010E => Self::AlreadyThere,
            0x8A15_0109 | 0x8A15_010B => Self::NeedsRestart,
            code => Self::Failed { message: explain(code) },
        }
    }
}
