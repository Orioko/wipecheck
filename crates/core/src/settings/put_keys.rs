use std::io::{self, ErrorKind};
use std::path::Path;

use winreg::RegKey;

use super::document::Document;
use super::known::KnownKeys;
use super::reg_file::{Key, TEXT, TEXT_WITH_VARIABLES, Value, read_reg, to_bytes, to_text, write_reg};
use super::registry::{Registry, read_value, write_value};
use super::source::{Change, Homes, Keep, PutSettings};
use super::variables::{add_folders, move_home, tell_programs};

/// A value of the copy next to the one that this PC has.
struct Pair {
    path: String,
    wanted: Value,
    there: Option<Value>,
    /// Nothing of what is there gets lost, so nobody has to be asked.
    only_grows: bool,
}

impl Pair {
    fn name(&self, known: &KnownKeys) -> String {
        let folder = known.inside(&self.path).unwrap_or_default();
        Path::new(folder).join(&self.wanted.name).to_string_lossy().into_owned()
    }

    fn is_same(&self) -> bool {
        self.there.as_ref() == Some(&self.wanted)
    }
}

fn is_text(value: &Value) -> bool {
    matches!(value.kind, TEXT | TEXT_WITH_VARIABLES)
}

/// Variables name folders of the user, and those can have another place now. The list of folders with programs grows
/// instead of being replaced.
fn adapt(value: Value, there: Option<&Value>, homes: &Homes) -> (Value, bool) {
    let Some(text) = to_text(&value.bytes).filter(|_| is_text(&value)) else { return (value, false) };
    let text = move_home(&text, homes);
    let known = there.filter(|there| is_text(there)).and_then(|there| to_text(&there.bytes));
    match known {
        Some(known) if value.name.eq_ignore_ascii_case("Path") => {
            let folders = add_folders(&known, &text);
            let kind =
                if folders == known { there.map_or(value.kind, |there| there.kind) } else { TEXT_WITH_VARIABLES };
            let name = there.map_or(value.name, |there| there.name.clone());
            (Value { name, kind, bytes: to_bytes(&folders) }, true)
        }
        _ => (Value { bytes: to_bytes(&text), ..value }, false),
    }
}

fn compare(root: &RegKey, known: &KnownKeys, keys: Vec<Key>, homes: &Homes) -> io::Result<Vec<Pair>> {
    let mut pairs = Vec::new();
    for Key { path, values } in keys.into_iter().filter(|key| known.has(&key.path)) {
        for value in values.into_iter().filter(|value| known.has(&format!(r"{path}\{}", value.name))) {
            let there = read_value(root, &path, &value.name)?;
            let (wanted, only_grows) =
                if known.is_variables() { adapt(value, there.as_ref(), homes) } else { (value, false) };
            pairs.push(Pair { path: path.clone(), wanted, there, only_grows });
        }
    }
    Ok(pairs)
}

fn save_replaced(pairs: &[&Pair], name: &str, keep: Keep) -> io::Result<()> {
    let to_key = |pair: &&Pair| Some(Key { path: pair.path.clone(), values: vec![pair.there.clone()?] });
    let keys: Vec<_> = pairs.iter().filter_map(to_key).collect();
    if keys.is_empty() { Ok(()) } else { keep(&Document { name: name.to_owned(), content: write_reg(&keys) }) }
}

fn put_document(
    root: &RegKey,
    known: &KnownKeys,
    document: &Document,
    homes: &Homes,
    keep: Option<Keep>,
) -> io::Result<PutSettings> {
    let keys = read_reg(&document.content).ok_or(ErrorKind::InvalidData)?;
    let pairs = compare(root, known, keys, homes)?;
    let changes: Vec<_> = pairs.iter().filter(|pair| !pair.is_same()).collect();
    if let Some(keep) = keep {
        save_replaced(&changes, &document.name, keep)?;
    }
    let put = |pair: &&Pair| {
        let name = pair.name(known);
        let change = if keep.is_none() && pair.there.is_some() && !pair.only_grows {
            Ok(Change::Differs(name.clone()))
        } else {
            write_value(root, &pair.path, &pair.wanted).map(|()| Change::Done)
        };
        (name, change)
    };
    Ok(changes.iter().map(put).collect())
}

pub fn put_keys(
    registry: &Registry,
    known: &KnownKeys,
    documents: &[Document],
    homes: &Homes,
    keep: Option<Keep>,
) -> PutSettings {
    let mut outcome = PutSettings::default();
    for document in documents {
        match registry.open().and_then(|root| put_document(&root, known, document, homes, keep)) {
            Ok(put) => outcome.join(put),
            Err(error) => outcome.join([(document.name.clone(), Err(error))].into_iter().collect()),
        }
    }
    if known.is_variables() && matches!(registry, Registry::User) {
        tell_programs();
    }
    outcome
}
