use crate::{
    cleaner, cssthemes, diskusage, icon, install, instance, native, seed, update,
    index::{Cat, Indexer},
    plugins::{self, Plugin, ThemeDef},
    sysinfo::{self, SysInfo},
    search::{self, Query, Results, Sort},
    settings::{self, Settings},
    theme::{self, Skin, SKINS},
    tray,
    widgets::*,
};
use chrono::{Local, TimeZone};
use crossbeam_channel::{unbounded, Receiver, Sender};
use eframe::egui::*;
use parking_lot::Mutex;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    collections::HashMap,
    net::TcpListener,
    sync::{atomic::Ordering, Arc},
    time::{Duration, Instant},
};

pub const SPLASH: f32 = 2.0;
pub const SPLASH_FADE: f32 = 0.45;
pub const CLOSE_DUR: f32 = 0.75;
pub const TRAY_DUR: f32 = 0.55;
pub const FROM_DUR: f32 = 0.5;
pub const THEME_DUR: f32 = 1.0;
pub const REPO_URL: &str = "https://github.com/CyberSecPwnerrr/SearchAnything";

#[derive(Clone, Copy, PartialEq)]
pub enum Phase {
    Splash,
    Running,
    Closing,
    ToTray,
    InTray,
    FromTray,
}
#[derive(Clone, Copy)]
pub enum Anim {
    Crt,
    Tray,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Search,
    Disk,
    Plugins,
    Tool(usize),
    Settings,
}
#[derive(Clone, Copy, PartialEq)]
pub enum DatePreset {
    Any,
    Today,
    Week,
    Month,
    Year,
}
#[derive(Clone, Copy, PartialEq)]
pub enum SizePreset {
    Any,
    Tiny,
    Medium,
    Large,
    Huge,
}
#[derive(Clone, Copy)]
pub enum FilterKey {
    Type(usize),
    Date,
    Size,
    Case,
    Path,
    Regex,
}
pub enum RowAct {
    Open(u32),
    Reveal(u32),
    CopyPath(u32),
    CopyName(u32),
    Exclude(u32),
    Plugin(u32, usize, usize),
}

#[derive(Clone, Copy, PartialEq)]
pub enum DiskView {
    Files,
    Folders,
    Map,
}

pub struct DiskState {
    pub scope: String,
    pub view: DiskView,
    pub slot: Arc<Mutex<Option<diskusage::Report>>>,
    pub report: Option<Arc<diskusage::Report>>,
    pub computing: bool,
    pub last_run: Instant,
    pub drives_slot: Arc<Mutex<Option<Vec<diskusage::DriveInfo>>>>,
    pub drives: Vec<diskusage::DriveInfo>,
    pub drives_loading: bool,
    pub selected: usize,
    pub hover_file: Option<u32>,
}

pub struct ToolState {
    pub sel: Vec<bool>,
    pub shared: cleaner::Shared,
    pub confirm_until: Option<Instant>,
    pub opened: Instant,
    pub last_mode: cleaner::Mode,
    pub burst: Option<Instant>,
}

fn midnight(days_back: i64) -> Option<u32> {
    let d = Local::now().date_naive() - chrono::Duration::days(days_back);
    let dt = d.and_hms_opt(0, 0, 0)?;
    Local.from_local_datetime(&dt).earliest().map(|t| t.timestamp().max(0) as u32)
}
pub fn parse_date(s: &str) -> Option<u32> {
    let d = chrono::NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok()?;
    let dt = d.and_hms_opt(0, 0, 0)?;
    Local.from_local_datetime(&dt).earliest().map(|t| t.timestamp().max(0) as u32)
}

impl DatePreset {
    pub const ALL: [DatePreset; 5] = [DatePreset::Any, DatePreset::Today, DatePreset::Week, DatePreset::Month, DatePreset::Year];
    pub fn label(self) -> &'static str {
        match self {
            DatePreset::Any => "Any time",
            DatePreset::Today => "Today",
            DatePreset::Week => "Past 7 days",
            DatePreset::Month => "Past 30 days",
            DatePreset::Year => "Past year",
        }
    }
    fn min(self) -> Option<u32> {
        midnight(match self {
            DatePreset::Any => return None,
            DatePreset::Today => 0,
            DatePreset::Week => 6,
            DatePreset::Month => 29,
            DatePreset::Year => 364,
        })
    }
}
impl SizePreset {
    pub const ALL: [SizePreset; 5] = [SizePreset::Any, SizePreset::Tiny, SizePreset::Medium, SizePreset::Large, SizePreset::Huge];
    pub fn label(self) -> &'static str {
        match self {
            SizePreset::Any => "Any size",
            SizePreset::Tiny => "Under 1 MB",
            SizePreset::Medium => "1 to 100 MB",
            SizePreset::Large => "100 MB to 1 GB",
            SizePreset::Huge => "Over 1 GB",
        }
    }
    fn range(self) -> (Option<u64>, Option<u64>) {
        const MB: u64 = 1 << 20;
        match self {
            SizePreset::Any => (None, None),
            SizePreset::Tiny => (None, Some(MB)),
            SizePreset::Medium => (Some(MB), Some(100 * MB)),
            SizePreset::Large => (Some(100 * MB), Some(1024 * MB)),
            SizePreset::Huge => (Some(1024 * MB), None),
        }
    }
}

pub fn sort_from(s: &str) -> Sort {
    match s {
        "name" => Sort::Name,
        "size" => Sort::Size,
        "date" => Sort::Date,
        _ => Sort::Relevance,
    }
}
pub fn sort_to(s: Sort) -> &'static str {
    match s {
        Sort::Relevance => "relevance",
        Sort::Name => "name",
        Sort::Size => "size",
        Sort::Date => "date",
    }
}

pub struct App {
    pub indexer: Indexer,
    pub search_tx: Sender<Query>,
    pub latest: Arc<Mutex<Option<Results>>>,
    pub cur: Results,
    pub last_q: Option<Query>,
    pub last_version: u64,
    pub last_search: Instant,

    pub query: String,
    pub types: [bool; 9],
    pub date: DatePreset,
    pub date_from: String,
    pub date_to: String,
    pub size: SizePreset,
    pub case: bool,
    pub path: bool,
    pub regex: bool,
    pub sort: Sort,
    pub terms: Vec<String>,

    pub filter_open: bool,
    pub filter_btn: Rect,
    pub filter_h: f32,
    pub filter_rect: Option<Rect>,

    pub selected: usize,
    pub scroll_y: f32,
    pub view_h: f32,
    pub force_scroll: Option<f32>,

    pub page: Page,
    pub skins: Vec<Skin>,
    pub theme: usize,
    pub applied_theme: usize,
    pub theme_anim: Option<(Instant, Pos2)>,
    pub plugins: Vec<Plugin>,
    pub plugin_errors: Vec<String>,
    pub css_defs: Vec<ThemeDef>,
    pub css_errors: Vec<String>,
    pub exclude_input: String,
    pub sysinfo: SysInfo,
    pub sysinfo_slot: Arc<Mutex<Option<SysInfo>>>,
    pub avatar: Option<TextureHandle>,
    pub avatar_slot: Arc<Mutex<Option<(usize, usize, Vec<u8>)>>>,
    pub tools: HashMap<String, ToolState>,
    pub signals: Receiver<instance::Signal>,
    pub update: update::Shared,
    pub install: install::Shared,
    pub install_prompt: bool,
    pub install_launched: bool,
    pub disk: DiskState,
    pub settings: Settings,
    pub saved_settings: Settings,
    pub last_save: Instant,

    pub phase: Phase,
    pub phase_start: Instant,
    pub allow_close: bool,
    pub tray: Option<tray::Tray>,
    pub toast: Option<(String, Instant)>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, listener: Option<TcpListener>) -> Self {
        let ctx = cc.egui_ctx.clone();
        if let Ok(handle) = cc.window_handle() {
            if let RawWindowHandle::Win32(win) = handle.as_raw() {
                native::set_hwnd(win.hwnd.get());
            }
        }
        seed::seed_defaults();
        update::cleanup_old();
        let settings = settings::load();
        let indexer = Indexer::new(settings::config_dir().join("index.bin"));
        let have_cache = indexer.load_cache();
        indexer.rescan(!have_cache, settings.excluded.clone());

        let (signal_tx, signals) = unbounded::<instance::Signal>();
        if let Some(listener) = listener {
            instance::listen(listener, signal_tx, ctx.clone());
        }

        let sysinfo_slot: Arc<Mutex<Option<SysInfo>>> = Arc::new(Mutex::new(None));
        {
            let (slot, ctx) = (sysinfo_slot.clone(), ctx.clone());
            std::thread::spawn(move || {
                *slot.lock() = Some(sysinfo::detect());
                ctx.request_repaint();
            });
        }
        let avatar_slot: Arc<Mutex<Option<(usize, usize, Vec<u8>)>>> = Arc::new(Mutex::new(None));
        {
            let (slot, ctx) = (avatar_slot.clone(), ctx.clone());
            std::thread::spawn(move || {
                *slot.lock() = sysinfo::load_avatar();
                ctx.request_repaint();
            });
        }
        let (css_defs, css_errors) = cssthemes::load_all();
        let update_state = update::new_shared();
        if settings.auto_update {
            let c = ctx.clone();
            let repaint: cleaner::Repaint = Arc::new(move || c.request_repaint());
            update::check(update_state.clone(), repaint, true, Duration::from_secs(4));
        }
        let install_prompt = cfg!(windows) && !install::is_installed() && !settings.install_prompt_dismissed;

        let latest: Arc<Mutex<Option<Results>>> = Arc::new(Mutex::new(None));
        let (tx, rx) = unbounded::<Query>();
        {
            let (index, latest, ctx) = (indexer.index.clone(), latest.clone(), ctx.clone());
            std::thread::spawn(move || {
                let mut prev: Option<(u64, Query, Arc<Vec<u32>>)> = None;
                while let Ok(mut q) = rx.recv() {
                    while let Ok(n) = rx.try_recv() {
                        q = n;
                    }
                    let res = {
                        let g = index.read();
                        let token = g.serial;
                        let cands = prev.as_ref().filter(|(t, pq, _)| *t == token && search::can_narrow(pq, &q)).map(|(_, _, h)| h.clone());
                        let r = search::run(&g, &q, cands.as_ref().map(|v| v.as_slice()));
                        prev = if r.error.is_none() { Some((token, q.clone(), r.hits.clone())) } else { None };
                        r
                    };
                    *latest.lock() = Some(res);
                    ctx.request_repaint();
                }
            });
        }

        let (plugins, plugin_errors) = plugins::load_all();
        let mut app = Self {
            indexer,
            search_tx: tx,
            latest,
            cur: Results::default(),
            last_q: None,
            last_version: u64::MAX,
            last_search: Instant::now(),
            query: String::new(),
            types: [false; 9],
            date: DatePreset::Any,
            date_from: String::new(),
            date_to: String::new(),
            size: SizePreset::Any,
            case: settings.case,
            path: settings.path,
            regex: settings.regex,
            sort: sort_from(&settings.sort),
            terms: vec![],
            filter_open: false,
            filter_btn: Rect::NOTHING,
            filter_h: 0.0,
            filter_rect: None,
            selected: 0,
            scroll_y: 0.0,
            view_h: 400.0,
            force_scroll: None,
            page: Page::Search,
            skins: SKINS.to_vec(),
            theme: 0,
            applied_theme: 0,
            theme_anim: None,
            plugins,
            plugin_errors,
            css_defs,
            css_errors,
            exclude_input: String::new(),
            sysinfo: SysInfo { user: sysinfo::username(), ..Default::default() },
            sysinfo_slot,
            avatar: None,
            avatar_slot,
            tools: HashMap::new(),
            signals,
            update: update_state,
            install: install::new_shared(),
            install_prompt,
            install_launched: false,
            disk: DiskState {
                scope: String::new(),
                view: DiskView::Files,
                slot: Arc::new(Mutex::new(None)),
                report: None,
                computing: false,
                last_run: Instant::now(),
                drives_slot: Arc::new(Mutex::new(None)),
                drives: Vec::new(),
                drives_loading: false,
                selected: 0,
                hover_file: None,
            },
            saved_settings: settings.clone(),
            settings,
            last_save: Instant::now(),
            phase: Phase::Splash,
            phase_start: Instant::now(),
            allow_close: false,
            tray: tray::create(&ctx, icon::rgba(32, [41, 121, 255], [8, 8, 11]), 32),
            toast: None,
        };
        if !app.settings.animations {
            app.phase = Phase::Running;
        }
        app.rebuild_skins();
        let want = app.settings.theme.clone();
        if let Some(i) = app.skins.iter().position(|s| s.name == want) {
            app.theme = i;
        }
        theme::apply(&ctx, &app.skins[app.theme]);
        app.applied_theme = app.theme;
        app
    }

    pub fn plugin_enabled(&self, p: &Plugin) -> bool {
        !self.settings.disabled_plugins.contains(&p.id)
    }
    pub fn reload_themes(&mut self) {
        let (defs, errors) = cssthemes::load_all();
        self.css_defs = defs;
        self.css_errors = errors;
        self.rebuild_skins();
    }
    pub fn reload_plugins(&mut self) {
        let (pl, errs) = plugins::load_all();
        self.plugins = pl;
        self.plugin_errors = errs;
        self.rebuild_skins();
    }
    pub fn rebuild_skins(&mut self) {
        let cur = self.skins.get(self.theme).map(|s| s.name).unwrap_or("Obsidian");
        let mut skins = SKINS.to_vec();
        for def in &self.css_defs {
            if let Some(s) = theme::from_def(def) {
                if !skins.iter().any(|x| x.name == s.name) {
                    skins.push(s);
                }
            }
        }
        for p in &self.plugins {
            if !self.plugin_enabled(p) {
                continue;
            }
            for t in &p.manifest.theme {
                if let Some(s) = theme::from_def(t) {
                    if !skins.iter().any(|x| x.name == s.name) {
                        skins.push(s);
                    }
                }
            }
        }
        match skins.iter().position(|s| s.name == cur) {
            Some(i) => {
                self.theme = i;
            }
            None => {
                self.theme = 0;
                self.applied_theme = usize::MAX;
            }
        }
        self.skins = skins;
    }

    pub fn set_phase(&mut self, p: Phase) {
        self.phase = p;
        self.phase_start = Instant::now();
        native::set_in_tray(p == Phase::InTray);
    }

    pub fn begin_close(&mut self, ctx: &Context, force: bool) {
        if !force && self.settings.close_to_tray && self.tray.is_some() {
            self.to_tray(ctx);
            return;
        }
        self.sync_settings(true);
        match self.phase {
            Phase::Closing => {}
            Phase::InTray => std::process::exit(0),
            _ => {
                if self.settings.animations {
                    self.set_phase(Phase::Closing);
                } else {
                    self.allow_close = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
    }
    pub fn to_tray(&mut self, ctx: &Context) {
        if self.tray.is_none() {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        } else if self.settings.animations {
            self.set_phase(Phase::ToTray);
        } else {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            self.set_phase(Phase::InTray);
        }
    }
    pub fn restore(&mut self, ctx: &Context) {
        if self.phase == Phase::ToTray {
            self.set_phase(Phase::Running);
            return;
        }
        if self.phase == Phase::InTray {
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            self.set_phase(if self.settings.animations { Phase::FromTray } else { Phase::Running });
        }
    }
    pub fn check_updates(&mut self, ctx: &Context) {
        let c = ctx.clone();
        let repaint: cleaner::Repaint = Arc::new(move || c.request_repaint());
        update::check(self.update.clone(), repaint, self.settings.auto_update, Duration::ZERO);
    }

    pub fn download_update(&mut self, ctx: &Context) {
        let status = self.update.lock().clone();
        if let update::UpdateStatus::Available(info) = status {
            let c = ctx.clone();
            let repaint: cleaner::Repaint = Arc::new(move || c.request_repaint());
            update::download_async(self.update.clone(), repaint, info);
        }
    }

    pub fn apply_update(&mut self) {
        let status = self.update.lock().clone();
        if let update::UpdateStatus::Ready(path, _) = status {
            self.sync_settings(true);
            match update::apply(&path) {
                Ok(()) => std::process::exit(0),
                Err(e) => *self.update.lock() = update::UpdateStatus::Error(e),
            }
        }
    }

    pub fn start_install(&mut self, ctx: &Context) {
        let c = ctx.clone();
        let repaint: cleaner::Repaint = Arc::new(move || c.request_repaint());
        install::start(self.install.clone(), repaint);
    }

    fn poll_install(&mut self, ctx: &Context) {
        let status = self.install.lock().clone();
        if let install::InstallStatus::Done(exe) = status {
            if !self.install_launched {
                self.install_launched = true;
                self.sync_settings(true);
                if install::launch_installed(&exe) {
                    std::process::exit(0);
                }
                self.toast = Some(("Installed. Start it from the desktop shortcut.".into(), Instant::now()));
                ctx.request_repaint();
            }
        }
    }

    pub fn rescan(&mut self) {
        self.indexer.rescan(false, self.settings.excluded.clone());
        self.last_version = u64::MAX;
        self.toast = Some(("Rescanning drives...".into(), Instant::now()));
    }

    pub fn exclude_path(&mut self, path: String) {
        let clean = path.trim().trim_matches('"').to_string();
        if clean.is_empty() {
            return;
        }
        let key = crate::index::norm_path(&clean);
        if self.settings.excluded.iter().any(|e| crate::index::norm_path(e) == key) {
            return;
        }
        self.settings.excluded.push(clean);
        self.rescan();
        self.toast = Some(("Folder excluded, re-indexing...".into(), Instant::now()));
    }
    pub fn remove_exclusion(&mut self, index: usize) {
        if index < self.settings.excluded.len() {
            self.settings.excluded.remove(index);
            self.rescan();
        }
    }

    pub fn sync_settings(&mut self, force: bool) {
        self.settings.theme = self.skins[self.theme].name.to_string();
        self.settings.case = self.case;
        self.settings.path = self.path;
        self.settings.regex = self.regex;
        self.settings.sort = sort_to(self.sort).to_string();
        if self.settings != self.saved_settings && (force || self.last_save.elapsed() > Duration::from_millis(600)) {
            settings::save(&self.settings);
            self.saved_settings = self.settings.clone();
            self.last_save = Instant::now();
        }
    }

    pub fn provider_hits(&self) -> Vec<(usize, usize, String)> {
        let q = self.query.trim_start();
        let Some((kw, rest)) = q.split_once(' ') else { return vec![] };
        if rest.trim().is_empty() {
            return vec![];
        }
        let mut v = vec![];
        for (pi, p) in self.plugins.iter().enumerate() {
            if !self.plugin_enabled(p) {
                continue;
            }
            for (qi, pr) in p.manifest.provider.iter().enumerate() {
                if !pr.keyword.is_empty() && pr.keyword.eq_ignore_ascii_case(kw) {
                    v.push((pi, qi, rest.trim().to_owned()));
                }
            }
        }
        v
    }

    pub fn build_query(&self) -> Query {
        let mut types = 0u16;
        for (i, c) in Cat::ALL.iter().enumerate() {
            if self.types[i] {
                types |= c.bit();
            }
        }
        let mut mtime_min = self.date.min();
        let mut mtime_max = None;
        if let Some(t) = parse_date(&self.date_from) {
            mtime_min = Some(t);
        }
        if let Some(t) = parse_date(&self.date_to) {
            mtime_max = Some(t.saturating_add(86_399));
        }
        let (size_min, size_max) = self.size.range();
        Query {
            text: if self.provider_hits().is_empty() { self.query.clone() } else { String::new() },
            types,
            case: self.case,
            path: self.path,
            regex: self.regex,
            sort: self.sort,
            mtime_min,
            mtime_max,
            size_min,
            size_max,
        }
    }

    pub fn dispatch_search(&mut self, ctx: &Context) {
        let q = self.build_query();
        let version = self.indexer.version.load(Ordering::SeqCst);
        let changed = self.last_q.as_ref() != Some(&q);
        let stale = version != self.last_version;
        if changed || (stale && self.last_search.elapsed() >= Duration::from_millis(150)) {
            if changed {
                self.selected = 0;
                self.force_scroll = Some(0.0);
                self.terms = search::display_terms(&self.query);
            }
            let _ = self.search_tx.send(q.clone());
            self.last_q = Some(q);
            self.last_version = version;
            self.last_search = Instant::now();
        } else if stale {
            ctx.request_repaint_after(Duration::from_millis(160));
        }
        if let Some(r) = self.latest.lock().take() {
            self.cur = r;
            if self.selected >= self.cur.hits.len() {
                self.selected = 0;
            }
        }
    }

    pub fn has_filters(&self) -> bool {
        self.types.iter().any(|&t| t) || self.date != DatePreset::Any || self.size != SizePreset::Any || !self.date_from.is_empty() || !self.date_to.is_empty()
    }
    pub fn active_filters(&self) -> Vec<(String, FilterKey)> {
        let mut v = vec![];
        for (i, c) in Cat::ALL.iter().enumerate() {
            if self.types[i] {
                v.push((c.label().to_string(), FilterKey::Type(i)));
            }
        }
        if !self.date_from.is_empty() || !self.date_to.is_empty() {
            v.push((format!("{} - {}", if self.date_from.is_empty() { "..." } else { &self.date_from }, if self.date_to.is_empty() { "..." } else { &self.date_to }), FilterKey::Date));
        } else if self.date != DatePreset::Any {
            v.push((self.date.label().to_string(), FilterKey::Date));
        }
        if self.size != SizePreset::Any {
            v.push((self.size.label().to_string(), FilterKey::Size));
        }
        if self.case {
            v.push(("Match case".into(), FilterKey::Case));
        }
        if self.path {
            v.push(("Match path".into(), FilterKey::Path));
        }
        if self.regex {
            v.push(("Regex".into(), FilterKey::Regex));
        }
        v
    }
    pub fn clear_filter(&mut self, k: FilterKey) {
        match k {
            FilterKey::Type(i) => self.types[i] = false,
            FilterKey::Date => {
                self.date = DatePreset::Any;
                self.date_from.clear();
                self.date_to.clear();
            }
            FilterKey::Size => self.size = SizePreset::Any,
            FilterKey::Case => self.case = false,
            FilterKey::Path => self.path = false,
            FilterKey::Regex => self.regex = false,
        }
    }
    pub fn reset_filters(&mut self) {
        self.types = [false; 9];
        self.date = DatePreset::Any;
        self.date_from.clear();
        self.date_to.clear();
        self.size = SizePreset::Any;
        self.case = false;
        self.path = false;
        self.regex = false;
        self.sort = Sort::Relevance;
    }

    pub fn selected_id(&self) -> Option<u32> {
        self.cur.hits.get(self.selected).copied()
    }
    pub fn do_action(&mut self, ctx: &Context, a: RowAct) {
        let index = self.indexer.index.clone();
        let g = index.read();
        let valid = |id: u32| (id as usize) < g.entries.len();
        match a {
            RowAct::Open(id) if valid(id) => {
                let _ = open::that_detached(g.full_path(id));
            }
            RowAct::Reveal(id) if valid(id) => crate::ui_search::reveal(&g.full_path(id)),
            RowAct::CopyPath(id) if valid(id) => {
                ctx.copy_text(g.full_path(id));
                self.toast = Some(("Path copied".into(), Instant::now()));
            }
            RowAct::CopyName(id) if valid(id) => {
                let e = &g.entries[id as usize];
                ctx.copy_text(String::from_utf8_lossy(g.name(e)).into_owned());
                self.toast = Some(("Name copied".into(), Instant::now()));
            }
            RowAct::Exclude(id) if valid(id) => {
                let e = &g.entries[id as usize];
                let target = if e.cat == Cat::Folder { g.full_path(id) } else { g.dirs[e.dir as usize].to_string() };
                drop(g);
                self.exclude_path(target);
            }
            RowAct::Plugin(id, pi, ai) if valid(id) => {
                if let Some(a) = self.plugins.get(pi).and_then(|p| p.manifest.action.get(ai)) {
                    plugins::run_action(a, &g.full_path(id));
                }
            }
            _ => {}
        }
    }
}

impl eframe::App for App {
    fn clear_color(&self, _v: &Visuals) -> [f32; 4] {
        Rgba::TRANSPARENT.to_array()
    }

    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        if self.applied_theme != self.theme {
            theme::apply(ctx, &self.skins[self.theme]);
            if self.settings.animations && self.phase == Phase::Running {
                let sr = ctx.screen_rect();
                let origin = ctx.input(|i| i.pointer.latest_pos()).filter(|p| sr.contains(*p)).unwrap_or(sr.center());
                self.theme_anim = Some((Instant::now(), origin));
            }
            self.applied_theme = self.theme;
        }
        let th = self.skins[self.theme];

        if let Some(info) = self.sysinfo_slot.lock().take() {
            self.sysinfo = info;
        }
        if self.avatar.is_none() {
            if let Some((w, h, rgba)) = self.avatar_slot.lock().take() {
                self.avatar = Some(ctx.load_texture("avatar", ColorImage::from_rgba_unmultiplied([w, h], &rgba), TextureOptions::LINEAR));
            }
        }
        self.poll_install(ctx);
        let signals: Vec<instance::Signal> = self.signals.try_iter().collect();
        for signal in signals {
            match signal {
                instance::Signal::Show => {
                    if self.phase == Phase::InTray {
                        self.restore(ctx);
                    } else {
                        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                        ctx.send_viewport_cmd(ViewportCommand::Focus);
                    }
                }
                instance::Signal::Quit => self.begin_close(ctx, true),
            }
        }

        let msgs = self.tray.as_ref().map(|t| t.poll()).unwrap_or_default();
        for m in msgs {
            match m {
                tray::TrayMsg::Show => self.restore(ctx),
                tray::TrayMsg::Quit => self.begin_close(ctx, true),
            }
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.begin_close(ctx, true);
        }

        let el = self.phase_start.elapsed().as_secs_f32();
        match self.phase {
            Phase::Splash if el >= SPLASH => self.set_phase(Phase::Running),
            Phase::Closing if el >= CLOSE_DUR => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            Phase::ToTray if el >= TRAY_DUR => {
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                self.set_phase(Phase::InTray);
            }
            Phase::FromTray if el >= FROM_DUR => self.set_phase(Phase::Running),
            _ => {}
        }
        let el = self.phase_start.elapsed().as_secs_f32();

        match self.phase {
            Phase::Running => {
                if self.indexer.scanning.load(Ordering::Relaxed) {
                    ctx.request_repaint_after(Duration::from_millis(50));
                }
            }
            Phase::InTray => ctx.request_repaint_after(Duration::from_millis(100)),
            _ => ctx.request_repaint(),
        }
        if self.theme_anim.is_some() {
            ctx.request_repaint();
        }

        if self.phase != Phase::InTray {
            self.dispatch_search(ctx);
            self.sync_settings(false);
        }

        let full = ctx.screen_rect();
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let rounding = if maximized { 0.0 } else { 14.0 };

        let (draw_ui, overlay, shape): (bool, f32, Option<(Anim, f32)>) = match self.phase {
            Phase::Splash | Phase::Running => (true, 0.0, None),
            Phase::Closing => {
                let p = (el / CLOSE_DUR).min(1.0);
                if p < 0.2 { (true, p / 0.2, None) } else { (false, 0.0, Some((Anim::Crt, (p - 0.2) / 0.8))) }
            }
            Phase::ToTray => {
                let p = (el / TRAY_DUR).min(1.0);
                if p < 0.2 { (true, p / 0.2, None) } else { (false, 0.0, Some((Anim::Tray, (p - 0.2) / 0.8))) }
            }
            Phase::FromTray => {
                let p = (el / FROM_DUR).min(1.0);
                if p < 0.78 { (false, 0.0, Some((Anim::Tray, 1.0 - p / 0.78))) } else { (true, 1.0 - (p - 0.78) / 0.22, None) }
            }
            Phase::InTray => (false, 0.0, None),
        };

        if let Some((kind, t)) = shape {
            CentralPanel::default().frame(Frame::none()).show(ctx, |_| {});
            crate::ui_chrome::draw_shape(ctx, &th, full, kind, t);
        } else if draw_ui {
            self.draw_main(ctx, &th, matches!(self.phase, Phase::Splash | Phase::Running), full, rounding);
            if overlay > 0.0 {
                let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("overlay")));
                p.rect_filled(full.shrink(0.5), rounding, fade(th.bg, overlay));
            }
        } else {
            CentralPanel::default().frame(Frame::none()).show(ctx, |_| {});
        }

        if self.phase == Phase::Splash {
            let a = 1.0 - ease_out(((el - (SPLASH - SPLASH_FADE)) / SPLASH_FADE).clamp(0.0, 1.0));
            self.draw_splash(ctx, &th, full, rounding, el, a);
        }
        self.draw_theme_splash(ctx, &th, full);
    }
}
