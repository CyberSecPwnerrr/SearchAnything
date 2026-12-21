use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Default)]
pub struct SysInfo {
    pub user: String,
    pub os_name: String,
    pub display_version: String,
    pub build: u32,
    pub admin: bool,
    pub windows: bool,
}

impl SysInfo {
    pub fn label(&self) -> String {
        if self.os_name.is_empty() {
            return "Detecting system...".into();
        }
        format!("{} {}", self.os_name, self.display_version).trim().to_string()
    }
}

pub fn run(program: &str, args: &[&str]) -> Option<String> {
    let mut command = Command::new(program);
    command.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let output = command.output().ok()?;
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn registry_value(name: &str) -> Option<String> {
    let out = run("reg", &["query", "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "/v", name])?;
    out.lines()
        .find(|line| line.contains(name))
        .and_then(|line| line.split("REG_SZ").nth(1))
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

pub fn username() -> String {
    std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_else(|_| "User".into())
}

pub fn detect() -> SysInfo {
    let mut info = SysInfo { user: username(), windows: cfg!(windows), ..Default::default() };
    if cfg!(windows) {
        let build: u32 = registry_value("CurrentBuildNumber").or_else(|| registry_value("CurrentBuild")).and_then(|b| b.parse().ok()).unwrap_or(0);
        let product = registry_value("ProductName").unwrap_or_else(|| "Windows".into());
        let edition = product.trim_start_matches("Windows 10").trim_start_matches("Windows 11").trim().to_string();
        let major = if build >= 22000 {
            "Windows 11"
        } else if build >= 10240 {
            "Windows 10"
        } else {
            "Windows"
        };
        info.os_name = if edition.is_empty() { major.to_string() } else { format!("{major} {edition}") };
        info.display_version = registry_value("DisplayVersion").or_else(|| registry_value("ReleaseId")).unwrap_or_default();
        info.build = build;
        info.admin = run("whoami", &["/groups"]).map(|out| out.contains("S-1-16-12288")).unwrap_or(false);
    } else {
        info.os_name = std::env::consts::OS.to_string();
    }
    info
}

pub fn relaunch_elevated() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let script = format!("Start-Process -FilePath '{}' -ArgumentList '--takeover' -Verb RunAs", exe.display());
    Command::new("powershell").args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script]).spawn().is_ok()
}

fn newest_with_extension(dir: &Path, extension: &str) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().map(|e| e.eq_ignore_ascii_case(extension)).unwrap_or(false))
        .max_by_key(|path| fs::metadata(path).and_then(|m| m.modified()).ok())
}

fn decode_largest(bytes: &[u8]) -> Option<image::DynamicImage> {
    let mut starts: Vec<usize> = Vec::new();
    let png = [0x89u8, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut i = 0;
    while i + 8 < bytes.len() && starts.len() < 24 {
        if bytes[i..].starts_with(&png) || (bytes[i] == 0xFF && bytes[i + 1] == 0xD8 && bytes[i + 2] == 0xFF) {
            starts.push(i);
        }
        i += 1;
    }
    starts
        .into_iter()
        .filter_map(|offset| image::load_from_memory(&bytes[offset..]).ok())
        .max_by_key(|img| img.width() as u64 * img.height() as u64)
}

pub fn load_avatar() -> Option<(usize, usize, Vec<u8>)> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        let dir = Path::new(&appdata).join("Microsoft").join("Windows").join("AccountPictures");
        if let Some(path) = newest_with_extension(&dir, "accountpicture-ms") {
            candidates.push(path);
        }
    }
    if let Ok(data) = std::env::var("PROGRAMDATA") {
        let dir = Path::new(&data).join("Microsoft").join("User Account Pictures");
        candidates.push(dir.join("user-192.png"));
        candidates.push(dir.join("user.png"));
    }
    for path in candidates {
        let Ok(bytes) = fs::read(&path) else { continue };
        let Some(img) = decode_largest(&bytes) else { continue };
        let side = img.width().min(img.height());
        let cropped = image::imageops::crop_imm(&img.to_rgba8(), (img.width() - side) / 2, (img.height() - side) / 2, side, side).to_image();
        let small = image::imageops::resize(&cropped, 96, 96, image::imageops::FilterType::Lanczos3);
        return Some((96, 96, small.into_raw()));
    }
    None
}
