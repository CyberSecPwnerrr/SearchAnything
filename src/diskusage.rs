use crate::{
    index::{join_path, Cat, Index},
    sysinfo,
};
use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}, time::Instant};

#[derive(Clone, Debug, Default)]
pub struct DriveInfo {
    pub root: String,
    pub label: String,
    pub kind: String,
    pub total: u64,
    pub free: u64,
}

impl DriveInfo {
    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.free)
    }
    pub fn used_frac(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            (self.used() as f64 / self.total as f64) as f32
        }
    }
}

fn windows_drives() -> Vec<DriveInfo> {
    let script = "[System.IO.DriveInfo]::GetDrives() | Where-Object { $_.IsReady -and $_.TotalSize -gt 0 } | ForEach-Object { '{0}|{1}|{2}|{3}|{4}' -f $_.Name, $_.TotalSize, $_.AvailableFreeSpace, $_.VolumeLabel, $_.DriveType }";
    let Some(out) = sysinfo::run("powershell", &["-NoProfile", "-Command", script]) else { return vec![] };
    out.lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.trim().split('|').collect();
            if parts.len() < 5 {
                return None;
            }
            Some(DriveInfo {
                root: parts[0].to_string(),
                total: parts[1].trim().parse().ok()?,
                free: parts[2].trim().parse().ok()?,
                label: parts[3].to_string(),
                kind: parts[4].trim().to_string(),
            })
        })
        .collect()
}

fn unix_drives() -> Vec<DriveInfo> {
    let Some(out) = sysinfo::run("df", &["-kP"]) else { return vec![] };
    let mut seen = Vec::new();
    out.lines()
        .skip(1)
        .filter_map(|line| {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() < 6 || !(f[0].starts_with("/dev/") || f[5] == "/") {
                return None;
            }
            let mount = f[5..].join(" ");
            if seen.contains(&f[0].to_string()) {
                return None;
            }
            seen.push(f[0].to_string());
            let total: u64 = f[1].parse::<u64>().ok()? * 1024;
            let free: u64 = f[3].parse::<u64>().ok()? * 1024;
            Some(DriveInfo { root: mount, label: f[0].to_string(), kind: "Fixed".into(), total, free })
        })
        .collect()
}

pub fn drives() -> Vec<DriveInfo> {
    if cfg!(windows) {
        windows_drives()
    } else {
        unix_drives()
    }
}

#[derive(Clone, Debug, Default)]
pub struct FolderRow {
    pub name: String,
    pub path: String,
    pub bytes: u64,
    pub files: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub scope: String,
    pub serial: u64,
    pub bytes: u64,
    pub files: u64,
    pub direct_bytes: u64,
    pub direct_files: u64,
    pub top_files: Vec<(u32, u64)>,
    pub folders: Vec<FolderRow>,
    pub ms: f32,
}

const OUT_OF_SCOPE: i64 = -2;
const DIRECT: i64 = -1;

pub fn analyze(index: &Index, scope: &str, max_files: usize, max_folders: usize) -> Report {
    let started = Instant::now();
    let sep = std::path::MAIN_SEPARATOR;
    let mut scope_clean = scope.trim().to_string();
    while scope_clean.len() > 1 && (scope_clean.ends_with('\\') || scope_clean.ends_with('/')) && !scope_clean.ends_with(":\\") {
        scope_clean.pop();
    }
    let scope_lc = scope_clean.to_lowercase();
    let prefix_lc = if scope_lc.ends_with('\\') || scope_lc.ends_with('/') { scope_lc.clone() } else { format!("{scope_lc}{sep}") };

    let mut buckets: Vec<FolderRow> = Vec::new();
    let mut lookup: HashMap<String, usize> = HashMap::new();
    let mut bucket_of: Vec<i64> = Vec::with_capacity(index.dirs.len());
    for (i, dir_lc) in index.dirs_lc.iter().enumerate() {
        if **dir_lc == *scope_lc {
            bucket_of.push(DIRECT);
        } else if dir_lc.starts_with(&prefix_lc) {
            let original = &index.dirs[i];
            let rel = if original.len() == dir_lc.len() { &original[prefix_lc.len()..] } else { &dir_lc[prefix_lc.len()..] };
            let child = rel.split(['\\', '/']).next().unwrap_or("").to_string();
            let key = child.to_lowercase();
            let slot = *lookup.entry(key).or_insert_with(|| {
                buckets.push(FolderRow { name: child.clone(), path: join_path(&scope_clean, &child), bytes: 0, files: 0 });
                buckets.len() - 1
            });
            bucket_of.push(slot as i64);
        } else {
            bucket_of.push(OUT_OF_SCOPE);
        }
    }

    let mut report = Report { scope: scope.to_string(), serial: index.serial, ..Default::default() };
    let mut heap: BinaryHeap<Reverse<(u64, u32)>> = BinaryHeap::new();
    for (i, e) in index.entries.iter().enumerate() {
        if e.cat == Cat::Folder {
            continue;
        }
        let b = bucket_of[e.dir as usize];
        if b == OUT_OF_SCOPE {
            continue;
        }
        report.bytes += e.size;
        report.files += 1;
        if b == DIRECT {
            report.direct_bytes += e.size;
            report.direct_files += 1;
        } else {
            buckets[b as usize].bytes += e.size;
            buckets[b as usize].files += 1;
        }
        if e.size > 0 {
            if heap.len() < max_files {
                heap.push(Reverse((e.size, i as u32)));
            } else if let Some(Reverse((smallest, _))) = heap.peek() {
                if e.size > *smallest {
                    heap.pop();
                    heap.push(Reverse((e.size, i as u32)));
                }
            }
        }
    }
    let mut top: Vec<(u32, u64)> = heap.into_iter().map(|Reverse((size, id))| (id, size)).collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    report.top_files = top;
    buckets.sort_by(|a, b| b.bytes.cmp(&a.bytes).then(a.name.cmp(&b.name)));
    buckets.truncate(max_folders);
    report.folders = buckets;
    report.ms = started.elapsed().as_secs_f32() * 1000.0;
    report
}
