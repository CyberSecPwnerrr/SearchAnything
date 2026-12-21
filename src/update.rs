use crate::cleaner::Repaint;
use parking_lot::Mutex;
use serde::Deserialize;
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

pub const REPO: &str = "CyberSecPwnerrr/SearchAnything";

#[derive(Deserialize)]
pub struct Asset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
}

#[derive(Deserialize)]
pub struct Release {
    pub tag_name: String,
    #[serde(default)]
    pub body: Option<String>,
    pub html_url: String,
    pub assets: Vec<Asset>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReleaseInfo {
    pub version: String,
    pub notes: String,
    pub page: String,
    pub url: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available(ReleaseInfo),
    Downloading { done: u64, total: u64 },
    Ready(PathBuf, ReleaseInfo),
    Error(String),
}

pub type Shared = Arc<Mutex<UpdateStatus>>;

pub fn new_shared() -> Shared {
    Arc::new(Mutex::new(UpdateStatus::Idle))
}

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn parse_version(text: &str) -> Option<Vec<u64>> {
    let clean = text.trim().trim_start_matches(['v', 'V']);
    let core = clean.split(['-', '+']).next()?;
    let parts: Option<Vec<u64>> = core.split('.').map(|p| p.parse::<u64>().ok()).collect();
    parts.filter(|p| !p.is_empty())
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(mut a), Some(mut b)) => {
            let n = a.len().max(b.len());
            a.resize(n, 0);
            b.resize(n, 0);
            a > b
        }
        _ => false,
    }
}

fn agent() -> Result<ureq::Agent, String> {
    let tls = native_tls::TlsConnector::new().map_err(|e| e.to_string())?;
    Ok(ureq::AgentBuilder::new()
        .tls_connector(Arc::new(tls))
        .user_agent("SearchAnything-updater")
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(30))
        .build())
}

pub fn pick(release: Release, current: &str) -> Result<Option<ReleaseInfo>, String> {
    if !is_newer(&release.tag_name, current) {
        return Ok(None);
    }
    let asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("SearchAnything.exe"))
        .or_else(|| release.assets.iter().find(|a| a.name.to_lowercase().ends_with(".exe")))
        .ok_or_else(|| format!("Release {} has no .exe file attached", release.tag_name))?;
    Ok(Some(ReleaseInfo {
        version: release.tag_name.trim_start_matches(['v', 'V']).to_string(),
        notes: release.body.clone().unwrap_or_default(),
        page: release.html_url.clone(),
        url: asset.browser_download_url.clone(),
        size: asset.size,
    }))
}

pub fn fetch_latest(repo: &str, current: &str) -> Result<Option<ReleaseInfo>, String> {
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let release: Release = agent()?
        .get(&url)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(404, _) => "No release has been published yet".to_string(),
            ureq::Error::Status(403, _) | ureq::Error::Status(429, _) => "GitHub rate limit reached, try again in a few minutes".to_string(),
            other => other.to_string(),
        })?
        .into_json()
        .map_err(|e| e.to_string())?;
    pick(release, current)
}

pub fn download_blocking(shared: &Shared, repaint: &Repaint, url: &str, expected: u64, allowed_prefix: &str, dest: &Path) -> Result<(), String> {
    if !url.starts_with(allowed_prefix) {
        return Err("Refusing to download from an unexpected address".into());
    }
    let response = agent()?.get(url).call().map_err(|e| e.to_string())?;
    let total = response.header("Content-Length").and_then(|v| v.parse::<u64>().ok()).unwrap_or(expected);
    let mut reader = response.into_reader();
    let mut file = fs::File::create(dest).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 64 * 1024];
    let mut done = 0u64;
    let mut last = Instant::now();
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        done += n as u64;
        if last.elapsed() > Duration::from_millis(80) {
            *shared.lock() = UpdateStatus::Downloading { done, total };
            repaint();
            last = Instant::now();
        }
    }
    file.flush().map_err(|e| e.to_string())?;
    drop(file);
    if expected > 0 && done != expected {
        let _ = fs::remove_file(dest);
        return Err(format!("Download incomplete ({done} of {expected} bytes)"));
    }
    if cfg!(windows) {
        let mut head = [0u8; 2];
        let ok = fs::File::open(dest).and_then(|mut f| f.read_exact(&mut head)).is_ok() && &head == b"MZ";
        if !ok {
            let _ = fs::remove_file(dest);
            return Err("Downloaded file is not a valid program".into());
        }
    }
    Ok(())
}

pub fn download_async(shared: Shared, repaint: Repaint, info: ReleaseInfo) {
    thread::spawn(move || {
        *shared.lock() = UpdateStatus::Downloading { done: 0, total: info.size };
        repaint();
        let dest = std::env::temp_dir().join(format!("SearchAnything-update-{}.exe", info.version));
        let prefix = format!("https://github.com/{REPO}/");
        let result = download_blocking(&shared, &repaint, &info.url, info.size, &prefix, &dest);
        *shared.lock() = match result {
            Ok(()) => UpdateStatus::Ready(dest, info),
            Err(e) => UpdateStatus::Error(e),
        };
        repaint();
    });
}

pub fn check(shared: Shared, repaint: Repaint, auto_download: bool, delay: Duration) {
    thread::spawn(move || {
        thread::sleep(delay);
        *shared.lock() = UpdateStatus::Checking;
        repaint();
        match fetch_latest(REPO, current_version()) {
            Ok(Some(info)) => {
                *shared.lock() = UpdateStatus::Available(info.clone());
                repaint();
                if auto_download {
                    download_async(shared.clone(), repaint.clone(), info);
                }
            }
            Ok(None) => *shared.lock() = UpdateStatus::UpToDate,
            Err(e) => *shared.lock() = UpdateStatus::Error(e),
        }
        repaint();
    });
}

fn ps_quote(text: &str) -> String {
    text.replace('\'', "''")
}

fn apply_elevated(new_exe: &Path, current: &Path) -> Result<(), String> {
    let script = std::env::temp_dir().join("sa_update.ps1");
    let body = format!(
        "Wait-Process -Id {pid} -ErrorAction SilentlyContinue\r\nStart-Sleep -Milliseconds 300\r\nCopy-Item -Force -LiteralPath '{src}' -Destination '{dst}'\r\nStart-Process -FilePath '{dst}' -ArgumentList '--takeover'\r\n",
        pid = std::process::id(),
        src = ps_quote(&new_exe.to_string_lossy()),
        dst = ps_quote(&current.to_string_lossy()),
    );
    fs::write(&script, body).map_err(|e| e.to_string())?;
    let launcher = format!(
        "Start-Process powershell -Verb RunAs -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','{}'",
        ps_quote(&script.to_string_lossy())
    );
    Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &launcher])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn apply(new_exe: &Path) -> Result<(), String> {
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut old_name = current.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    old_name.push(".old");
    let old = current.with_file_name(old_name);
    let _ = fs::remove_file(&old);
    match fs::rename(&current, &old) {
        Ok(()) => {
            if let Err(e) = fs::copy(new_exe, &current) {
                let _ = fs::rename(&old, &current);
                return Err(e.to_string());
            }
            Command::new(&current).arg("--takeover").spawn().map(|_| ()).map_err(|e| e.to_string())
        }
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => apply_elevated(new_exe, &current),
        Err(e) => Err(e.to_string()),
    }
}

pub fn cleanup_old() {
    if let Ok(current) = std::env::current_exe() {
        let mut name = current.file_name().map(|n| n.to_os_string()).unwrap_or_default();
        name.push(".old");
        let _ = fs::remove_file(current.with_file_name(name));
    }
}
