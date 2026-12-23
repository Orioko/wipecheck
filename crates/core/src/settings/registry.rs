use std::borrow::Cow;
use std::io::{self, ErrorKind};
use std::path::PathBuf;

use winreg::enums::*;
use winreg::{RegKey, RegValue};

use super::known::KnownKeys;
use super::reg_file::{Key, Value};

/// Windows allows 512 of them.
const DEEPEST: usize = 512;
/// By the numbers that Windows has for them.
const KINDS: [RegType; 12] = [
    REG_NONE,
    REG_SZ,
    REG_EXPAND_SZ,
    REG_BINARY,
    REG_DWORD,
    REG_DWORD_BIG_ENDIAN,
    REG_LINK,
    REG_MULTI_SZ,
    REG_RESOURCE_LIST,
    REG_FULL_RESOURCE_DESCRIPTOR,
    REG_RESOURCE_REQUIREMENTS_LIST,
    REG_QWORD,
];

/// The settings of the user in the registry.
#[derive(Clone, Debug)]
pub enum Registry {
    User,
    /// A file with keys of its own, for tests and demos.
    Hive(PathBuf),
}

fn or_nothing<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        result => result.map(Some),
    }
}

fn to_value(name: String, RegValue { bytes, vtype }: RegValue) -> Value {
    let kind = KINDS.iter().position(|kind| *kind == vtype).unwrap_or(0) as u32;
    Value { name, kind, bytes: bytes.into_owned() }
}

fn read_keys(root: &RegKey, path: &str, known: &KnownKeys, depth: usize, keys: &mut Vec<Key>) -> io::Result<()> {
    let Some(key) = or_nothing(root.open_subkey_with_flags(path, KEY_READ))? else { return Ok(()) };
    let is_kept = |name: &str| known.has(&format!(r"{path}\{name}"));
    let values = key.enum_values().collect::<io::Result<Vec<_>>>()?;
    let mut values: Vec<_> =
        values.into_iter().filter(|(name, _)| is_kept(name)).map(|(name, value)| to_value(name, value)).collect();
    values.sort_by_cached_key(|value| value.name.to_lowercase());
    if !values.is_empty() {
        keys.push(Key { path: path.to_owned(), values });
    }
    let mut names = key.enum_keys().collect::<io::Result<Vec<_>>>()?;
    names.retain(|name| is_kept(name));
    names.sort_by_cached_key(|name| name.to_lowercase());
    if depth < DEEPEST {
        for name in names {
            read_keys(root, &format!(r"{path}\{name}"), known, depth + 1, keys)?;
        }
    }
    Ok(())
}

impl Registry {
    pub fn open(&self) -> io::Result<RegKey> {
        match self {
            Self::User => Ok(RegKey::predef(HKEY_CURRENT_USER)),
            Self::Hive(file) => RegKey::load_app_key(file, false),
        }
    }

    /// Always in the same order, so two copies of the same settings are the same.
    pub fn read(&self, known: &KnownKeys) -> io::Result<Vec<Key>> {
        let root = self.open()?;
        let mut keys = Vec::new();
        for path in known.keys {
            read_keys(&root, path, known, 0, &mut keys)?;
        }
        Ok(keys)
    }
}

pub fn read_value(root: &RegKey, path: &str, name: &str) -> io::Result<Option<Value>> {
    let Some(key) = or_nothing(root.open_subkey_with_flags(path, KEY_READ))? else { return Ok(None) };
    Ok(or_nothing(key.get_raw_value(name))?.map(|value| to_value(name.to_owned(), value)))
}

/// Counts only if the registry gives back the same.
pub fn write_value(root: &RegKey, path: &str, value: &Value) -> io::Result<()> {
    let vtype = KINDS.get(value.kind as usize).cloned().ok_or(ErrorKind::InvalidData)?;
    let (key, _) = root.create_subkey(path)?;
    key.set_raw_value(&value.name, &RegValue { bytes: Cow::Borrowed(&value.bytes), vtype })?;
    let is_there = read_value(root, path, &value.name)?.as_ref() == Some(value);
    if is_there { Ok(()) } else { Err(ErrorKind::InvalidData.into()) }
}
