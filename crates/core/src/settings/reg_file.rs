//! The format of `regedit`, so that a double click brings the settings back on a PC without this program.

use std::fmt::Write;

const HEADER: &str = "Windows Registry Editor Version 5.00";
const ROOT: &str = r"HKEY_CURRENT_USER\";
const BYTE_ORDER_MARK: [u8; 2] = [0xff, 0xfe];
/// `regedit` breaks long lines too.
const BYTES_IN_LINE: usize = 25;

pub const TEXT: u32 = 1;
pub const TEXT_WITH_VARIABLES: u32 = 2;
const BINARY: u32 = 3;
const NUMBER: u32 = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    /// Empty for the value that a key has itself.
    pub name: String,
    /// The number that Windows has for the type.
    pub kind: u32,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    /// Without the name of the root, which is always that of the user.
    pub path: String,
    pub values: Vec<Value>,
}

pub fn to_bytes(text: &str) -> Vec<u8> {
    text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

fn from_utf16(bytes: &[u8]) -> Option<String> {
    let units: Vec<_> = bytes.as_chunks().0.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
    String::from_utf16(&units).ok()
}

/// Nothing if other bytes than those of the text would get lost.
pub fn to_text(bytes: &[u8]) -> Option<String> {
    let mut text = from_utf16(bytes)?;
    text.pop().filter(|last| *last == '\0')?;
    (to_bytes(&text) == bytes).then_some(text)
}

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', r"\\").replace('"', "\\\""))
}

/// The text up to the closing quote and what follows it.
fn unquote(line: &str) -> Option<(String, &str)> {
    let rest = line.strip_prefix('"')?;
    let mut text = String::new();
    let mut characters = rest.char_indices();
    while let Some((index, character)) = characters.next() {
        match character {
            '"' => return Some((text, &rest[index + 1..])),
            '\\' => text.push(characters.next()?.1),
            _ => text.push(character),
        }
    }
    None
}

fn write_bytes(bytes: &[u8]) -> String {
    let to_line = |part: &[u8]| part.iter().map(|byte| format!("{byte:02x}")).collect::<Vec<_>>().join(",");
    bytes.chunks(BYTES_IN_LINE).map(to_line).collect::<Vec<_>>().join(",\\\r\n  ")
}

fn write_content(Value { kind, bytes, .. }: &Value) -> String {
    let text = to_text(bytes).filter(|text| *kind == TEXT && !text.contains(char::is_control));
    match (text, <[u8; 4]>::try_from(bytes.as_slice())) {
        (Some(text), _) => quote(&text),
        (None, Ok(number)) if *kind == NUMBER => format!("dword:{:08x}", u32::from_le_bytes(number)),
        _ if *kind == BINARY => format!("hex:{}", write_bytes(bytes)),
        _ => format!("hex({kind:x}):{}", write_bytes(bytes)),
    }
}

pub fn write_reg(keys: &[Key]) -> Vec<u8> {
    let mut text = format!("{HEADER}\r\n");
    for Key { path, values } in keys {
        let _ = write!(text, "\r\n[{ROOT}{path}]\r\n");
        for value in values {
            let name = if value.name.is_empty() { "@".to_owned() } else { quote(&value.name) };
            let _ = write!(text, "{name}={}\r\n", write_content(value));
        }
    }
    BYTE_ORDER_MARK.into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect()
}

fn read_bytes(list: &str) -> Option<Vec<u8>> {
    let parts = list.split(',').map(str::trim).filter(|part| !part.is_empty());
    parts.map(|part| u8::from_str_radix(part, 16).ok()).collect()
}

fn read_content(name: String, content: &str) -> Option<Value> {
    if content.starts_with('"') {
        return Some(Value { name, kind: TEXT, bytes: to_bytes(&unquote(content)?.0) });
    }
    if let Some(number) = content.strip_prefix("dword:") {
        let number = u32::from_str_radix(number.trim(), 16).ok()?;
        return Some(Value { name, kind: NUMBER, bytes: number.to_le_bytes().into() });
    }
    let (kind, list) = content.strip_prefix("hex")?.split_once(':')?;
    let number = kind.strip_prefix('(').and_then(|kind| kind.strip_suffix(')'));
    let kind = number.map_or(Some(BINARY), |number| u32::from_str_radix(number, 16).ok())?;
    Some(Value { name, kind, bytes: read_bytes(list)? })
}

fn read_value(line: &str) -> Option<Value> {
    if let Some(content) = line.strip_prefix("@=") {
        return read_content(String::new(), content);
    }
    let (name, rest) = unquote(line)?;
    read_content(name, rest.strip_prefix('=')?)
}

/// Keys of the user and their values. Lines that ask to delete something are left out, as everything else that this
/// program does not write.
pub fn read_reg(content: &[u8]) -> Option<Vec<Key>> {
    let text = match content.strip_prefix(&BYTE_ORDER_MARK) {
        Some(content) => from_utf16(content)?,
        None => String::from_utf8(content.to_owned()).ok()?,
    };
    let text = text.replace("\\\r\n", "").replace("\\\n", "");
    let mut lines = text.lines();
    lines.next().filter(|line| line.trim() == HEADER)?;
    let mut keys: Vec<Option<Key>> = Vec::new();
    for line in lines {
        if let Some(name) = line.strip_prefix('[').and_then(|line| line.trim_end().strip_suffix(']')) {
            keys.push(name.strip_prefix(ROOT).map(|path| Key { path: path.to_owned(), values: Vec::new() }));
        } else if let Some(Some(key)) = keys.last_mut() {
            key.values.extend(read_value(line));
        }
    }
    Some(keys.into_iter().flatten().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(name: &str, kind: u32, bytes: impl Into<Vec<u8>>) -> Value {
        Value { name: name.into(), kind, bytes: bytes.into() }
    }

    #[test]
    fn every_kind_of_value_comes_back_as_it_was() {
        let keys = vec![
            Key {
                path: r"Software\SimonTatham\PuTTY\Sessions\my%20[server]".into(),
                values: vec![
                    value("", TEXT, to_bytes("itself")),
                    value(r#"a "quoted" \ name"#, TEXT, to_bytes(r#"C:\folder\"x""#)),
                    value("Сервер = 🔑", TEXT, to_bytes("пароль")),
                    value("empty", TEXT, to_bytes("")),
                    value("no end", TEXT, vec![65, 0]),
                    value("nothing", TEXT, vec![]),
                    value("lines", TEXT, to_bytes("one\r\ntwo\\")),
                    value("expand", TEXT_WITH_VARIABLES, to_bytes(r"%USERPROFILE%\bin")),
                ],
            },
            Key {
                path: "Network".into(),
                values: vec![
                    value("binary", BINARY, (0..=255).collect::<Vec<u8>>()),
                    value("number", NUMBER, 0xdead_beef_u32.to_le_bytes()),
                    value("short number", NUMBER, vec![1]),
                    value("many", 7, to_bytes("a\0b\0")),
                    value("large", 11, u64::MAX.to_le_bytes()),
                ],
            },
        ];
        assert_eq!(read_reg(&write_reg(&keys)).unwrap(), keys);
    }

    #[test]
    fn only_settings_of_the_user_are_read() {
        let read = |text: &str| read_reg(format!("{HEADER}\n{text}").as_bytes());
        assert_eq!(read("[HKEY_LOCAL_MACHINE\\Software]\n\"a\"=\"b\"\n[-HKEY_CURRENT_USER\\Network]\n"), Some(vec![]));
        let keys = read("[HKEY_CURRENT_USER\\A]\n\"a\"=-\n\"b\"=\"c\"\n\"broken\n\"d\"=dword:zz").unwrap();
        assert_eq!(keys[0].values, [value("b", TEXT, to_bytes("c"))]);
        assert_eq!(read_reg(b"REGEDIT4"), None);
    }
}
