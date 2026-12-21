
use crossbeam_channel::{unbounded, Receiver, RecvTimeoutError, Sender};
use parking_lot::{Mutex, RwLock};
use std::{
    fs,
    io::{BufWriter, Write},
    path::{Path, PathBuf, MAIN_SEPARATOR},
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant, UNIX_EPOCH},
};

static SERIAL: AtomicU64 = AtomicU64::new(1);
fn next_serial() -> u64 {
    SERIAL.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Cat {
    Other = 0,
    Folder,
    Audio,
    Video,
    Image,
    Doc,
    Archive,
    Code,
    App,
}

impl Cat {
    pub const ALL: [Cat; 9] = [Cat::Folder, Cat::Doc, Cat::Image, Cat::Video, Cat::Audio, Cat::Archive, Cat::Code, Cat::App, Cat::Other];
    pub fn bit(self) -> u16 {
        1 << (self as u8)
    }
    pub fn label(self) -> &'static str {
        match self {
            Cat::Folder => "Folders",
            Cat::Doc => "Documents",
            Cat::Image => "Images",
            Cat::Video => "Video",
            Cat::Audio => "Audio",
            Cat::Archive => "Archives",
            Cat::Code => "Code",
            Cat::App => "Apps",
            Cat::Other => "Other",
        }
    }
    fn from_u8(v: u8) -> Option<Cat> {
        Some(match v {
            0 => Cat::Other,
            1 => Cat::Folder,
            2 => Cat::Audio,
            3 => Cat::Video,
            4 => Cat::Image,
            5 => Cat::Doc,
            6 => Cat::Archive,
            7 => Cat::Code,
            8 => Cat::App,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy)]
pub struct Entry {
    pub size: u64,
    pub lc_off: u32,
    pub or_off: u32,
    pub dir: u32,
    pub mtime: u32,
    pub lc_len: u16,
    pub or_len: u16,
    pub cat: Cat,
}

pub struct Index {
    pub entries: Vec<Entry>,
    lc: Vec<u8>,
    orig: Vec<u8>,
    pub dirs: Vec<Box<str>>,
    pub dirs_lc: Vec<Box<str>>,
    pub serial: u64,
}

impl Default for Index {
    fn default() -> Self {
        Self { entries: vec![], lc: vec![], orig: vec![], dirs: vec![], dirs_lc: vec![], serial: next_serial() }
    }
}

struct Item {
    name: String,
    is_dir: bool,
    size: u64,
    mtime: u32,
}
struct Batch {
    dir: String,
    items: Vec<Item>,
}

impl Index {
    #[inline]
    pub fn lc_name(&self, e: &Entry) -> &[u8] {
        &self.lc[e.lc_off as usize..e.lc_off as usize + e.lc_len as usize]
    }
    #[inline]
    pub fn name(&self, e: &Entry) -> &[u8] {
        &self.orig[e.or_off as usize..e.or_off as usize + e.or_len as usize]
    }
    pub fn full_path(&self, id: u32) -> String {
        let e = &self.entries[id as usize];
        join_path(&self.dirs[e.dir as usize], &String::from_utf8_lossy(self.name(e)))
    }

    fn add_batch(&mut self, b: Batch) {
        let cap = (u32::MAX - (1 << 20)) as usize;
        if self.lc.len() > cap || self.orig.len() > cap {
            return;
        }
        self.serial = next_serial();
        let dir = self.dirs.len() as u32;
        self.dirs_lc.push(b.dir.to_lowercase().into_boxed_str());
        self.dirs.push(b.dir.into_boxed_str());
        self.entries.reserve(b.items.len());
        for it in b.items {
            let or_off = self.orig.len() as u32;
            self.orig.extend_from_slice(it.name.as_bytes());
            let lc_off = self.lc.len() as u32;
            if it.name.is_ascii() {
                self.lc.extend(it.name.bytes().map(|b| b.to_ascii_lowercase()));
            } else {
                self.lc.extend_from_slice(it.name.to_lowercase().as_bytes());
            }
            let lc_len = self.lc.len() as u32 - lc_off;
            let cat = if it.is_dir { Cat::Folder } else { categorize(&self.lc[lc_off as usize..]) };
            self.entries.push(Entry {
                size: it.size,
                lc_off,
                or_off,
                dir,
                mtime: it.mtime,
                lc_len: lc_len.min(u16::MAX as u32) as u16,
                or_len: it.name.len().min(u16::MAX as usize) as u16,
                cat,
            });
        }
    }

    pub fn save_cache(&self, path: &Path) -> std::io::Result<()> {
        let tmp = path.with_extension("tmp");
        let mut w = BufWriter::with_capacity(1 << 20, fs::File::create(&tmp)?);
        w.write_all(b"SAIX2")?;
        for n in [self.entries.len(), self.lc.len(), self.orig.len(), self.dirs.len()] {
            w.write_all(&(n as u64).to_le_bytes())?;
        }
        for e in &self.entries {
            w.write_all(&e.size.to_le_bytes())?;
            for v in [e.lc_off, e.or_off, e.dir, e.mtime] {
                w.write_all(&v.to_le_bytes())?;
            }
            w.write_all(&e.lc_len.to_le_bytes())?;
            w.write_all(&e.or_len.to_le_bytes())?;
            w.write_all(&[e.cat as u8])?;
        }
        w.write_all(&self.lc)?;
        w.write_all(&self.orig)?;
        for d in &self.dirs {
            w.write_all(&(d.len() as u32).to_le_bytes())?;
            w.write_all(d.as_bytes())?;
        }
        w.flush()?;
        drop(w);
        fs::rename(tmp, path)
    }

    pub fn load_cache(path: &Path) -> Option<Index> {
        struct Cur<'a> {
            d: &'a [u8],
            p: usize,
        }
        impl<'a> Cur<'a> {
            fn take(&mut self, n: usize) -> Option<&'a [u8]> {
                let s = self.d.get(self.p..self.p.checked_add(n)?)?;
                self.p += n;
                Some(s)
            }
            fn u64(&mut self) -> Option<u64> {
                Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
            }
            fn u32(&mut self) -> Option<u32> {
                Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
            }
            fn u16(&mut self) -> Option<u16> {
                Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?))
            }
        }
        let data = fs::read(path).ok()?;
        let mut c = Cur { d: &data, p: 0 };
        if c.take(5)? != b"SAIX2" {
            return None;
        }
        let (n, lcn, orn, dn) = (c.u64()? as usize, c.u64()? as usize, c.u64()? as usize, c.u64()? as usize);
        if n.checked_mul(29)? > data.len() {
            return None;
        }
        let mut entries = Vec::with_capacity(n);
        for _ in 0..n {
            let size = c.u64()?;
            let (lc_off, or_off, dir, mtime) = (c.u32()?, c.u32()?, c.u32()?, c.u32()?);
            let (lc_len, or_len) = (c.u16()?, c.u16()?);
            let cat = Cat::from_u8(c.take(1)?[0])?;
            if lc_off as usize + lc_len as usize > lcn || or_off as usize + or_len as usize > orn || dir as usize >= dn {
                return None;
            }
            entries.push(Entry { size, lc_off, or_off, dir, mtime, lc_len, or_len, cat });
        }
        let lc = c.take(lcn)?.to_vec();
        let orig = c.take(orn)?.to_vec();
        let mut dirs = Vec::with_capacity(dn);
        let mut dirs_lc = Vec::with_capacity(dn);
        for _ in 0..dn {
            let l = c.u32()? as usize;
            let s = String::from_utf8(c.take(l)?.to_vec()).ok()?;
            dirs_lc.push(s.to_lowercase().into_boxed_str());
            dirs.push(s.into_boxed_str());
        }
        Some(Index { entries, lc, orig, dirs, dirs_lc, serial: next_serial() })
    }
}

pub fn join_path(dir: &str, name: &str) -> String {
    let mut s = String::with_capacity(dir.len() + name.len() + 1);
    s.push_str(dir);
    if !(dir.ends_with('/') || dir.ends_with('\\')) {
        s.push(MAIN_SEPARATOR);
    }
    s.push_str(name);
    s
}

pub fn join_bytes(buf: &mut Vec<u8>, dir: &[u8], name: &[u8]) {
    buf.clear();
    buf.extend_from_slice(dir);
    if !matches!(dir.last(), Some(b'/') | Some(b'\\')) {
        buf.push(MAIN_SEPARATOR as u8);
    }
    buf.extend_from_slice(name);
}

fn categorize(lc_name: &[u8]) -> Cat {
    let ext = match lc_name.iter().rposition(|&b| b == b'.') {
        Some(p) => &lc_name[p + 1..],
        None => return Cat::Other,
    };
    match std::str::from_utf8(ext).unwrap_or("") {
        "mp3" | "flac" | "wav" | "ogg" | "m4a" | "aac" | "wma" | "opus" | "aiff" | "mid" => Cat::Audio,
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "flv" | "m4v" | "mpg" | "mpeg" => Cat::Video,
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "svg" | "ico" | "tif" | "tiff" | "heic" | "raw" | "psd" => Cat::Image,
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "md" | "rtf" | "odt" | "ods" | "csv" | "epub" | "log" => Cat::Doc,
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "zst" | "iso" | "cab" | "tgz" => Cat::Archive,
        "rs" | "py" | "js" | "ts" | "tsx" | "jsx" | "c" | "h" | "cpp" | "hpp" | "cs" | "java" | "go" | "rb" | "php" | "sh" | "ps1" | "bat"
        | "html" | "css" | "json" | "toml" | "yaml" | "yml" | "xml" | "sql" | "lua" | "kt" | "swift" | "asm" => Cat::Code,
        "exe" | "msi" | "dll" | "app" | "apk" | "appimage" | "deb" | "rpm" | "dmg" | "com" | "sys" => Cat::App,
        _ => Cat::Other,
    }
}

pub struct Indexer {
    pub index: Arc<RwLock<Index>>,
    pub version: Arc<AtomicU64>,
    pub scanning: Arc<AtomicBool>,
    pub dirs_scanned: Arc<AtomicUsize>,
    pub counted: Arc<AtomicUsize>,
    pub scan_ms: Arc<AtomicU64>,
    pub scan_started: Arc<Mutex<Instant>>,
    pub roots: Vec<PathBuf>,
    pub cache_path: PathBuf,
    generation: Arc<AtomicU64>,
}

impl Indexer {
    pub fn new(cache_path: PathBuf) -> Self {
        Self {
            index: Arc::new(RwLock::new(Index::default())),
            version: Arc::new(AtomicU64::new(0)),
            scanning: Arc::new(AtomicBool::new(false)),
            dirs_scanned: Arc::new(AtomicUsize::new(0)),
            counted: Arc::new(AtomicUsize::new(0)),
            scan_ms: Arc::new(AtomicU64::new(0)),
            scan_started: Arc::new(Mutex::new(Instant::now())),
            roots: default_roots(),
            cache_path,
            generation: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn load_cache(&self) -> bool {
        match Index::load_cache(&self.cache_path) {
            Some(ix) => {
                *self.index.write() = ix;
                self.version.fetch_add(1, Ordering::SeqCst);
                true
            }
            None => false,
        }
    }

    pub fn clear_cache(&self) {
        let _ = fs::remove_file(&self.cache_path);
    }

    pub fn rescan(&self, live: bool, excluded: Vec<String>) {
        let my = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        if live {
            *self.index.write() = Index::default();
        }
        self.version.fetch_add(1, Ordering::SeqCst);
        self.scanning.store(true, Ordering::SeqCst);
        self.dirs_scanned.store(0, Ordering::SeqCst);
        self.counted.store(0, Ordering::SeqCst);
        *self.scan_started.lock() = Instant::now();

        let (btx, brx) = unbounded::<Batch>();
        let (wtx, wrx) = unbounded::<PathBuf>();
        let pending = Arc::new(AtomicUsize::new(0));
        let excluded: Arc<Vec<String>> = Arc::new(excluded.iter().map(|e| norm_path(e)).filter(|e| !e.is_empty()).collect());
        for r in &self.roots {
            if is_excluded(&norm_path(&r.to_string_lossy()), &excluded) {
                continue;
            }
            pending.fetch_add(1, Ordering::SeqCst);
            let _ = wtx.send(r.clone());
        }
        let workers = (num_cpus::get() * 2).clamp(4, 32);
        for _ in 0..workers {
            let (wrx, wtx, btx) = (wrx.clone(), wtx.clone(), btx.clone());
            let (pending, generation, scanned, excluded) = (pending.clone(), self.generation.clone(), self.dirs_scanned.clone(), excluded.clone());
            thread::spawn(move || worker(wrx, wtx, btx, pending, generation, my, scanned, excluded));
        }
        drop(btx);

        let (index, version, scanning, generation) = (self.index.clone(), self.version.clone(), self.scanning.clone(), self.generation.clone());
        let (counted, scan_ms, started, cache) = (self.counted.clone(), self.scan_ms.clone(), self.scan_started.clone(), self.cache_path.clone());
        thread::spawn(move || {
            let mut local = if live { None } else { Some(Index::default()) };
            let mut batches: Vec<Batch> = Vec::with_capacity(512);
            while let Ok(b) = brx.recv() {
                batches.push(b);
                while batches.len() < 512 {
                    match brx.try_recv() {
                        Ok(b) => batches.push(b),
                        Err(_) => break,
                    }
                }
                if generation.load(Ordering::SeqCst) != my {
                    return;
                }
                match local.as_mut() {
                    Some(l) => {
                        for b in batches.drain(..) {
                            counted.fetch_add(b.items.len(), Ordering::Relaxed);
                            l.add_batch(b);
                        }
                    }
                    None => {
                        let mut w = index.write();
                        if generation.load(Ordering::SeqCst) != my {
                            return;
                        }
                        for b in batches.drain(..) {
                            counted.fetch_add(b.items.len(), Ordering::Relaxed);
                            w.add_batch(b);
                        }
                    }
                }
                version.fetch_add(1, Ordering::SeqCst);
            }
            if generation.load(Ordering::SeqCst) != my {
                return;
            }
            if let Some(mut l) = local {
                l.entries.shrink_to_fit();
                *index.write() = l;
            }
            let g = index.read();
            counted.store(g.entries.len(), Ordering::Relaxed);
            scan_ms.store(started.lock().elapsed().as_millis() as u64, Ordering::Relaxed);
            version.fetch_add(1, Ordering::SeqCst);
            scanning.store(false, Ordering::SeqCst);
            let _ = g.save_cache(&cache);
        });
    }
}

fn worker(
    wrx: Receiver<PathBuf>,
    wtx: Sender<PathBuf>,
    btx: Sender<Batch>,
    pending: Arc<AtomicUsize>,
    generation: Arc<AtomicU64>,
    my: u64,
    scanned: Arc<AtomicUsize>,
    excluded: Arc<Vec<String>>,
) {
    loop {
        if generation.load(Ordering::Relaxed) != my {
            break;
        }
        match wrx.recv_timeout(Duration::from_millis(4)) {
            Ok(dir) => {
                scan_dir(&dir, &wtx, &btx, &pending, &excluded);
                pending.fetch_sub(1, Ordering::SeqCst);
                scanned.fetch_add(1, Ordering::Relaxed);
            }
            Err(RecvTimeoutError::Timeout) => {
                if pending.load(Ordering::SeqCst) == 0 {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}

fn scan_dir(dir: &Path, wtx: &Sender<PathBuf>, btx: &Sender<Batch>, pending: &AtomicUsize, excluded: &[String]) {
    let rd = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    let mut items = Vec::new();
    for ent in rd.flatten() {
        let Ok(ft) = ent.file_type() else { continue };
        let is_dir = ft.is_dir();
        if is_dir {
            let p = ent.path();
            if skip(&p) || (!excluded.is_empty() && is_excluded(&norm_path(&p.to_string_lossy()), excluded)) {
                continue;
            }
            pending.fetch_add(1, Ordering::SeqCst);
            let _ = wtx.send(p);
        }
        let (size, mtime) = match ent.metadata() {
            Ok(m) => (
                if is_dir { 0 } else { m.len() },
                m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs() as u32).unwrap_or(0),
            ),
            Err(_) => (0, 0),
        };
        items.push(Item { name: ent.file_name().to_string_lossy().into_owned(), is_dir, size, mtime });
    }
    if !items.is_empty() {
        let _ = btx.send(Batch { dir: dir.to_string_lossy().into_owned(), items });
    }
}

pub fn norm_path(path: &str) -> String {
    let mut p = path.trim().to_string();
    if cfg!(windows) {
        p = p.replace('/', "\\").to_lowercase();
    }
    while p.len() > 1 && (p.ends_with('\\') || p.ends_with('/')) && !p.ends_with(":\\") {
        p.pop();
    }
    p
}

pub fn is_excluded(path: &str, list: &[String]) -> bool {
    list.iter().any(|e| {
        path == e
            || (path.starts_with(e.as_str())
                && matches!(path.as_bytes().get(e.len()), Some(b'\\') | Some(b'/')))
    })
}

#[cfg(unix)]
fn skip(p: &Path) -> bool {
    matches!(p.to_str(), Some("/proc" | "/sys" | "/dev" | "/run" | "/snap" | "/System/Volumes"))
}
#[cfg(not(unix))]
fn skip(_: &Path) -> bool {
    false
}

#[cfg(windows)]
pub fn default_roots() -> Vec<PathBuf> {
    ('A'..='Z').map(|c| PathBuf::from(format!("{c}:\\"))).filter(|p| p.exists()).collect()
}
#[cfg(not(windows))]
pub fn default_roots() -> Vec<PathBuf> {
    vec![PathBuf::from("/")]
}
