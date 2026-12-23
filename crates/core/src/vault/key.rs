use std::fmt;
use std::fs::File;
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::iter;
use std::ops::RangeInclusive;
use std::path::Path;

use age::secrecy::SecretString;
use age::stream::{StreamReader, StreamWriter};
use age::{DecryptError, Decryptor, Encryptor, pq};

use crate::message::Message;
use crate::wide::to_verbatim;

/// What stands before the content of an encrypted file. Its length is not always the same.
const HEADER: RangeInclusive<u64> = 1_500..=8_000;
const NONCE: u64 = 16;
/// The content is encrypted in parts, each with a proof of its own.
const PART: u64 = 1 << 16;
const PROOF: u64 = 16;

/// Whether an encrypted file of this length can have a content of that size. A more exact answer needs the key.
pub fn can_hold(sealed: u64, plain: u64) -> bool {
    let parts = plain.div_ceil(PART).max(1);
    sealed.checked_sub(NONCE + plain + parts * PROOF).is_some_and(|header| HEADER.contains(&header))
}

/// Every copy has a key of its own, and the password opens only the key. So a file needs no slow work of its own.
#[derive(Clone)]
pub struct Key {
    identity: pq::Identity,
    /// Follows from the identity, but not in a moment.
    recipient: pq::Recipient,
}

/// The file is not what was written into the copy.
pub(super) fn damage() -> io::Error {
    io::Error::other(Message::DamagedInCopy)
}

pub(super) fn is_damage(error: &io::Error) -> bool {
    error.get_ref().and_then(|inner| inner.downcast_ref()) == Some(&Message::DamagedInCopy)
}

fn explain(error: io::Error) -> io::Error {
    if matches!(error.kind(), ErrorKind::InvalidData | ErrorKind::UnexpectedEof) { damage() } else { error }
}

/// Every part is proved to be what was written before anybody gets to see it.
pub struct Opened<R>(StreamReader<R>);

impl<R: Read> Read for Opened<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.0.read(buffer).map_err(explain)
    }
}

impl From<pq::Identity> for Key {
    fn from(identity: pq::Identity) -> Self {
        Self { recipient: identity.to_public(), identity }
    }
}

impl Key {
    pub(super) fn generate() -> Self {
        pq::Identity::generate().into()
    }

    pub(super) fn read(text: &str) -> Option<Self> {
        text.lines().find_map(|line| line.trim().parse::<pq::Identity>().ok()).map(Self::from)
    }

    pub(super) fn write(&self) -> SecretString {
        self.identity.to_string()
    }

    pub(super) fn is_same(&self, other: &Self) -> bool {
        self.recipient == other.recipient
    }

    /// The writer has to be finished, or the end of the content is missing.
    pub fn seal<W: Write>(&self, output: W) -> io::Result<StreamWriter<W>> {
        let encryptor = Encryptor::with_recipients(iter::once(&self.recipient as _)).map_err(io::Error::other)?;
        encryptor.wrap_output(output)
    }

    pub fn open<R: Read>(&self, sealed: R) -> io::Result<Opened<R>> {
        let decryptor = Decryptor::new(sealed).and_then(|file| file.decrypt(iter::once(&self.identity as _)));
        decryptor.map(Opened).map_err(|error| match error {
            DecryptError::Io(error) => explain(error),
            _ => damage(),
        })
    }

    pub fn open_file(&self, file: &Path) -> io::Result<Opened<File>> {
        self.open(File::open(to_verbatim(file))?)
    }

    /// The size of the content without reading all of it.
    pub fn plain_size(&self, file: &Path) -> io::Result<u64> {
        self.open_file(file)?.0.seek(SeekFrom::End(0)).map_err(explain)
    }
}

/// The key must never get into a message.
impl fmt::Debug for Key {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("Key")
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn seal(key: &Key, content: &[u8]) -> Vec<u8> {
        let mut sealed = key.seal(Vec::new()).unwrap();
        sealed.write_all(content).unwrap();
        sealed.finish().unwrap()
    }

    fn open(key: &Key, sealed: &[u8]) -> io::Result<Vec<u8>> {
        let mut content = Vec::new();
        key.open(sealed)?.read_to_end(&mut content).map(|_| content)
    }

    #[test]
    fn the_length_tells_nearly_how_much_is_inside() {
        let key = Key::generate();
        for size in [0, 1, 65_535, 65_536, 65_537, 200_000] {
            for _ in 0..50 {
                let sealed = seal(&key, &vec![7; size]).len() as u64;
                assert!(can_hold(sealed, size as u64), "{size}: {sealed}");
                assert!(!can_hold(sealed - 1_000, size as u64), "{size}: {sealed}");
                assert!(!can_hold(sealed, size as u64 + 1_000), "{size}: {sealed}");
            }
        }
    }

    #[test]
    fn only_the_right_key_opens_an_undamaged_file() {
        let key = Key::generate();
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("a.age");
        for size in [0, 1, 65_535, 65_536, 65_537, 200_000] {
            let content = vec![7; size];
            let sealed = seal(&key, &content);
            fs::write(&file, &sealed).unwrap();
            assert_eq!(open(&key, &sealed).unwrap(), content);
            assert_eq!(key.plain_size(&file).unwrap(), size as u64);
            assert!(is_damage(&open(&Key::generate(), &sealed).unwrap_err()), "{size}");
            let mut damaged = sealed.clone();
            *damaged.last_mut().unwrap() ^= 1;
            assert!(is_damage(&open(&key, &damaged).unwrap_err()), "{size}");
            assert!(is_damage(&open(&key, &sealed[..sealed.len() - 1]).unwrap_err()), "{size}");
            assert!(is_damage(&open(&key, &[sealed, vec![0]].concat()).unwrap_err()), "{size}");
        }
        for other in ["", "plain text", "age-encryption.org/v1\n"] {
            assert!(is_damage(&open(&key, other.as_bytes()).unwrap_err()), "{other}");
        }
    }
}
