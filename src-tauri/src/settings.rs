use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use tauri::{AppHandle, State, Theme, WebviewWindow};
use wipecheck_core::Message;

use crate::state::AppState;
use crate::system::settings_folder;

const FILE_NAME: &str = "settings.json";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeChoice {
    pub fn to_window_theme(self) -> Option<Theme> {
        match self {
            Self::System => None,
            Self::Light => Some(Theme::Light),
            Self::Dark => Some(Theme::Dark),
        }
    }
}

/// What an item was like when the user said that it is not needed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeftOut {
    pub reason: String,
    pub counts: Vec<u64>,
    pub bytes: u64,
    pub changed_at: Option<String>,
}

/// One decision that is damaged or from a newer version must not take all other settings along.
fn readable<'de, D: Deserializer<'de>>(deserializer: D) -> Result<BTreeMap<String, LeftOut>, D::Error> {
    let entries = BTreeMap::<String, Value>::deserialize(deserializer)?;
    let read = |(id, value)| Some((id, serde_json::from_value(value).ok()?));
    Ok(entries.into_iter().filter_map(read).collect())
}

/// `None` means that Wipecheck decides: the language of Windows, the drive with the most free space.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub language: Option<String>,
    pub theme: ThemeChoice,
    pub skipped_folders: Vec<PathBuf>,
    pub hide_names: bool,
    pub destination: Option<String>,
    /// By the id of the item.
    #[serde(deserialize_with = "readable")]
    pub not_needed: BTreeMap<String, LeftOut>,
}

/// A missing or damaged file must not stop the app, so it counts as default settings.
fn read_from(folder: &Path) -> Settings {
    let content = fs::read_to_string(folder.join(FILE_NAME)).unwrap_or_default();
    serde_json::from_str(&content).unwrap_or_default()
}

fn write_to(folder: &Path, settings: &Settings) -> io::Result<()> {
    let json = serde_json::to_vec_pretty(settings)?;
    let draft = folder.join("settings.tmp");
    fs::create_dir_all(folder)?;
    fs::write(&draft, json)?;
    fs::rename(&draft, folder.join(FILE_NAME))
}

pub fn read_settings(app: &AppHandle) -> Settings {
    settings_folder(app).map(|folder| read_from(&folder)).unwrap_or_default()
}

#[tauri::command]
pub fn load_settings(state: State<AppState>) -> Settings {
    state.settings()
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    window: WebviewWindow,
    state: State<AppState>,
    settings: Settings,
) -> Result<(), Message> {
    window.set_theme(settings.theme.to_window_theme()).map_err(|error| error.to_string())?;
    state.set_settings(settings.clone());
    write_to(&settings_folder(&app)?, &settings)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let settings = Settings {
            language: Some("ru".to_owned()),
            theme: ThemeChoice::Dark,
            skipped_folders: vec![PathBuf::from(r"E:\")],
            hide_names: true,
            destination: Some(r"D:\copies".to_owned()),
            not_needed: BTreeMap::from([(
                "1f3a".to_owned(),
                LeftOut { reason: "files".to_owned(), counts: vec![3], bytes: 10, changed_at: None },
            )]),
        };
        write_to(&folder.path().join("new"), &settings).unwrap();
        assert_eq!(read_from(&folder.path().join("new")), settings);
    }

    #[test]
    fn missing_damaged_and_older_files_are_readable() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(read_from(folder.path()), Settings::default());
        fs::write(folder.path().join(FILE_NAME), "{ damaged").unwrap();
        assert_eq!(read_from(folder.path()), Settings::default());
        fs::write(folder.path().join(FILE_NAME), r#"{ "theme": "light", "fromTheFuture": 1 }"#).unwrap();
        assert_eq!(read_from(folder.path()), Settings { theme: ThemeChoice::Light, ..Settings::default() });
    }

    #[test]
    fn a_damaged_decision_does_not_reset_the_other_settings() {
        let folder = tempfile::tempdir().unwrap();
        let good = r#"{ "reason": "files", "counts": [3], "bytes": 10, "changedAt": null }"#;
        let content =
            format!(r#"{{ "hideNames": true, "notNeeded": {{ "a": {good}, "b": {{ "bytes": -1 }}, "c": 5 }} }}"#);
        fs::write(folder.path().join(FILE_NAME), content).unwrap();
        let settings = read_from(folder.path());
        assert!(settings.hide_names);
        assert_eq!(settings.not_needed.into_keys().collect::<Vec<_>>(), ["a"]);
    }
}
