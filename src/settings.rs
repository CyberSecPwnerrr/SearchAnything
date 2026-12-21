use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    pub disabled_plugins: Vec<String>,
    pub case: bool,
    pub path: bool,
    pub regex: bool,
    pub sort: String,
    pub close_to_tray: bool,
    pub animations: bool,
    pub excluded: Vec<String>,
    pub auto_update: bool,
    pub install_prompt_dismissed: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "Obsidian".into(),
            disabled_plugins: vec![],
            case: false,
            path: false,
            regex: false,
            sort: "relevance".into(),
            close_to_tray: false,
            animations: true,
            excluded: vec![],
            auto_update: true,
            install_prompt_dismissed: false,
        }
    }
}

pub fn config_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    let d = base.join("SearchAnything");
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn load() -> Settings {
    std::fs::read_to_string(config_dir().join("settings.toml"))
        .ok()
        .and_then(|s| toml::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(s: &Settings) {
    if let Ok(t) = toml::to_string_pretty(s) {
        let _ = std::fs::write(config_dir().join("settings.toml"), t);
    }
}
