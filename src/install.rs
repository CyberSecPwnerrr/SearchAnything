use crate::cleaner::Repaint;
use parking_lot::Mutex;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    thread,
};

#[derive(Clone, Debug, PartialEq)]
pub enum InstallStatus {
    Idle,
    Working,
    Done(PathBuf),
    Failed(String),
}

pub type Shared = Arc<Mutex<InstallStatus>>;

pub fn new_shared() -> Shared {
    Arc::new(Mutex::new(InstallStatus::Idle))
}

pub fn install_dir() -> PathBuf {
    if cfg!(windows) {
        let base = std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".into());
        PathBuf::from(base).join("SearchAnything")
    } else {
        PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".local").join("share").join("SearchAnything")
    }
}

pub fn installed_exe() -> PathBuf {
    install_dir().join("SearchAnything.exe")
}

pub fn is_installed() -> bool {
    let Ok(current) = std::env::current_exe() else { return false };
    let Some(parent) = current.parent() else { return false };
    parent.to_string_lossy().trim_end_matches(['\\', '/']).eq_ignore_ascii_case(install_dir().to_string_lossy().trim_end_matches(['\\', '/']))
}

fn ps_quote(text: &str) -> String {
    text.replace('\'', "''")
}

fn user_account() -> String {
    let user = std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default();
    match std::env::var("USERDOMAIN") {
        Ok(domain) if !domain.is_empty() => format!("{domain}\\{user}"),
        _ => user,
    }
}

pub fn install_script(src_exe: &Path, dst_dir: &Path, account: &str, result: &Path) -> String {
    let src_dir = src_exe.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    format!(
        "$ErrorActionPreference = 'Stop'\r\n\
try {{\r\n\
  $dst = '{dst}'\r\n\
  New-Item -ItemType Directory -Force -Path $dst | Out-Null\r\n\
  Copy-Item -Force -LiteralPath '{src}' -Destination (Join-Path $dst 'SearchAnything.exe')\r\n\
  foreach ($name in 'plugins','themes') {{\r\n\
    $s = Join-Path '{src_dir}' $name\r\n\
    if (Test-Path $s) {{\r\n\
      $t = Join-Path $dst $name\r\n\
      if (Test-Path $t) {{ Remove-Item -Recurse -Force $t }}\r\n\
      Copy-Item -Recurse -Force $s $t\r\n\
    }}\r\n\
  }}\r\n\
  & icacls $dst /grant '{account}:(OI)(CI)M' | Out-Null\r\n\
  'OK' | Set-Content -Path '{result}'\r\n\
}} catch {{\r\n\
  $_.Exception.Message | Set-Content -Path '{result}'\r\n\
}}\r\n",
        dst = ps_quote(&dst_dir.to_string_lossy()),
        src = ps_quote(&src_exe.to_string_lossy()),
        src_dir = ps_quote(&src_dir),
        account = ps_quote(account),
        result = ps_quote(&result.to_string_lossy()),
    )
}

pub fn shortcut_script(target: &Path) -> String {
    let dir = target.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    format!(
        "$ws = New-Object -ComObject WScript.Shell; \
$places = @([Environment]::GetFolderPath('Desktop'), (Join-Path $env:APPDATA 'Microsoft\\Windows\\Start Menu\\Programs')); \
foreach ($p in $places) {{ $l = $ws.CreateShortcut((Join-Path $p 'SearchAnything.lnk')); \
$l.TargetPath = '{target}'; $l.WorkingDirectory = '{dir}'; $l.IconLocation = '{target},0'; $l.Description = 'SearchAnything'; $l.Save() }}",
        target = ps_quote(&target.to_string_lossy()),
        dir = ps_quote(&dir),
    )
}

pub fn create_shortcuts(target: &Path) -> bool {
    Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &shortcut_script(target)])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn start(shared: Shared, repaint: Repaint) {
    thread::spawn(move || {
        *shared.lock() = InstallStatus::Working;
        repaint();
        let outcome = run_install();
        *shared.lock() = match outcome {
            Ok(path) => InstallStatus::Done(path),
            Err(e) => InstallStatus::Failed(e),
        };
        repaint();
    });
}

fn run_install() -> Result<PathBuf, String> {
    let src = std::env::current_exe().map_err(|e| e.to_string())?;
    let dst_dir = install_dir();
    let temp = std::env::temp_dir();
    let script = temp.join("sa_install.ps1");
    let result = temp.join("sa_install.result");
    let _ = fs::remove_file(&result);
    fs::write(&script, install_script(&src, &dst_dir, &user_account(), &result)).map_err(|e| e.to_string())?;
    let launcher = format!(
        "Start-Process powershell -Verb RunAs -Wait -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','{}'",
        ps_quote(&script.to_string_lossy())
    );
    Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &launcher])
        .status()
        .map_err(|e| e.to_string())?;
    let text = fs::read_to_string(&result).map_err(|_| "Installation was cancelled".to_string())?;
    if text.trim() != "OK" {
        return Err(text.trim().to_string());
    }
    let exe = installed_exe();
    if !exe.exists() {
        return Err("Installed program was not found".into());
    }
    create_shortcuts(&exe);
    Ok(exe)
}

pub fn launch_installed(exe: &Path) -> bool {
    Command::new(exe).arg("--takeover").spawn().is_ok()
}
