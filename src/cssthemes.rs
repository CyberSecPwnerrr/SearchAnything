use crate::plugins::ThemeDef;
use std::path::PathBuf;

pub fn theme_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.join("themes"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        dirs.push(cwd.join("themes"));
    }
    dirs.push(crate::settings::config_dir().join("themes"));
    dirs
}

pub fn primary_dir() -> PathBuf {
    let dirs = theme_dirs();
    let dir = dirs.iter().find(|d| d.exists()).cloned().unwrap_or_else(|| dirs[0].clone());
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn strip_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        match rest[start + 2..].find("*/") {
            Some(end) => rest = &rest[start + 2 + end + 2..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

fn color(value: &str) -> Option<String> {
    let v = value.trim().trim_matches('"').trim_matches('\'').trim();
    if let Some(hex) = v.strip_prefix('#') {
        return match hex.len() {
            6 if hex.chars().all(|c| c.is_ascii_hexdigit()) => Some(format!("#{hex}")),
            3 if hex.chars().all(|c| c.is_ascii_hexdigit()) => {
                let expanded: String = hex.chars().flat_map(|c| [c, c]).collect();
                Some(format!("#{expanded}"))
            }
            _ => None,
        };
    }
    let lower = v.to_lowercase();
    let inner = lower.strip_prefix("rgba(").or_else(|| lower.strip_prefix("rgb("))?.strip_suffix(')')?;
    let parts: Vec<u8> = inner.split(',').take(3).filter_map(|p| p.trim().parse::<u8>().ok()).collect();
    if parts.len() == 3 {
        Some(format!("#{:02x}{:02x}{:02x}", parts[0], parts[1], parts[2]))
    } else {
        None
    }
}

fn build(header: &str, body: &str) -> Result<ThemeDef, String> {
    let mut def = ThemeDef { name: header.trim().trim_matches('"').trim_matches('\'').trim().to_string(), ..Default::default() };
    for declaration in body.split(';') {
        let Some((key, value)) = declaration.split_once(':') else { continue };
        let key = key.trim().trim_start_matches("--").to_lowercase();
        let value = value.trim();
        if key.is_empty() || value.is_empty() {
            continue;
        }
        if key == "name" {
            def.name = value.trim_matches('"').trim_matches('\'').to_string();
            continue;
        }
        if matches!(key.as_str(), "mode" | "scheme" | "color-scheme") {
            def.dark = Some(!value.eq_ignore_ascii_case("light"));
            continue;
        }
        let slot = match key.as_str() {
            "bg" | "background" => &mut def.bg,
            "panel" | "surface" | "card" => &mut def.panel,
            "elevated" | "surface-2" => &mut def.elevated,
            "hover" => &mut def.hover,
            "border" | "outline" => &mut def.border,
            "accent" | "primary" => &mut def.accent,
            "accent2" | "accent-2" | "secondary" => &mut def.accent2,
            "text" | "foreground" | "fg" => &mut def.text,
            "sub" | "muted" => &mut def.sub,
            _ => continue,
        };
        match color(value) {
            Some(hex) => *slot = hex,
            None => return Err(format!("'{}': invalid color for {key}", def.name)),
        }
    }
    if def.name.is_empty() {
        return Err("theme without a name".into());
    }
    if def.bg.is_empty() || def.accent.is_empty() {
        return Err(format!("'{}': needs at least background and accent", def.name));
    }
    Ok(def)
}

pub fn parse(source: &str) -> Vec<Result<ThemeDef, String>> {
    let clean = strip_comments(source);
    let mut out = Vec::new();
    let mut rest = clean.as_str();
    while let Some(at) = rest.find("@theme") {
        let after = &rest[at + 6..];
        let Some(open) = after.find('{') else {
            out.push(Err("missing '{' after @theme".into()));
            break;
        };
        let Some(close) = after[open..].find('}') else {
            out.push(Err(format!("missing '}}' in theme '{}'", after[..open].trim())));
            break;
        };
        out.push(build(&after[..open], &after[open + 1..open + close]));
        rest = &after[open + close + 1..];
    }
    out
}

pub fn load_all() -> (Vec<ThemeDef>, Vec<String>) {
    let mut defs: Vec<ThemeDef> = Vec::new();
    let mut errors = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for dir in theme_dirs() {
        let Ok(canonical) = dir.canonicalize() else { continue };
        if !seen.insert(canonical) {
            continue;
        }
        let Ok(read) = std::fs::read_dir(&dir) else { continue };
        let mut files: Vec<PathBuf> = read
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().map(|e| e.eq_ignore_ascii_case("css")).unwrap_or(false))
            .collect();
        files.sort();
        for file in files {
            let label = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            match std::fs::read_to_string(&file) {
                Ok(text) => {
                    for result in parse(&text) {
                        match result {
                            Ok(def) => {
                                if !defs.iter().any(|d| d.name == def.name) {
                                    defs.push(def);
                                }
                            }
                            Err(e) => errors.push(format!("{label}: {e}")),
                        }
                    }
                }
                Err(e) => errors.push(format!("{label}: {e}")),
            }
        }
    }
    (defs, errors)
}
