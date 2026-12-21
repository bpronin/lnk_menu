use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const SETTINGS_PATH: &str = "settings.json";

#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct AppSettings {
    pub(crate) shortcuts_root_path: String,
    pub(crate) show_shortcut_icons: bool,
}

impl AppSettings {
    pub(crate) fn load() -> Self {
        let path = PathBuf::from(SETTINGS_PATH);
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(parsed) = serde_json::from_str::<AppSettings>(&content) {
                return parsed;
            }
        }

        let me = Self::default();
        if let Ok(json) = serde_json::to_string_pretty(&me) {
            let _ = fs::write(&path, json);
        }
        me
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            shortcuts_root_path: r"menu_data".to_string(),
            show_shortcut_icons: false,
        }
    }
}
