use crate::settings;
use std::fs;

const FILES: &[(&str, &str)] = &[
    ("plugins/Example/plugin.toml", include_str!("../plugins/Example/plugin.toml")),
    ("plugins/AnythingCleaner/plugin.toml", include_str!("../plugins/AnythingCleaner/plugin.toml")),
    ("themes/Example.css", include_str!("../themes/Example.css")),
    ("themes/neon-pink.css", include_str!("../themes/neon-pink.css")),
    ("themes/hacker-terminal.css", include_str!("../themes/hacker-terminal.css")),
    ("themes/solar-gold.css", include_str!("../themes/solar-gold.css")),
];

pub fn seed_defaults() {
    let base = settings::config_dir();
    let marker = base.join(".seeded");
    let version = env!("CARGO_PKG_VERSION");
    if fs::read_to_string(&marker).map(|v| v.trim() == version).unwrap_or(false) {
        return;
    }
    for (relative, content) in FILES {
        let path = base.join(relative);
        if path.exists() {
            continue;
        }
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&path, content);
    }
    let _ = fs::write(marker, version);
}
