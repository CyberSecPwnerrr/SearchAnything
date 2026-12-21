
use crate::index::{join_bytes, Cat, Index};
use memchr::memmem;
use rayon::prelude::*;
use std::{sync::Arc, time::Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Relevance,
    Name,
    Size,
    Date,
}

#[derive(Clone, PartialEq)]
pub struct Query {
    pub text: String,
    pub types: u16,
    pub case: bool,
    pub path: bool,
    pub regex: bool,
    pub sort: Sort,
    pub mtime_min: Option<u32>,
    pub mtime_max: Option<u32>,
    pub size_min: Option<u64>,
    pub size_max: Option<u64>,
}

impl Query {
    pub fn has_filters(&self) -> bool {
        self.types != 0 || self.mtime_min.is_some() || self.mtime_max.is_some() || self.size_min.is_some() || self.size_max.is_some()
    }
    fn same_filters(&self, o: &Query) -> bool {
        self.types == o.types
            && self.mtime_min == o.mtime_min
            && self.mtime_max == o.mtime_max
            && self.size_min == o.size_min
            && self.size_max == o.size_max
    }
}

pub fn can_narrow(old: &Query, new: &Query) -> bool {
    if old.regex || new.regex || old.case != new.case || old.path != new.path || !old.same_filters(new) {
        return false;
    }
    let bad = |s: &str| s.contains(':') || s.contains('"') || s.contains('/') || s.contains('\\');
    if bad(&old.text) || bad(&new.text) {
        return false;
    }
    if old.text.trim().is_empty() {
        return old.has_filters();
    }
    new.text.starts_with(&old.text)
}

#[derive(Default)]
pub struct Results {
    pub hits: Arc<Vec<u32>>,
    pub ms: f32,
    pub error: Option<String>,
}

#[derive(Default)]
struct Parsed {
    terms: Vec<Vec<u8>>,
    exts: Vec<Vec<u8>>,
    only_files: bool,
    only_dirs: bool,
}

fn tokenize(s: &str) -> Vec<String> {
    let (mut out, mut cur, mut quoted) = (Vec::new(), String::new(), false);
    for ch in s.chars() {
        match ch {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn normalize_seps(t: &str) -> String {
    let sep = std::path::MAIN_SEPARATOR;
    t.chars().map(|c| if c == '/' || c == '\\' { sep } else { c }).collect()
}

fn parse(text: &str, case: bool) -> Parsed {
    let mut p = Parsed::default();
    for tok in tokenize(text) {
        let low = tok.to_lowercase();
        if let Some(v) = low.strip_prefix("ext:") {
            for e in v.split([';', ',']) {
                let e = e.trim().trim_start_matches('.');
                if !e.is_empty() {
                    p.exts.push(format!(".{e}").into_bytes());
                }
            }
            continue;
        }
        match low.as_str() {
            "file:" => {
                p.only_files = true;
                continue;
            }
            "folder:" | "dir:" => {
                p.only_dirs = true;
                continue;
            }
            _ => {}
        }
        let t = if case { tok } else { low };
        p.terms.push(normalize_seps(&t).into_bytes());
    }
    p
}

pub fn display_terms(text: &str) -> Vec<String> {
    tokenize(text)
        .into_iter()
        .map(|t| t.to_lowercase())
        .filter(|t| !t.starts_with("ext:") && t != "file:" && t != "folder:" && t != "dir:")
        .collect()
}

fn class(name: &[u8], t: &[u8], f: &memmem::Finder) -> u64 {
    if name == t {
        return 0;
    }
    let stem = match name.iter().rposition(|&b| b == b'.') {
        Some(p) if p > 0 => &name[..p],
        _ => name,
    };
    if stem == t {
        1
    } else if name.starts_with(t) {
        2
    } else {
        match f.find(name) {
            Some(p) if p == 0 || !name[p - 1].is_ascii_alphanumeric() => 3,
            _ => 4,
        }
    }
}

pub fn run(idx: &Index, q: &Query, cands: Option<&[u32]>) -> Results {
    let t0 = Instant::now();
    let mut res = Results::default();
    let parsed = parse(&q.text, q.case);

    let re = if q.regex && !q.text.trim().is_empty() {
        match regex::bytes::RegexBuilder::new(q.text.trim()).case_insensitive(!q.case).build() {
            Ok(r) => Some(r),
            Err(e) => {
                res.error = Some(format!("Invalid regex: {e}"));
                return res;
            }
        }
    } else {
        None
    };

    let nothing = re.is_none() && parsed.terms.is_empty() && parsed.exts.is_empty() && !parsed.only_files && !parsed.only_dirs;
    if nothing && !q.has_filters() {
        res.ms = t0.elapsed().as_secs_f32() * 1000.0;
        return res;
    }

    let finders: Vec<memmem::Finder> = parsed.terms.iter().map(|t| memmem::Finder::new(t)).collect();
    let joins: Vec<bool> = parsed.terms.iter().map(|t| t.iter().any(|&b| b == b'/' || b == b'\\')).collect();
    let (case, path_mode, mask) = (q.case, q.path, q.types);
    let (mt_min, mt_max) = (q.mtime_min.unwrap_or(0), q.mtime_max.unwrap_or(u32::MAX));
    let (sz_min, sz_max) = (q.size_min.unwrap_or(0), q.size_max.unwrap_or(u64::MAX));
    let size_active = q.size_min.is_some() || q.size_max.is_some();

    let test = |buf: &mut Vec<u8>, i: u32| -> Option<(u64, u32)> {
        let e = &idx.entries[i as usize];
        if mask != 0 && (e.cat.bit() & mask) == 0 {
            return None;
        }
        if e.mtime < mt_min || e.mtime > mt_max {
            return None;
        }
        let is_dir = e.cat == Cat::Folder;
        if size_active && (is_dir || e.size < sz_min || e.size > sz_max) {
            return None;
        }
        if (parsed.only_files && is_dir) || (parsed.only_dirs && !is_dir) {
            return None;
        }
        let lc = idx.lc_name(e);
        if !parsed.exts.is_empty() && !parsed.exts.iter().any(|x| lc.ends_with(x)) {
            return None;
        }
        let name = if case { idx.name(e) } else { lc };
        let dir = if case { idx.dirs[e.dir as usize].as_bytes() } else { idx.dirs_lc[e.dir as usize].as_bytes() };

        if let Some(re) = &re {
            if path_mode {
                join_bytes(buf, dir, name);
                if !re.is_match(&buf[..]) {
                    return None;
                }
            } else if !re.is_match(name) {
                return None;
            }
        } else {
            let mut built = false;
            for (k, f) in finders.iter().enumerate() {
                if joins[k] {
                    if !built {
                        join_bytes(buf, dir, name);
                        built = true;
                    }
                    f.find(&buf[..])?;
                } else if f.find(name).is_some() {
                } else if !(path_mode && f.find(dir).is_some()) {
                    return None;
                }
            }
        }

        let key = match q.sort {
            Sort::Size => u64::MAX - e.size,
            Sort::Date => u64::MAX - e.mtime as u64,
            Sort::Name => 0,
            Sort::Relevance => {
                if re.is_none() && !parsed.terms.is_empty() {
                    (class(name, &parsed.terms[0], &finders[0]) << 32) | name.len() as u64
                } else if re.is_none() {
                    (u32::MAX - e.mtime) as u64
                } else {
                    name.len() as u64
                }
            }
        };
        Some((key, i))
    };

    let mut hits: Vec<(u64, u32)> = match cands {
        Some(c) => c
            .par_iter()
            .with_min_len(4096)
            .map_init(Vec::<u8>::new, |b, &i| test(b, i))
            .filter_map(|x| x)
            .collect(),
        None => (0..idx.entries.len() as u32)
            .into_par_iter()
            .with_min_len(16384)
            .map_init(Vec::<u8>::new, |b, i| test(b, i))
            .filter_map(|x| x)
            .collect(),
    };

    if q.sort == Sort::Name {
        hits.par_sort_unstable_by(|a, b| {
            idx.lc_name(&idx.entries[a.1 as usize])
                .cmp(idx.lc_name(&idx.entries[b.1 as usize]))
                .then(a.1.cmp(&b.1))
        });
    } else {
        hits.par_sort_unstable();
    }
    res.hits = Arc::new(hits.into_iter().map(|h| h.1).collect());
    res.ms = t0.elapsed().as_secs_f32() * 1000.0;
    res
}
