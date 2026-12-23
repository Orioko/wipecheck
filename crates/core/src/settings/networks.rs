use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;

use windows_sys::Win32::Foundation::{ERROR_MOD_NOT_FOUND, ERROR_NOT_FOUND, ERROR_SERVICE_NOT_ACTIVE};
use windows_sys::core::GUID;

use super::document::{Document, ReadSettings};
use super::source::{Change, Keep, PutSettings};
use super::wlan::Wlan;
use crate::backup::to_file_name;
use crate::files::probe::list_files;
use crate::message::Message;

/// Where the Wi-Fi networks are.
#[derive(Clone, Debug)]
pub enum Networks {
    Windows,
    /// One file for every network, for tests and demos.
    Folder(PathBuf),
}

enum Store {
    Adapters(Wlan, Vec<GUID>),
    Folder(PathBuf),
}

/// Windows without the service, without the library or without an adapter.
fn has_no_wifi(error: &io::Error) -> bool {
    let code = error.raw_os_error().map(i32::cast_unsigned);
    matches!(code, Some(ERROR_SERVICE_NOT_ACTIVE | ERROR_MOD_NOT_FOUND))
}

fn is_unknown(error: &io::Error) -> bool {
    error.kind() == ErrorKind::NotFound || error.raw_os_error().map(i32::cast_unsigned) == Some(ERROR_NOT_FOUND)
}

/// The name stands in the settings themselves, because a file cannot have every name.
fn find_name(settings: &str) -> Option<String> {
    let (_, rest) = settings.split_once("<name>")?;
    let (name, _) = rest.split_once("</name>")?;
    let characters = [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&apos;", "'"), ("&amp;", "&")];
    Some(characters.iter().fold(name.to_owned(), |name, (code, character)| name.replace(code, character)))
}

/// Without the right to see a password, Windows gives it in a form that only this Windows can read.
fn is_readable_elsewhere(settings: &str) -> bool {
    !settings.contains("<protected>true</protected>")
}

impl Store {
    fn names(&self) -> io::Result<Vec<String>> {
        let mut names = match self {
            Self::Adapters(wlan, adapters) => {
                let lists = adapters.iter().map(|adapter| wlan.names(adapter)).collect::<io::Result<Vec<_>>>()?;
                lists.concat()
            }
            Self::Folder(folder) => {
                let read = |file: PathBuf| find_name(&fs::read_to_string(file).ok()?);
                list_files(folder).into_iter().filter_map(read).collect()
            }
        };
        names.sort();
        names.dedup();
        Ok(names)
    }

    fn read(&self, name: &str) -> io::Result<Option<String>> {
        let settings = match self {
            Self::Adapters(wlan, adapters) => {
                let attempts = adapters.iter().map(|adapter| wlan.read(adapter, name));
                attempts.reduce(Result::or).unwrap_or(Err(ErrorKind::NotFound.into()))
            }
            Self::Folder(folder) => fs::read_to_string(folder.join(format!("{}.xml", to_file_name(name)))),
        };
        match settings {
            Err(error) if is_unknown(&error) => Ok(None),
            settings => settings.map(Some),
        }
    }

    fn add(&self, name: &str, settings: &str, replaces: bool) -> io::Result<()> {
        match self {
            Self::Adapters(wlan, adapters) => {
                adapters.iter().try_for_each(|adapter| wlan.add(adapter, settings, replaces))
            }
            Self::Folder(folder) => {
                fs::create_dir_all(folder)?;
                fs::write(folder.join(format!("{}.xml", to_file_name(name))), settings)
            }
        }
    }

    fn put(&self, document: &Document, keep: Option<Keep>) -> io::Result<Change> {
        let settings = String::from_utf8(document.content.clone()).map_err(|_| ErrorKind::InvalidData)?;
        let name = find_name(&settings).ok_or(ErrorKind::InvalidData)?;
        let known = self.read(&name)?;
        if known.as_ref() == Some(&settings) {
            return Ok(Change::Done);
        }
        if let Some(known) = &known {
            let Some(keep) = keep else { return Ok(Change::Differs(name)) };
            keep(&Document { name: document.name.clone(), content: known.clone().into_bytes() })?;
        }
        self.add(&name, &settings, known.is_some())?;
        Ok(Change::Done)
    }
}

impl Networks {
    /// Nothing if this PC has no Wi-Fi.
    fn open(&self) -> io::Result<Option<Store>> {
        let open = || {
            let wlan = Wlan::open()?;
            let adapters = wlan.adapters()?;
            Ok((!adapters.is_empty()).then_some(Store::Adapters(wlan, adapters)))
        };
        match self {
            Self::Folder(folder) => Ok(Some(Store::Folder(folder.clone()))),
            Self::Windows => match open() {
                Err(error) if has_no_wifi(&error) => Ok(None),
                store => store,
            },
        }
    }

    /// Without reading the passwords.
    pub fn count(&self) -> io::Result<usize> {
        self.open()?.map_or(Ok(0), |store| Ok(store.names()?.len()))
    }

    pub fn read(&self) -> io::Result<ReadSettings> {
        let mut networks = ReadSettings::default();
        let Some(store) = self.open()? else { return Ok(networks) };
        for name in store.names()? {
            let settings = store.read(&name).and_then(|settings| {
                let settings = settings.ok_or(ErrorKind::NotFound)?;
                if is_readable_elsewhere(&settings) { Ok(settings) } else { Err(ErrorKind::PermissionDenied.into()) }
            });
            networks.add(&name, settings.map(String::into_bytes));
        }
        Ok(networks)
    }

    /// Networks that Windows knows already stay as they are, unless `keep` takes their settings.
    pub fn put(&self, documents: &[Document], keep: Option<Keep>) -> PutSettings {
        let store = self.open().and_then(|store| store.ok_or_else(|| io::Error::other(Message::NoWifi)));
        let put = |document: &Document| match &store {
            Ok(store) => store.put(document, keep),
            Err(error) => Err(io::Error::other(Message::from(error))),
        };
        documents.iter().map(|document| (document.name.clone(), put(document))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_of_a_network_stands_in_its_settings() {
        assert_eq!(find_name("<WLANProfile><name>A &amp; B &lt;3</name>").unwrap(), "A & B <3");
        assert_eq!(find_name("<WLANProfile>"), None);
    }

    #[test]
    fn a_password_that_only_this_windows_can_read_is_not_saved() {
        let folder = tempfile::tempdir().unwrap();
        for (name, is_protected) in [("Home", false), ("Office", true)] {
            let settings = format!("<name>{name}</name><protected>{is_protected}</protected>");
            fs::write(folder.path().join(format!("{name}.xml")), settings).unwrap();
        }
        let networks = Networks::Folder(folder.path().to_owned()).read().unwrap();
        assert_eq!((networks.documents.len(), networks.failed.len()), (1, 1));
        assert_eq!(networks.failed[0].path, "Office");
    }

    #[test]
    fn windows_answers_also_without_wifi() {
        assert!(Networks::Windows.count().is_ok());
    }
}
