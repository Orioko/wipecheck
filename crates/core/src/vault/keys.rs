use std::collections::HashMap;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use age::secrecy::SecretString;

use super::key::Key;
use super::locked_key::{read_key_files, unlock};
use super::name::{plain_name, sealed_path};
use crate::message::Message;
use crate::wide::to_verbatim;

/// The keys of the copies that the user has opened with a password, each with the folder of its copy. For all other
/// copies the answers are about the files as they are.
#[derive(Clone, Debug, Default)]
pub struct Keys(Vec<(PathBuf, Key)>);

impl Keys {
    /// Opens the copies that the password fits. Copies made one after another have the same key, so every key file is
    /// tried only once.
    pub fn unlock(&mut self, copies: &[PathBuf], password: String) -> Result<(), Message> {
        let password = SecretString::from(password);
        let mut tried = HashMap::new();
        let before = self.0.len();
        for copy in copies {
            let mut files = read_key_files(copy).into_iter();
            let key = files.find_map(|file| {
                let attempt = tried.entry(file).or_insert_with_key(|file| unlock(file, &password));
                attempt.as_ref().ok().cloned()
            });
            self.0.extend(key.map(|key| (to_verbatim(copy), key)));
        }
        if self.0.len() > before {
            return Ok(());
        }
        let is_wrong = tried.values().any(|attempt| matches!(attempt, Err(Message::WrongPassword)));
        Err(if is_wrong { Message::WrongPassword } else { Message::KeyDamaged })
    }

    /// The key of the copy that holds the path.
    pub fn of_copy(&self, path: &Path) -> Option<&Key> {
        let path = to_verbatim(path);
        self.0.iter().find(|(copy, _)| path.starts_with(copy)).map(|(_, key)| key)
    }

    /// The key of an encrypted file.
    pub fn of(&self, file: &Path) -> Option<&Key> {
        plain_name(file.file_name()?).and_then(|_| self.of_copy(file))
    }

    /// The name that a file had before it got into the copy.
    pub fn name_of(&self, file: &Path) -> OsString {
        let name = file.file_name().unwrap_or_default();
        self.of(file).and_then(|_| plain_name(name)).unwrap_or_else(|| name.to_owned())
    }

    /// Where the copy has the file with this path.
    pub fn locate(&self, file: &Path) -> PathBuf {
        if self.of_copy(file).is_some() { sealed_path(file) } else { file.to_owned() }
    }

    /// The size of the content.
    pub fn size_of(&self, file: &Path) -> io::Result<u64> {
        self.of(file).map_or_else(|| Ok(fs::metadata(file)?.len()), |key| key.plain_size(file))
    }

    pub fn open(&self, file: &Path) -> io::Result<Box<dyn Read>> {
        Ok(match self.of(file) {
            Some(key) => Box::new(key.open_file(file)?),
            None => Box::new(File::open(file)?),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use super::super::locked_key::{LockedKey, has_key};
    use super::*;
    use crate::files::monitor::CopyMonitor;

    fn open(copies: &[PathBuf], password: &str) -> Result<usize, Message> {
        let mut keys = Keys::default();
        keys.unlock(copies, password.into())?;
        Ok(copies.iter().filter(|copy| keys.of_copy(&copy.join("a")).is_some()).count())
    }

    #[test]
    fn a_password_opens_every_copy_that_it_fits() {
        let short = LockedKey::new("пароль1".into()).unwrap_err();
        assert_eq!(short, Message::PasswordTooShort { count: 8 });

        let root = tempfile::tempdir().unwrap();
        let copies: Vec<_> = ["1", "2", "3"].iter().map(|name| root.path().join(name)).collect();
        let [mine, other] = ["мой пароль 🔑", "other password"].map(|text| LockedKey::new(text.into()).unwrap());
        let is_cancelled = AtomicBool::new(false);
        let monitor = CopyMonitor::new(0, &is_cancelled, &|_| {});
        for (copy, key) in copies.iter().zip([&mine, &mine, &other]) {
            fs::create_dir(copy).unwrap();
            assert!(!has_key(copy));
            assert_eq!(key.save(copy, &monitor).unwrap().len(), 2);
            assert!(has_key(copy));
        }
        assert_eq!(open(&copies, "мой пароль 🔑"), Ok(2));
        assert_eq!(open(&copies, "other password"), Ok(1));
        assert_eq!(open(&copies, "мой пароль"), Err(Message::WrongPassword));

        let [first, second] = ["wipecheck-key.age", "wipecheck-key-2.age"].map(|name| copies[2].join(name));
        let copy = &copies[2..];
        fs::write(&first, "damaged").unwrap();
        assert_eq!(open(copy, "other password"), Ok(1));
        assert_eq!(open(copy, "wrong password"), Err(Message::WrongPassword));
        fs::remove_file(&second).unwrap();
        assert_eq!(open(copy, "other password"), Err(Message::KeyDamaged));
        fs::remove_file(&first).unwrap();
        assert_eq!(open(copy, "other password"), Err(Message::KeyDamaged));
    }
}
