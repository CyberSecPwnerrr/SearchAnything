
use serde::Deserialize;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct ActionDef {
    pub name: String,
    pub program: String,
    pub args: Vec<String>,
    pub url: String,
    pub applies_to: String,
    pub extensions: Vec<String>,
}

impl ActionDef {
    pub fn applies(&self, is_dir: bool, ext_lc: &str) -> bool {
        match self.applies_to.as_str() {
            "file" if is_dir => return false,
            "folder" if !is_dir => return false,
            _ => {}
        }
        self.extensions.is_empty() || self.extensions.iter().any(|e| e.trim_start_matches('.').eq_ignore_ascii_case(ext_lc))
    }
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct ProviderDef {
    pub name: String,
    pub keyword: String,
    pub url: String,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct FilterDef {
    pub name: String,
    pub query: String,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct ThemeDef {
    pub name: String,
    pub dark: Option<bool>,
    pub bg: String,
    pub panel: String,
    pub elevated: String,
    pub hover: String,
    pub border: String,
    pub accent: String,
    pub accent2: String,
    pub text: String,
    pub sub: String,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct CommandDef {
    pub program: String,
    pub args: Vec<String>,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct TaskDef {
    pub id: String,
    pub name: String,
    pub description: String,
    pub group: String,
    pub paths: Vec<String>,
    pub command: Vec<CommandDef>,
    pub admin: bool,
    pub min_build: u32,
    pub max_build: u32,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct PresetDef {
    pub name: String,
    pub tasks: Vec<String>,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct ToolDef {
    pub name: String,
    pub description: String,
    pub task: Vec<TaskDef>,
    pub preset: Vec<PresetDef>,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub action: Vec<ActionDef>,
    pub provider: Vec<ProviderDef>,
    pub filter: Vec<FilterDef>,
    pub theme: Vec<ThemeDef>,
    pub tool: Option<ToolDef>,
}

#[derive(Clone)]
pub struct Plugin {
    pub id: String,
    pub dir: PathBuf,
    pub manifest: Manifest,
}

pub fn plugin_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            v.push(d.join("plugins"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        v.push(cwd.join("plugins"));
    }
    v.push(crate::settings::config_dir().join("plugins"));
    v
}

pub fn primary_dir() -> PathBuf {
    let dirs = plugin_dirs();
    let d = dirs.iter().find(|d| d.exists()).cloned().unwrap_or_else(|| dirs[0].clone());
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn load_all() -> (Vec<Plugin>, Vec<String>) {
    let (mut plugins, mut errors) = (Vec::new(), Vec::new());
    let mut seen_dirs = BTreeSet::new();
    let mut seen_ids = BTreeSet::new();
    for base in plugin_dirs() {
        let Ok(canon) = base.canonicalize() else { continue };
        if !seen_dirs.insert(canon) {
            continue;
        }
        let Ok(rd) = std::fs::read_dir(&base) else { continue };
        let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        dirs.sort();
        for d in dirs {
            let file = d.join("plugin.toml");
            if !file.exists() {
                continue;
            }
            let id = d.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if !seen_ids.insert(id.clone()) {
                continue;
            }
            match std::fs::read_to_string(&file).map_err(|e| e.to_string()).and_then(|s| toml::from_str::<Manifest>(&s).map_err(|e| e.to_string())) {
                Ok(mut m) => {
                    if m.name.is_empty() {
                        m.name = id.clone();
                    }
                    plugins.push(Plugin { id, dir: d, manifest: m });
                }
                Err(e) => errors.push(format!("{}: {}", id, e.lines().next().unwrap_or("invalid manifest"))),
            }
        }
    }
    (plugins, errors)
}

pub fn expand(t: &str, path: &str) -> String {
    let p = Path::new(path);
    let dir = p.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let stem = p.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = p.extension().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    t.replace("{path}", path).replace("{dir}", &dir).replace("{name}", &name).replace("{stem}", &stem).replace("{ext}", &ext)
}

pub fn run_action(a: &ActionDef, path: &str) {
    if !a.url.is_empty() {
        let _ = open::that_detached(expand(&a.url, path));
        return;
    }
    if a.program.is_empty() {
        return;
    }
    let mut c = Command::new(expand(&a.program, path));
    c.args(a.args.iter().map(|x| expand(x, path)));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let _ = c.spawn();
}

pub fn run_provider(p: &ProviderDef, query: &str) {
    let _ = open::that_detached(p.url.replace("{query}", &urlencode(query)));
}

fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
