use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{PathBuf};

#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct AppSettings {
    pub(crate) shortcuts_root_path: String,
    pub(crate) show_shortcut_icons: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            shortcuts_root_path: r"menu_data".to_string(),
            show_shortcut_icons: false,
        }
    }
}

fn get_settings_path() -> PathBuf {
    PathBuf::from("settings.json")
}

pub(crate) fn load_settings() -> AppSettings {
    let path = get_settings_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(parsed) = serde_json::from_str::<AppSettings>(&content) {
            return parsed;
        }
    }
    let default_settings = AppSettings::default();
    if let Ok(json) = serde_json::to_string_pretty(&default_settings) {
        let _ = fs::write(&path, json);
    }
    default_settings
}
