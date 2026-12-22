//! English wording for the terminal, folder names in copies and the manifest.

use std::fmt::{self, Display, Formatter};
use std::sync::LazyLock;

use serde_json::{Map, Value};

use super::Message;

static ENGLISH: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../../../locales/en.json")).unwrap_or_default());

fn group_digits(number: u64) -> String {
    let digits = number.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

fn show_argument(argument: &Value) -> String {
    match argument {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.as_u64().map(group_digits).unwrap_or_default(),
        Value::Array(parts) => parts.iter().map(show).collect::<Vec<_>>().join(", "),
        message => show(message),
    }
}

fn find_wording<'a>(key: &str, arguments: Option<&Map<String, Value>>) -> Option<&'a str> {
    let wording = &ENGLISH["messages"][key];
    let is_one = arguments.is_some_and(|arguments| arguments.get("count").and_then(Value::as_u64) == Some(1));
    wording.as_str().or_else(|| wording[if is_one { "one" } else { "other" }].as_str())
}

/// Reads the template once, so braces inside a name are never taken for a placeholder.
fn fill(template: &str, arguments: Option<&Map<String, Value>>) -> String {
    let mut parts = template.split('{');
    let mut filled = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let (name, rest) = part.split_once('}').unwrap_or((part, ""));
        filled.extend(arguments.and_then(|arguments| arguments.get(name)).map(show_argument));
        filled.push_str(rest);
    }
    filled
}

fn show(message: &Value) -> String {
    let key = message["key"].as_str().unwrap_or_default();
    let arguments = message["args"].as_object();
    find_wording(key, arguments).map_or_else(|| key.to_owned(), |template| fill(template, arguments))
}

impl Display for Message {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let message = serde_json::to_value(self).map_err(|_| fmt::Error)?;
        formatter.write_str(&show(&message))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use strum::VariantNames;

    use super::*;

    #[test]
    fn every_message_has_a_wording_and_nothing_is_left_over() {
        let worded: BTreeSet<_> = ENGLISH["messages"].as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(worded, Message::VARIANTS.iter().copied().collect());
    }

    #[test]
    fn counts_read_naturally() {
        assert_eq!(Message::Files { count: 1 }.to_string(), "1 file");
        assert_eq!(Message::Files { count: 97_006 }.to_string(), "97,006 files");
        assert_eq!(Message::Stashes { count: 1_000_000 }.to_string(), "1,000,000 stashes");
    }

    #[test]
    fn messages_can_hold_other_messages() {
        let state = Message::List { parts: vec![Message::OnlyCopy, Message::Stashes { count: 2 }] };
        let repo = Message::RepoInCloud { cloud: "OneDrive".to_owned(), state: Box::new(state) };
        assert_eq!(repo.to_string(), "In OneDrive. No online remote, this is the only copy, 2 stashes");
    }

    #[test]
    fn braces_in_names_stay_as_they_are() {
        let title = Message::IgnoredFilesOf { name: "{count} {name}".to_owned() };
        assert_eq!(title.to_string(), "{count} {name} (ignored files)");
    }

    #[test]
    fn long_lists_of_names_are_cut() {
        let names = ["a/", "b/", "c/", "d/", "e/"].map(str::to_owned);
        assert_eq!(Message::names(&names, 3).to_string(), "a/, b/, c/ and 2 more");
        assert_eq!(Message::names(&names, 5).to_string(), "a/, b/, c/, d/, e/");
    }
}
