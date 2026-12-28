use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;

pub(crate) const SETTINGS_FILE_NAME: &str = "settings.toml";
static DEFAULT_SHORTCUTS_DIRS: [&str; 2] = ["shortcuts", "c:\\Users\\Public\\Desktop"];

#[derive(Debug)]
pub(crate) enum SettingsError {
    Io(io::Error),
    Serde(toml::de::Error),
    Serialize(toml::ser::Error),
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "settings I/O error: {e}"),
            Self::Serde(e) => write!(f, "settings TOML error: {e}"),
            Self::Serialize(e) => write!(f, "settings TOML error: {e}"),
        }
    }
}

impl From<io::Error> for SettingsError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<toml::de::Error> for SettingsError {
    fn from(value: toml::de::Error) -> Self {
        Self::Serde(value)
    }
}

impl From<toml::ser::Error> for SettingsError {
    fn from(value: toml::ser::Error) -> Self {
        Self::Serialize(value)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub(crate) struct AppSettings {
    pub(crate) shortcuts_root_paths: Vec<PathBuf>,
    pub(crate) show_icons: bool,
    pub(crate) show_empty_folders: bool,
    pub(crate) tray_left_click_action: Option<TrayClickAction>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            shortcuts_root_paths: DEFAULT_SHORTCUTS_DIRS.iter().map(PathBuf::from).collect(),
            show_icons: false,
            show_empty_folders: false,
            tray_left_click_action: Some(TrayClickAction::ShowMenu),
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
        Ok(toml::from_str(&content)?)
    }

    pub(crate) fn save(&self) -> Result<(), SettingsError> {
        let toml = toml::to_string_pretty(self)?;
        fs::write(SETTINGS_FILE_NAME, toml)?;
        Ok(())
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub(crate) enum TrayClickAction {
    ShowMenu,
    EditSettings,
    ExploreFolder,
}
