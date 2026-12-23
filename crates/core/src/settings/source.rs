use std::io::{self, ErrorKind};
use std::path::PathBuf;

use super::document::{Document, ReadSettings};
use super::hosts::{count_own_lines, read_hosts};
use super::known::KnownKeys;
use super::networks::Networks;
use super::part::Part;
use super::put_keys::put_keys;
use super::reg_file::{read_reg, write_reg};
use super::registry::Registry;
use super::tasks::Tasks;
use crate::message::Message;
use crate::model::FailedFile;

/// Takes what is replaced before anything new is written.
pub type Keep<'a> = &'a dyn Fn(&Document) -> io::Result<()>;

/// The folder of the user on the old PC and on this one.
pub struct Homes {
    pub old: String,
    pub new: String,
}

pub enum Change {
    /// The PC has the saved setting now.
    Done,
    /// The PC has another one, and it stays.
    Differs(String),
}

#[derive(Default)]
pub struct PutSettings {
    pub failed: Vec<FailedFile>,
    /// Names of the settings that this PC has in another state.
    pub different: Vec<String>,
}

impl PutSettings {
    pub fn join(&mut self, other: Self) {
        self.failed.extend(other.failed);
        self.different.extend(other.different);
    }
}

impl FromIterator<(String, io::Result<Change>)> for PutSettings {
    fn from_iter<T: IntoIterator<Item = (String, io::Result<Change>)>>(changes: T) -> Self {
        let mut outcome = Self::default();
        for (path, change) in changes {
            match change {
                Ok(Change::Done) => {}
                Ok(Change::Differs(name)) => outcome.different.push(name),
                Err(error) => outcome.failed.push(FailedFile { path, error: (&error).into() }),
            }
        }
        outcome
    }
}

/// Where the settings of this PC are. Tests and demos have their own.
#[derive(Clone, Debug)]
pub struct SettingsSource {
    pub registry: Registry,
    pub networks: Networks,
    pub tasks: Tasks,
    pub hosts: PathBuf,
}

fn read_keys(registry: &Registry, known: &KnownKeys) -> io::Result<Vec<Document>> {
    let keys = registry.read(known)?;
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let content = write_reg(&keys);
    /* What cannot be read back is no copy. */
    if read_reg(&content) != Some(keys) {
        return Err(ErrorKind::InvalidData.into());
    }
    Ok(vec![Document { name: format!("{}.reg", known.id), content }])
}

impl SettingsSource {
    /// How many networks, tasks or lines of the user there are. For the others whether there is anything.
    pub fn count(&self, part: Part) -> io::Result<usize> {
        match part {
            Part::Networks => self.networks.count(),
            Part::Tasks => Ok(self.tasks.read()?.count()),
            Part::Hosts => count_own_lines(&self.hosts),
            Part::Keys(known) => Ok(self.registry.read(known)?.iter().map(|key| key.values.len()).sum()),
        }
    }

    pub fn read(&self, part: Part) -> io::Result<ReadSettings> {
        match part {
            Part::Networks => self.networks.read(),
            Part::Tasks => self.tasks.read(),
            Part::Hosts => read_hosts(&self.hosts).map(ReadSettings::from),
            Part::Keys(known) => read_keys(&self.registry, known).map(ReadSettings::from),
        }
    }

    /// Adds what this PC lacks. What it has in another state stays, unless `keep` takes it.
    pub fn put(&self, part: Part, documents: &[Document], homes: &Homes, keep: Option<Keep>) -> PutSettings {
        match part {
            Part::Networks => self.networks.put(documents, keep),
            Part::Keys(known) => put_keys(&self.registry, known, documents, homes, keep),
            Part::Tasks | Part::Hosts => {
                let refuse = |document: &Document| {
                    let error = io::Error::other(part.needs_user().unwrap_or(Message::PlaceUnknown));
                    (document.name.clone(), Err(error))
                };
                documents.iter().map(refuse).collect()
            }
        }
    }
}
