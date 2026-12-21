use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;

const SETTINGS_FILE_NAME: &str = "settings.json";
const DEFAULT_SHORTCUTS_DIR: &str = "menu_data";

#[derive(Debug)]
pub(crate) enum SettingsError {
    Io(io::Error),
    Serde(serde_json::Error),
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "settings I/O error: {e}"),
            Self::Serde(e) => write!(f, "settings JSON error: {e}"),
        }
    }
}

impl From<io::Error> for SettingsError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for SettingsError {
    fn from(value: serde_json::Error) -> Self {
        Self::Serde(value)
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct AppSettings {
    #[serde(default)]
    pub(crate) shortcuts_root_path: PathBuf,
    #[serde(default)]
    pub(crate) show_shortcut_icons: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            shortcuts_root_path: PathBuf::from(DEFAULT_SHORTCUTS_DIR),
            show_shortcut_icons: false,
        }
    }
}

impl AppSettings {
    pub(crate) fn load_or_default() -> Self {
        Self::load().unwrap_or_else(|_| {
            let settings = Self::default();
            let _ = settings.save();
            settings
        })
    }

    pub(crate) fn load() -> Result<Self, SettingsError> {
        let content = fs::read_to_string(SETTINGS_FILE_NAME)?;
        Ok(serde_json::from_str(&content)?)
    }

    pub(crate) fn save(&self) -> Result<(), SettingsError> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(SETTINGS_FILE_NAME, json)?;
        Ok(())
    }
}

// fn get_settings_path() -> PathBuf {
//     std::env::current_exe()
//         .ok()
//         .and_then(|p| p.parent().map(|dir| dir.join("settings.json")))
//         .unwrap_or_else(|| PathBuf::from("settings.json"))
// }
