use std::fmt;
use std::fs;
use std::io::{Read, Write};
use std::iter;
use std::path::{Path, PathBuf};

use age::secrecy::{ExposeSecret, SecretString};
use age::{DecryptError, Decryptor, Encryptor, scrypt};

use super::key::Key;
use crate::files::checked_copy::write_checked;
use crate::files::checksum::Checksum;
use crate::files::monitor::CopyMonitor;
use crate::message::Message;

/// One damaged file must not cost the whole copy, so there are two of them.
pub const KEY_FILES: [&str; 2] = ["wipecheck-key.age", "wipecheck-key-2.age"];
/// About a second and 256 MB for every guess, as in the program `age` itself.
const WORK: u8 = 18;
/// A copy could come from anywhere and ask for hours.
const MOST_WORK: u8 = 20;
const SHORTEST_PASSWORD: usize = 8;

/// A key together with the content of the file that keeps it and opens only with the password.
#[derive(Clone)]
pub struct LockedKey {
    pub(crate) key: Key,
    file: Vec<u8>,
}

fn lock(key: &Key, password: &SecretString) -> Result<Vec<u8>, Message> {
    let mut recipient = scrypt::Recipient::new(password.clone());
    recipient.set_work_factor(WORK);
    let encryptor = Encryptor::with_recipients(iter::once(&recipient as _)).map_err(|error| error.to_string())?;
    let mut writer = encryptor.wrap_output(Vec::new())?;
    writer.write_all(key.write().expose_secret().as_bytes())?;
    writer.write_all(b"\n")?;
    Ok(writer.finish()?)
}

pub(super) fn unlock(file: &[u8], password: &SecretString) -> Result<Key, Message> {
    let mut identity = scrypt::Identity::new(password.clone());
    identity.set_max_work_factor(MOST_WORK);
    let decryptor = Decryptor::new(file).map_err(|_| Message::KeyDamaged)?;
    let mut reader = decryptor.decrypt(iter::once(&identity as _)).map_err(|error| match error {
        DecryptError::DecryptionFailed | DecryptError::KeyDecryptionFailed => Message::WrongPassword,
        _ => Message::KeyDamaged,
    })?;
    let mut text = String::new();
    reader.read_to_string(&mut text).map_err(|_| Message::KeyDamaged)?;
    Key::read(&text).ok_or(Message::KeyDamaged)
}

pub fn has_key(copy: &Path) -> bool {
    KEY_FILES.iter().any(|name| copy.join(name).is_file())
}

/// What is left of the key files in a copy. Both are the same unless one of them is damaged.
pub(super) fn read_key_files(copy: &Path) -> Vec<Vec<u8>> {
    let mut files: Vec<_> = KEY_FILES.iter().filter_map(|name| fs::read(copy.join(name)).ok()).collect();
    files.dedup();
    files
}

impl LockedKey {
    /// The password has to open the new key before anything is encrypted with it, or nobody could open the copy.
    pub fn new(password: String) -> Result<Self, Message> {
        if password.chars().count() < SHORTEST_PASSWORD {
            return Err(Message::PasswordTooShort { count: SHORTEST_PASSWORD as u64 });
        }
        let password = SecretString::from(password);
        let key = Key::generate();
        let file = lock(&key, &password)?;
        if unlock(&file, &password)?.is_same(&key) { Ok(Self { key, file }) } else { Err(Message::KeyDamaged) }
    }

    /// Puts the key into a copy. Copies with the same key open together.
    pub(crate) fn save(&self, copy: &Path, monitor: &CopyMonitor) -> Result<Vec<(PathBuf, Checksum)>, Message> {
        let files = KEY_FILES.iter().map(|name| copy.join(name));
        files.map(|file| Ok((file.clone(), write_checked(&self.file, &file, monitor)?))).collect()
    }
}

/// Without the content, which would help to guess the password.
impl fmt::Debug for LockedKey {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("LockedKey")
    }
}

#[cfg(test)]
mod tests {
    use age::Callbacks;
    use age::encrypted::Identity;

    use super::*;

    const PASSWORD: &str = "a long password";

    #[derive(Clone)]
    struct Typed;

    impl Callbacks for Typed {
        fn display_message(&self, _: &str) {}

        fn confirm(&self, _: &str, _: &str, _: Option<&str>) -> Option<bool> {
            None
        }

        fn request_public_string(&self, _: &str) -> Option<String> {
            None
        }

        fn request_passphrase(&self, _: &str) -> Option<SecretString> {
            Some(PASSWORD.to_owned().into())
        }
    }

    /// The page in the copy promises that other programs with this format open it without Wipecheck.
    #[test]
    fn the_key_file_is_an_ordinary_locked_identity() {
        let locked = LockedKey::new(PASSWORD.to_owned()).unwrap();
        let mut sealed = locked.key.seal(Vec::new()).unwrap();
        sealed.write_all(b"note").unwrap();
        let sealed = sealed.finish().unwrap();

        let identity = Identity::from_buffer(&locked.file[..], None, Typed, None).unwrap().unwrap();
        let decryptor = Decryptor::new(&sealed[..]).unwrap();
        let mut content = String::new();
        decryptor.decrypt(iter::once(&identity as &dyn age::Identity)).unwrap().read_to_string(&mut content).unwrap();
        assert_eq!(content, "note");
    }
}
