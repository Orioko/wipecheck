use std::path::Path;
use std::ptr;

use super::known::{KNOWN_KEYS, KnownKeys};
use crate::message::Message;

/// One item of the settings.
#[derive(Clone, Copy, Debug)]
pub enum Part {
    Networks,
    Tasks,
    Hosts,
    Keys(&'static KnownKeys),
}

const NETWORKS: &str = "networks";
const TASKS: &str = "tasks";
const HOSTS: &str = "hosts";

impl PartialEq for Part {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Keys(one), Self::Keys(other)) => ptr::eq(*one, *other),
            _ => self.id() == other.id(),
        }
    }
}

impl Part {
    /// Stands in copies, so it never changes.
    pub fn id(self) -> &'static str {
        match self {
            Self::Networks => NETWORKS,
            Self::Tasks => TASKS,
            Self::Hosts => HOSTS,
            Self::Keys(known) => known.id,
        }
    }

    /// Nothing if a newer version has saved something that this one does not know.
    pub fn find(id: &str) -> Option<Self> {
        match id {
            NETWORKS => Some(Self::Networks),
            TASKS => Some(Self::Tasks),
            HOSTS => Some(Self::Hosts),
            _ => KNOWN_KEYS.iter().find(|known| known.id == id).map(Self::Keys),
        }
    }

    /// Where Windows keeps it, for a message about it.
    pub fn place(self, hosts: &Path) -> String {
        match self {
            Self::Networks => "Wi-Fi".to_owned(),
            Self::Tasks => "Task Scheduler".to_owned(),
            Self::Hosts => hosts.to_string_lossy().into_owned(),
            Self::Keys(known) => format!(r"HKEY_CURRENT_USER\{}", known.keys[0]),
        }
    }

    /// Why the user has to bring it back without this program. A task starts other programs, and a stranger could have
    /// changed the copy. The file `hosts` belongs to the administrator.
    pub fn needs_user(self) -> Option<Message> {
        match self {
            Self::Tasks => Some(Message::TasksByHand),
            Self::Hosts => Some(Message::HostsByHand),
            Self::Networks | Self::Keys(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_is_found_by_its_id() {
        let known = KNOWN_KEYS.iter().map(Part::Keys);
        for part in [Part::Networks, Part::Tasks, Part::Hosts].into_iter().chain(known) {
            assert_eq!(Part::find(part.id()), Some(part));
        }
        assert_eq!(Part::find("hologram"), None);
    }
}
