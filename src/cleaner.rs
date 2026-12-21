use crate::{
    plugins::{CommandDef, TaskDef},
    sysinfo::SysInfo,
};
use parking_lot::Mutex;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    thread,
    time::Instant,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Idle,
    Scanning,
    Cleaning,
    ScanDone,
    CleanDone,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Pending,
    Running,
    Done,
    Skipped,
    Failed,
}

#[derive(Clone, Debug)]
pub struct TaskState {
    pub status: Status,
    pub bytes: u64,
    pub files: u64,
    pub freed: u64,
    pub note: String,
}

impl Default for TaskState {
    fn default() -> Self {
        Self { status: Status::Pending, bytes: 0, files: 0, freed: 0, note: String::new() }
    }
}

#[derive(Clone)]
pub struct Progress {
    pub mode: Mode,
    pub tasks: Vec<TaskState>,
    pub total: usize,
    pub done: usize,
    pub current: Option<usize>,
    pub freed: u64,
    pub found: u64,
    pub started: Instant,
}

pub type Shared = Arc<Mutex<Progress>>;
pub type Repaint = Arc<dyn Fn() + Send + Sync>;

pub fn new_shared(count: usize) -> Shared {
    Arc::new(Mutex::new(Progress {
        mode: Mode::Idle,
        tasks: vec![TaskState::default(); count],
        total: 0,
        done: 0,
        current: None,
        freed: 0,
        found: 0,
        started: Instant::now(),
    }))
}

pub fn expand_env(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) => {
                let name = &after[..end];
                match std::env::var(name) {
                    Ok(value) if !name.is_empty() => out.push_str(&value),
                    _ => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn wildcard(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    let n: Vec<char> = name.to_lowercase().chars().collect();
    let (mut pi, mut ni, mut star, mut mark) = (0usize, 0usize, None::<usize>, 0usize);
    while ni < n.len() {
        if pi < p.len() && (p[pi] == n[ni] || p[pi] == '?') {
            pi += 1;
            ni += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ni;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

pub fn resolve(pattern: &str) -> Vec<PathBuf> {
    let path = Path::new(pattern);
    let mut current: Vec<PathBuf> = vec![PathBuf::new()];
    for component in path.components() {
        let text = component.as_os_str().to_string_lossy().into_owned();
        if text.contains('*') || text.contains('?') {
            let mut next = Vec::new();
            for base in &current {
                if let Ok(read) = fs::read_dir(base) {
                    for entry in read.flatten() {
                        if wildcard(&text, &entry.file_name().to_string_lossy()) {
                            next.push(entry.path());
                        }
                    }
                }
            }
            current = next;
        } else {
            for base in current.iter_mut() {
                base.push(component.as_os_str());
            }
        }
    }
    current.retain(|p| p.exists());
    current
}

fn normalize(path: &Path) -> String {
    path.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_lowercase()
}

fn env_path(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty()).map(|v| normalize(Path::new(&v)))
}

fn inside(path: &str, parent: &str) -> bool {
    path == parent || path.starts_with(&format!("{parent}\\"))
}

pub fn is_protected(path: &Path) -> bool {
    if path.components().count() < 4 {
        return true;
    }
    let p = normalize(path);
    let profile = env_path("USERPROFILE").or_else(|| env_path("HOME"));
    let windir = env_path("WINDIR");
    let exact: Vec<Option<String>> = vec![
        profile.clone(),
        windir.clone(),
        windir.as_ref().map(|w| format!("{w}\\system32")),
        env_path("PROGRAMFILES"),
        env_path("PROGRAMFILES(X86)"),
        env_path("PROGRAMDATA"),
        env_path("SYSTEMDRIVE"),
    ];
    if exact.into_iter().flatten().any(|e| e == p) {
        return true;
    }
    let mut guarded: Vec<String> = Vec::new();
    if let Some(home) = &profile {
        for folder in ["desktop", "documents", "downloads", "pictures", "videos", "music", "onedrive"] {
            guarded.push(format!("{home}\\{folder}"));
        }
    }
    if let Some(w) = &windir {
        for folder in ["system32", "syswow64", "winsxs"] {
            guarded.push(format!("{w}\\{folder}"));
        }
    }
    guarded.extend(env_path("PROGRAMFILES"));
    guarded.extend(env_path("PROGRAMFILES(X86)"));
    guarded.iter().any(|g| inside(&p, g))
}

pub fn targets(task: &TaskDef) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for pattern in &task.paths {
        for path in resolve(&expand_env(pattern)) {
            if !is_protected(&path) && !out.contains(&path) {
                out.push(path);
            }
        }
    }
    out
}

fn stats(path: &Path) -> (u64, u64) {
    let Ok(meta) = fs::symlink_metadata(path) else { return (0, 0) };
    if meta.file_type().is_symlink() {
        return (0, 0);
    }
    if meta.is_dir() {
        let mut total = (0u64, 0u64);
        if let Ok(read) = fs::read_dir(path) {
            for entry in read.flatten() {
                let (b, f) = stats(&entry.path());
                total.0 += b;
                total.1 += f;
            }
        }
        total
    } else {
        (meta.len(), 1)
    }
}

fn remove_file(path: &Path) -> bool {
    if fs::remove_file(path).is_ok() {
        return true;
    }
    if let Ok(meta) = fs::metadata(path) {
        let mut permissions = meta.permissions();
        permissions.set_readonly(false);
        let _ = fs::set_permissions(path, permissions);
    }
    fs::remove_file(path).is_ok()
}

fn purge_entry(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else { return 0 };
    if meta.file_type().is_symlink() {
        if fs::remove_file(path).is_err() {
            let _ = fs::remove_dir(path);
        }
        return 0;
    }
    if meta.is_dir() {
        let freed = purge_children(path);
        let _ = fs::remove_dir(path);
        freed
    } else if remove_file(path) {
        meta.len()
    } else {
        0
    }
}

fn purge_children(dir: &Path) -> u64 {
    let Ok(read) = fs::read_dir(dir) else { return 0 };
    read.flatten().map(|entry| purge_entry(&entry.path())).sum()
}

fn clean_target(path: &Path) -> u64 {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => purge_children(path),
        Ok(meta) if meta.is_file() => {
            if remove_file(path) {
                meta.len()
            } else {
                0
            }
        }
        _ => 0,
    }
}

fn run_command(command: &CommandDef) -> Result<(), String> {
    if command.program.is_empty() {
        return Ok(());
    }
    let mut process = Command::new(expand_env(&command.program));
    process.args(command.args.iter().map(|a| expand_env(a)));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        process.creation_flags(0x0800_0000);
    }
    match process.output() {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => Err(format!("{} exited with {}", command.program, out.status.code().unwrap_or(-1))),
        Err(e) => Err(format!("{}: {}", command.program, e)),
    }
}

pub fn applicable(task: &TaskDef, info: &SysInfo) -> bool {
    (task.min_build == 0 || info.build >= task.min_build) && (task.max_build == 0 || info.build <= task.max_build)
}

pub fn start(mode: Mode, jobs: Vec<(usize, TaskDef)>, info: SysInfo, shared: Shared, repaint: Repaint) {
    {
        let mut progress = shared.lock();
        progress.mode = mode;
        progress.total = jobs.len();
        progress.done = 0;
        progress.current = None;
        progress.started = Instant::now();
        if mode == Mode::Scanning {
            progress.found = 0;
        }
        progress.freed = 0;
        for (index, _) in &jobs {
            if let Some(task) = progress.tasks.get_mut(*index) {
                *task = TaskState { bytes: if mode == Mode::Cleaning { task.bytes } else { 0 }, ..TaskState::default() };
            }
        }
    }
    repaint();
    thread::spawn(move || {
        for (index, task) in jobs {
            {
                let mut progress = shared.lock();
                progress.current = Some(index);
                if let Some(state) = progress.tasks.get_mut(index) {
                    state.status = Status::Running;
                }
            }
            repaint();
            let mut state = TaskState::default();
            match mode {
                Mode::Scanning => {
                    for path in targets(&task) {
                        let (bytes, files) = stats(&path);
                        state.bytes += bytes;
                        state.files += files;
                    }
                    state.status = Status::Done;
                }
                _ => {
                    if task.admin && !info.admin {
                        state.status = Status::Skipped;
                        state.note = "Needs administrator rights".into();
                    } else {
                        for path in targets(&task) {
                            state.freed += clean_target(&path);
                        }
                        let mut failure = None;
                        for command in &task.command {
                            if let Err(e) = run_command(command) {
                                failure = Some(e);
                            }
                        }
                        match failure {
                            Some(e) => {
                                state.status = Status::Failed;
                                state.note = e;
                            }
                            None => state.status = Status::Done,
                        }
                    }
                }
            }
            {
                let mut progress = shared.lock();
                let previous = progress.tasks.get(index).map(|t| t.bytes).unwrap_or(0);
                if mode == Mode::Cleaning {
                    state.bytes = previous.saturating_sub(state.freed);
                    progress.freed += state.freed;
                } else {
                    progress.found += state.bytes;
                }
                if let Some(slot) = progress.tasks.get_mut(index) {
                    *slot = state;
                }
                progress.done += 1;
            }
            repaint();
        }
        {
            let mut progress = shared.lock();
            progress.mode = if mode == Mode::Scanning { Mode::ScanDone } else { Mode::CleanDone };
            progress.current = None;
        }
        repaint();
    });
}
