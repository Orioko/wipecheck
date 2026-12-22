use std::error::Error;
use std::io;

use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_CLOUD_FILE_AUTHENTICATION_FAILED, ERROR_CLOUD_FILE_NETWORK_UNAVAILABLE,
    ERROR_CLOUD_FILE_PROVIDER_NOT_RUNNING, ERROR_CLOUD_FILE_PROVIDER_TERMINATED, ERROR_CLOUD_FILE_REQUEST_TIMEOUT,
    ERROR_CLOUD_FILE_UNSUCCESSFUL, ERROR_CRC, ERROR_DEVICE_NOT_CONNECTED, ERROR_DISK_CORRUPT, ERROR_DISK_FULL,
    ERROR_FILE_CORRUPT, ERROR_FILE_NOT_FOUND, ERROR_FILE_TOO_LARGE, ERROR_FILENAME_EXCED_RANGE, ERROR_HANDLE_DISK_FULL,
    ERROR_IO_DEVICE, ERROR_LOCK_VIOLATION, ERROR_NO_SUCH_DEVICE, ERROR_NOT_READY, ERROR_PATH_NOT_FOUND,
    ERROR_SHARING_VIOLATION, ERROR_VIRUS_DELETED, ERROR_VIRUS_INFECTED, ERROR_WRITE_PROTECT,
};

use super::Message;

fn known_reason(code: u32) -> Option<Message> {
    Some(match code {
        ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION => Message::UsedByAnotherProgram,
        ERROR_ACCESS_DENIED => Message::AccessDenied,
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Message::NoLongerThere,
        ERROR_DISK_FULL | ERROR_HANDLE_DISK_FULL => Message::DriveFull,
        ERROR_FILE_TOO_LARGE => Message::FileTooLargeForDrive,
        ERROR_FILENAME_EXCED_RANGE => Message::NameTooLong,
        ERROR_WRITE_PROTECT => Message::DriveReadOnly,
        ERROR_NOT_READY | ERROR_DEVICE_NOT_CONNECTED | ERROR_NO_SUCH_DEVICE => Message::DriveDisconnected,
        ERROR_CRC | ERROR_IO_DEVICE | ERROR_FILE_CORRUPT | ERROR_DISK_CORRUPT => Message::DriveDamaged,
        ERROR_VIRUS_INFECTED | ERROR_VIRUS_DELETED => Message::BlockedByAntivirus,
        ERROR_CLOUD_FILE_PROVIDER_NOT_RUNNING
        | ERROR_CLOUD_FILE_PROVIDER_TERMINATED
        | ERROR_CLOUD_FILE_NETWORK_UNAVAILABLE
        | ERROR_CLOUD_FILE_AUTHENTICATION_FAILED
        | ERROR_CLOUD_FILE_REQUEST_TIMEOUT
        | ERROR_CLOUD_FILE_UNSUCCESSFUL => Message::CloudFileNotDownloaded,
        _ => return None,
    })
}

/// Rare errors keep the explanation of Windows, which comes in the language of Windows.
impl From<&io::Error> for Message {
    fn from(error: &io::Error) -> Self {
        if let Some(message) = error.get_ref().and_then(|inner| inner.downcast_ref::<Self>()) {
            return message.clone();
        }
        let code = error.raw_os_error().and_then(|code| u32::try_from(code).ok());
        code.and_then(known_reason).unwrap_or_else(|| error.to_string().into())
    }
}

/// Lets a message travel as an error of a file and come out again.
impl Error for Message {}

impl From<io::Error> for Message {
    fn from(error: io::Error) -> Self {
        Self::from(&error)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn common_errors_have_their_own_wording() {
        let folder = tempfile::tempdir().unwrap();
        let missing = fs::read(folder.path().join("missing.txt")).unwrap_err();
        assert_eq!(Message::from(missing), Message::NoLongerThere);
        let is_a_folder = fs::write(folder.path(), "text").unwrap_err();
        assert_eq!(Message::from(is_a_folder), Message::AccessDenied);
    }

    #[test]
    fn other_errors_keep_their_explanation() {
        let error = io::Error::other("The tape is torn");
        assert_eq!(Message::from(error), Message::Plain { text: "The tape is torn".into() });
    }
}
