
use crate::{app::*, icons, index::Cat, plugins, search::Sort, theme::Skin, widgets::*};
use eframe::egui::*;
use std::sync::atomic::Ordering;
use std::time::Duration;

const ROW_H: f32 = 52.0;

pub fn reveal(path: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("explorer").raw_arg(format!("/select,\"{path}\"")).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").args(["-R", path]).spawn();
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        if let Some(parent) = std::path::Path::new(path).parent() {
            let _ = open::that_detached(parent);
        }
    }
}

fn name_job(name: &str, terms: &[String], font: FontId, col: Color32, hl: Color32, max_w: f32) -> text::LayoutJob {
    let mut job = text::LayoutJob::default();
    job.wrap = text::TextWrapping { max_width: max_w, max_rows: 1, break_anywhere: true, ..Default::default() };
    let mut mark = vec![false; name.len()];
    if name.is_ascii() {
        let lc = name.to_ascii_lowercase();
        for t in terms {
            if t.is_empty() || !t.is_ascii() {
                continue;
            }
            let mut start = 0;
            while let Some(p) = lc[start..].find(t.as_str()) {
                for m in &mut mark[start + p..start + p + t.len()] {
                    *m = true;
                }
                start += p + t.len();
            }
        }
    }
    let mut i = 0;
    while i < name.len() {
        let m = mark[i];
        let mut j = i;
        while j < name.len() && mark[j] == m {
            j += 1;
        }
        job.append(&name[i..j], 0.0, TextFormat { font_id: font.clone(), color: if m { hl } else { col }, ..Default::default() });
        i = j;
    }
    job
}

fn section(ui: &mut Ui, th: &Skin, t: &str) {
    ui.add_space(2.0);
    ui.label(RichText::new(t.to_uppercase()).size(11.0).strong().color(th.sub));
    ui.add_space(3.0);
}

impl App {
    pub fn handle_keys(&mut self, ctx: &Context) {
        if self.page != Page::Search {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                self.page = Page::Search;
            }
            return;
        }
        let provider = self.provider_hits();
        let n = if provider.is_empty() { self.cur.hits.len() } else { provider.len() };
        let (down, up, pgdn, pgup, ctrl_enter, enter, esc, f5, ctrl_t, ctrl_f, ctrl_shift_c) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::PageDown),
                i.consume_key(Modifiers::NONE, Key::PageUp),
                i.consume_key(Modifiers::COMMAND, Key::Enter),
                i.consume_key(Modifiers::NONE, Key::Enter),
                i.consume_key(Modifiers::NONE, Key::Escape),
                i.consume_key(Modifiers::NONE, Key::F5),
                i.consume_key(Modifiers::COMMAND, Key::T),
                i.consume_key(Modifiers::COMMAND, Key::F),
                i.consume_key(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::C),
            )
        });
        let old = self.selected;
        if n > 0 {
            if down { self.selected = (self.selected + 1).min(n - 1); }
            if up { self.selected = self.selected.saturating_sub(1); }
            if pgdn { self.selected = (self.selected + 10).min(n - 1); }
            if pgup { self.selected = self.selected.saturating_sub(10); }
        }
        if self.selected != old {
            let top = self.selected as f32 * ROW_H;
            if top < self.scroll_y {
                self.force_scroll = Some(top);
            } else if top + ROW_H > self.scroll_y + self.view_h {
                self.force_scroll = Some(top + ROW_H - self.view_h);
            }
        }
        if !provider.is_empty() {
            if enter {
                if let Some((pi, qi, rest)) = provider.get(self.selected) {
                    plugins::run_provider(&self.plugins[*pi].manifest.provider[*qi], rest);
                }
            }
        } else if let Some(id) = self.selected_id() {
            if ctrl_enter { self.do_action(ctx, RowAct::Reveal(id)); }
            else if enter { self.do_action(ctx, RowAct::Open(id)); }
            if ctrl_shift_c { self.do_action(ctx, RowAct::CopyPath(id)); }
        }
        if ctrl_f { self.filter_open = !self.filter_open; }
        if esc {
            if self.filter_open { self.filter_open = false; }
            else if !self.query.is_empty() { self.query.clear(); }
            else { self.to_tray(ctx); }
        }
        if f5 { self.rescan(); }
        if ctrl_t {
            self.theme = (self.theme + 1) % self.skins.len();
        }
        if !self.filter_open {
            ctx.memory_mut(|m| m.request_focus(Id::new("search_box")));
        }
    }

    pub fn page_search(&mut self, ctx: &Context, ui: &mut Ui, th: &Skin) {
        self.search_bar(ctx, ui, th);
        let chips = self.active_filters();
        if !chips.is_empty() {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for (label, key) in chips {
                    if chip(ui, th, &label).clicked() {
                        self.clear_filter(key);
                    }
                }
            });
        }
        ui.add_space(14.0);
        let providers = self.provider_hits();
        if !providers.is_empty() {
            self.provider_list(ui, th, &providers);
        } else if self.query.trim().is_empty() && !self.has_filters() {
            self.dashboard(ctx, ui, th);
        } else {
            self.results_card(ctx, ui, th);
        }
        self.filter_dropdown(ctx, th);
    }

    fn search_bar(&mut self, ctx: &Context, ui: &mut Ui, th: &Skin) {
        let search_id = Id::new("search_box");
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
        let focused = ctx.memory(|m| m.has_focus(search_id));
        let ft = ctx.animate_bool_with_time(Id::new("search_focus"), focused, 0.2);
        let p = ui.painter().clone();
        for k in (1..=4).rev() {
            p.rect_stroke(rect.expand(k as f32 * 2.0), 20.0 + k as f32 * 2.0, Stroke::new(2.0, fade(th.accent, ft * 0.07)));
        }
        p.rect(rect, 18.0, th.panel, Stroke::new(1.3, mix(th.border, th.accent, ft)));
        paint_magnifier(&p, pos2(rect.left() + 32.0, rect.center().y), 26.0, mix(th.sub, th.accent, ft), 2.3, 1.0);
        let cy = rect.center().y;
        let mut x = rect.right() - 14.0;

        if icon_btn(ui, th, Id::new("btn_gear"), pos2(x - 19.0, cy), 40.0, self.page == Page::Settings, "Settings & themes", icons::gear).clicked() {
            self.page = Page::Settings;
            self.filter_open = false;
        }
        x -= 48.0;
        let fc = pos2(x - 19.0, cy);
        self.filter_btn = Rect::from_center_size(fc, vec2(40.0, 40.0));
        let nact = self.active_filters().len();
        let resp = icon_btn(ui, th, Id::new("btn_filter"), fc, 40.0, self.filter_open || nact > 0, "Filters (Ctrl+F)", icons::filter);
        if nact > 0 {
            p.circle_filled(fc + vec2(13.0, -13.0), 8.0, th.accent);
            p.text(fc + vec2(13.0, -13.0), Align2::CENTER_CENTER, nact.to_string(), FontId::proportional(10.5), Color32::WHITE);
        }
        if resp.clicked() {
            self.filter_open = !self.filter_open;
        }
        x -= 52.0;
        p.line_segment([pos2(x + 4.0, cy - 15.0), pos2(x + 4.0, cy + 15.0)], Stroke::new(1.0, th.border));
        x -= 10.0;

        if self.cur.ms > 0.0 {
            let (num, unit) = time_parts(self.cur.ms);
            let g = p.layout_no_wrap(format!("{num} {unit}"), FontId::proportional(13.0), th.accent);
            let w = g.size().x + 36.0;
            let b = Rect::from_min_size(pos2(x - w, cy - 12.0), vec2(w, 24.0));
            p.rect(b, 12.0, fade(th.accent, 0.12), Stroke::new(1.0, fade(th.accent, 0.45)));
            icons::bolt(&p, pos2(b.left() + 14.0, cy), 13.0, th.accent);
            p.galley(pos2(b.left() + 25.0, cy - g.size().y / 2.0), g, th.accent);
            ui.interact(b, Id::new("time_badge"), Sense::hover()).on_hover_text("How long the last search took");
            x -= w + 10.0;
        }
        if !self.cur.hits.is_empty() {
            let g = p.layout_no_wrap(format!("{} results", fmt_num(self.cur.hits.len())), FontId::proportional(13.0), th.sub);
            let w = g.size().x;
            p.galley(pos2(x - w, cy - g.size().y / 2.0), g, th.sub);
            x -= w + 12.0;
        }
        if !self.query.is_empty() {
            let cr = Rect::from_center_size(pos2(x - 10.0, cy), vec2(26.0, 26.0));
            let r = ui.interact(cr, Id::new("clear_btn"), Sense::click());
            let hv = ctx.animate_bool_with_time(r.id, r.hovered(), 0.12);
            p.circle_filled(cr.center(), 11.0, fade(th.hover, hv));
            let s = Stroke::new(1.5, mix(th.sub, th.text, hv));
            let c = cr.center();
            p.line_segment([c + vec2(-4.0, -4.0), c + vec2(4.0, 4.0)], s);
            p.line_segment([c + vec2(-4.0, 4.0), c + vec2(4.0, -4.0)], s);
            if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.query.clear();
            }
            x -= 34.0;
        }

        let te_rect = Rect::from_min_max(pos2(rect.left() + 62.0, rect.top() + 8.0), pos2((x - 6.0).max(rect.left() + 200.0), rect.bottom() - 8.0));
        ui.put(
            te_rect,
            TextEdit::singleline(&mut self.query)
                .id(search_id)
                .frame(false)
                .hint_text(RichText::new("Search files and folders...").color(th.sub))
                .font(FontId::proportional(21.0))
                .desired_width(te_rect.width()),
        );

        if self.indexer.scanning.load(Ordering::Relaxed) {
            let t = ctx.input(|i| i.time) as f32;
            let sx = rect.left() + 24.0 + (t * 0.7).fract() * (rect.width() - 48.0 + 160.0) - 160.0;
            let seg = Rect::from_min_max(pos2(sx.max(rect.left() + 24.0), rect.bottom() - 2.0), pos2((sx + 160.0).min(rect.right() - 24.0), rect.bottom()));
            if seg.width() > 0.0 {
                p.rect_filled(seg, 1.0, th.accent);
            }
        }
    }

    fn dashboard(&mut self, ctx: &Context, ui: &mut Ui, th: &Skin) {
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let (n, dirs) = {
                let g = self.indexer.index.read();
                (g.entries.len(), g.dirs.len())
            };
            let scanning = self.indexer.scanning.load(Ordering::Relaxed);
            ui.label(RichText::new("Search anything.").size(40.0).strong());
            ui.label(RichText::new(format!("{} files and folders indexed. Start typing to search instantly.", fmt_num(n))).size(15.0).color(th.sub));
            ui.add_space(18.0);

            let gap = 16.0;
            let w = ((ui.available_width() - gap * 3.0) / 4.0).floor();
            let live_ms = if scanning { self.indexer.scan_started.lock().elapsed().as_millis() as f32 } else { self.indexer.scan_ms.load(Ordering::Relaxed) as f32 };
            let (st_val, st_unit) = if self.cur.ms > 0.0 { time_parts(self.cur.ms) } else { ("-".into(), "") };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                self.gauge_card(ctx, ui, th, w, "g1", icons::database, "Files", "Indexed on all drives", &fmt_compact(n), "", "Items", (n as f32 / 3.0e6).min(1.0));
                self.gauge_card(ctx, ui, th, w, "g2", icons::bolt, "Speed", "Time of last search", &st_val, st_unit, "Search time", (self.cur.ms / 40.0).min(1.0));
                self.gauge_card(ctx, ui, th, w, "g3", icons::clock, "Indexing", if scanning { "Scanning now..." } else { "Last full scan" }, &format!("{:.1}", live_ms / 1000.0), "s", "Index time", (live_ms / 30_000.0).min(1.0));
                self.gauge_card(ctx, ui, th, w, "g4", icons::folder_outline, "Folders", "Directories tracked", &fmt_compact(dirs), "", "Folders", (dirs as f32 / 400_000.0).min(1.0));
            });
            ui.add_space(20.0);

            let tw = ((ui.available_width() - gap) / 2.0).floor();
            let mut go: Option<u8> = None;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if self.tile(ui, th, tw, icons::refresh, "Rescan drives", "Rebuild the index (F5)").clicked() { go = Some(0); }
                if self.tile(ui, th, tw, icons::filter, "Filters", "Type, date, size and more (Ctrl+F)").clicked() { go = Some(1); }
            });
            ui.add_space(gap);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if self.tile(ui, th, tw, icons::plug, "Plugins", "Actions, providers and themes").clicked() { go = Some(2); }
                if self.tile(ui, th, tw, icons::gear, "Settings & themes", "Colors, behavior and index").clicked() { go = Some(3); }
            });
            match go {
                Some(0) => self.rescan(),
                Some(1) => self.filter_open = true,
                Some(2) => self.page = Page::Plugins,
                Some(3) => self.page = Page::Settings,
                _ => {}
            }
            ui.add_space(8.0);
            ui.label(RichText::new("Tip: try   ext:png   \"exact phrase\"   folder:   project\\src   or a plugin keyword like  g rust").size(12.5).color(th.sub));
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn gauge_card(&self, ctx: &Context, ui: &mut Ui, th: &Skin, w: f32, idn: &str, icon: fn(&Painter, Pos2, f32, Color32), title: &str, sub: &str, value: &str, unit: &str, label: &str, fill: f32) {
        let (rect, _) = ui.allocate_exact_size(vec2(w, 236.0), Sense::hover());
        let p = ui.painter().clone();
        p.rect(rect, 22.0, th.panel, Stroke::new(1.0, th.border));
        let c = pos2(rect.center().x, rect.bottom() - 70.0);
        glow_in(&p, pos2(c.x, rect.bottom() - 6.0), w * 0.62, fade(th.accent, 0.34), rect.shrink(1.0), 21.0);
        let ib = Rect::from_min_size(rect.min + vec2(18.0, 18.0), vec2(40.0, 40.0));
        p.rect(ib, 12.0, th.elevated, Stroke::new(1.0, fade(th.border, 0.8)));
        icon(&p, ib.center(), 22.0, th.text);
        p.text(rect.min + vec2(20.0, 76.0), Align2::LEFT_CENTER, title, FontId::proportional(20.0), th.text);
        p.text(rect.min + vec2(20.0, 98.0), Align2::LEFT_CENTER, sub, FontId::proportional(12.5), th.sub);

        let f = ctx.animate_value_with_time(Id::new(("gauge", idn)), fill, 0.7);
        let r = (w * 0.30).min(70.0);
        let n = 34;
        for i in 0..n {
            let frac = i as f32 / (n - 1) as f32;
            let a = (160.0 + 220.0 * frac).to_radians();
            let d = vec2(a.cos(), a.sin());
            let lit = frac <= f;
            let (r0, wd, col) = if lit { (r * 0.76, 2.4, mix(th.accent, th.accent2, frac)) } else { (r * 0.86, 1.5, fade(th.sub, 0.35)) };
            p.line_segment([c + d * r0, c + d * r], Stroke::new(wd, col));
        }
        let vg = p.layout_no_wrap(value.to_owned(), FontId::proportional(30.0), th.text);
        let ug = p.layout_no_wrap(unit.to_owned(), FontId::proportional(13.0), th.sub);
        let total = vg.size().x + if unit.is_empty() { 0.0 } else { 4.0 + ug.size().x };
        let x0 = c.x - total / 2.0;
        let vh = vg.size().y;
        let vw = vg.size().x;
        p.galley(pos2(x0, c.y - vh / 2.0 - 4.0), vg, th.text);
        if !unit.is_empty() {
            p.galley(pos2(x0 + vw + 4.0, c.y - vh / 2.0 + 4.0), ug, th.sub);
        }
        p.text(pos2(c.x, c.y + 20.0), Align2::CENTER_CENTER, label, FontId::proportional(12.5), th.sub);
    }

    fn tile(&self, ui: &mut Ui, th: &Skin, w: f32, icon: fn(&Painter, Pos2, f32, Color32), title: &str, sub: &str) -> Response {
        let (rect, resp) = ui.allocate_exact_size(vec2(w, 70.0), Sense::click());
        let hv = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.14);
        let p = ui.painter();
        p.rect(rect, 18.0, mix(th.panel, th.elevated, hv), Stroke::new(1.0, mix(th.border, th.accent, hv * 0.7)));
        icon(p, pos2(rect.left() + 38.0, rect.center().y), 24.0, mix(th.text, th.accent, hv));
        p.text(pos2(rect.left() + 74.0, rect.center().y - 10.0), Align2::LEFT_CENTER, title, FontId::proportional(15.5), th.text);
        p.text(pos2(rect.left() + 74.0, rect.center().y + 11.0), Align2::LEFT_CENTER, sub, FontId::proportional(12.5), th.sub);
        let cc = pos2(rect.right() - 34.0, rect.center().y);
        p.circle(cc, 17.0, th.elevated, Stroke::new(1.0, mix(th.border, th.accent, hv)));
        icons::chevron(p, cc, 18.0, th.text);
        resp.on_hover_cursor(CursorIcon::PointingHand)
    }

    fn provider_list(&mut self, ui: &mut Ui, th: &Skin, hits: &[(usize, usize, String)]) {
        for (i, (pi, qi, rest)) in hits.iter().enumerate() {
            let pr = self.plugins[*pi].manifest.provider[*qi].clone();
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 64.0), Sense::click());
            let sel = i == self.selected;
            let hv = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
            let p = ui.painter();
            p.rect(rect, 18.0, if sel { fade(th.accent, 0.12) } else { mix(th.panel, th.elevated, hv) }, Stroke::new(1.0, if sel { th.accent } else { th.border }));
            icons::globe(p, pos2(rect.left() + 36.0, rect.center().y), 28.0, th.accent);
            p.text(pos2(rect.left() + 72.0, rect.center().y - 9.0), Align2::LEFT_CENTER, format!("Search {} for \"{}\"", pr.name, rest), FontId::proportional(16.0), th.text);
            p.text(pos2(rect.left() + 72.0, rect.center().y + 12.0), Align2::LEFT_CENTER, format!("Plugin: {}  ·  keyword \"{}\"  ·  Enter to open", self.plugins[*pi].manifest.name, pr.keyword), FontId::proportional(12.0), th.sub);
            if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                plugins::run_provider(&pr, rest);
            }
            ui.add_space(8.0);
        }
    }

    fn results_card(&mut self, ctx: &Context, ui: &mut Ui, th: &Skin) {
        let avail = ui.available_rect_before_wrap();
        ui.painter().rect(avail, 22.0, th.panel, Stroke::new(1.0, th.border));
        let inner = avail.shrink2(vec2(6.0, 8.0));
        let index = self.indexer.index.clone();
        let mut action: Option<RowAct> = None;
        let toast = self.toast.as_ref().filter(|t| t.1.elapsed() < Duration::from_millis(1800)).map(|t| t.0.clone());

        ui.allocate_new_ui(UiBuilder::new().max_rect(inner), |ui| {
            let idx = index.read();
            let n = self.cur.hits.len();
            let (hr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
            let wide = hr.width() > 760.0;
            {
                let hp = ui.painter();
                let f = FontId::proportional(11.5);
                hp.text(pos2(hr.left() + 70.0, hr.center().y), Align2::LEFT_CENTER, "NAME", f.clone(), th.sub);
                if wide {
                    hp.text(pos2(hr.right() - 16.0 - 150.0, hr.center().y), Align2::RIGHT_CENTER, "SIZE", f.clone(), th.sub);
                    hp.text(pos2(hr.right() - 16.0, hr.center().y), Align2::RIGHT_CENTER, "MODIFIED", f, th.sub);
                }
                hp.line_segment([pos2(hr.left() + 10.0, hr.bottom()), pos2(hr.right() - 10.0, hr.bottom())], Stroke::new(1.0, fade(th.border, 0.8)));
            }
            if n == 0 {
                let c = ui.available_rect_before_wrap().center();
                let p = ui.painter();
                let (t1, t2) = match &self.cur.error {
                    Some(e) => (e.clone(), String::new()),
                    None => ("No results".to_owned(), "Check the spelling or loosen the filters".to_owned()),
                };
                paint_magnifier(p, c - vec2(0.0, 40.0), 56.0, fade(th.accent, 0.3), 3.0, 1.0);
                p.text(c + vec2(0.0, 12.0), Align2::CENTER_CENTER, t1, FontId::proportional(18.0), th.text);
                p.text(c + vec2(0.0, 38.0), Align2::CENTER_CENTER, t2, FontId::proportional(13.0), th.sub);
                return;
            }

            let footer_h = 30.0;
            let list_h = (ui.available_height() - footer_h).max(60.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut sa = ScrollArea::vertical().max_height(list_h).auto_shrink([false, false]);
            if let Some(off) = self.force_scroll.take() {
                sa = sa.vertical_scroll_offset(off);
            }
            let hits = self.cur.hits.clone();
            let terms = &self.terms;
            let selected = &mut self.selected;
            let plugs = &self.plugins;
            let disabled = &self.settings.disabled_plugins;
            let out = sa.show_rows(ui, ROW_H, n, |ui, range| {
                for i in range {
                    let id = hits[i];
                    let Some(e) = idx.entries.get(id as usize) else {
                        ui.allocate_space(vec2(1.0, ROW_H));
                        continue;
                    };
                    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
                    let p = ui.painter_at(rect);
                    let sel = i == *selected;
                    let inner = rect.shrink2(vec2(4.0, 2.0));
                    if sel {
                        p.rect_filled(inner, 12.0, fade(th.accent, 0.14));
                        p.rect_filled(Rect::from_min_size(inner.min + vec2(3.0, 12.0), vec2(3.0, inner.height() - 24.0)), 2.0, th.accent);
                    } else if resp.hovered() {
                        p.rect_filled(inner, 12.0, fade(th.hover, 0.7));
                    }
                    let name = String::from_utf8_lossy(idx.name(e)).into_owned();
                    let dir = &idx.dirs[e.dir as usize];
                    let ext = name.rsplit_once('.').map(|x| x.1.to_lowercase()).unwrap_or_default();
                    icons::file(&p, pos2(rect.left() + 38.0, rect.center().y), 34.0, e.cat, &ext);

                    let text_w = rect.width() - 84.0 - if wide { 290.0 } else { 20.0 };
                    let g = ui.fonts(|f| f.layout_job(name_job(&name, terms, FontId::proportional(15.5), th.text, th.accent, text_w)));
                    p.galley(rect.min + vec2(68.0, 7.0), g, th.text);
                    let pg = ui.fonts(|f| f.layout_job(name_job(dir, &[], FontId::proportional(12.0), th.sub, th.sub, text_w)));
                    p.galley(rect.min + vec2(68.0, 29.0), pg, th.sub);
                    if wide {
                        let right = rect.right() - 20.0;
                        p.text(pos2(right, rect.center().y), Align2::RIGHT_CENTER, fmt_date(e.mtime), FontId::proportional(12.5), th.sub);
                        if e.cat != Cat::Folder {
                            p.text(pos2(right - 150.0, rect.center().y), Align2::RIGHT_CENTER, human(e.size), FontId::proportional(12.5), th.sub);
                        }
                    }
                    if resp.clicked() || resp.secondary_clicked() {
                        *selected = i;
                    }
                    if resp.double_clicked() {
                        action = Some(RowAct::Open(id));
                    }
                    let is_dir = e.cat == Cat::Folder;
                    resp.context_menu(|ui| {
                        if ui.button("Open").clicked() { action = Some(RowAct::Open(id)); ui.close_menu(); }
                        if ui.button("Open containing folder").clicked() { action = Some(RowAct::Reveal(id)); ui.close_menu(); }
                        ui.separator();
                        if ui.button("Copy full path").clicked() { action = Some(RowAct::CopyPath(id)); ui.close_menu(); }
                        if ui.button("Copy name").clicked() { action = Some(RowAct::CopyName(id)); ui.close_menu(); }
                        ui.separator();
                        if ui.button(if is_dir { "Exclude this folder from index" } else { "Exclude containing folder from index" }).clicked() { action = Some(RowAct::Exclude(id)); ui.close_menu(); }
                        let mut first = true;
                        for (pi, pl) in plugs.iter().enumerate() {
                            if disabled.contains(&pl.id) { continue; }
                            for (ai, a) in pl.manifest.action.iter().enumerate() {
                                if !a.applies(is_dir, &ext) { continue; }
                                if first { ui.separator(); first = false; }
                                if ui.button(&a.name).clicked() { action = Some(RowAct::Plugin(id, pi, ai)); ui.close_menu(); }
                            }
                        }
                    });
                }
            });
            self.scroll_y = out.state.offset.y;
            self.view_h = out.inner_rect.height();

            let (fr, _) = ui.allocate_exact_size(vec2(ui.available_width(), footer_h), Sense::hover());
            let fp = ui.painter();
            let left = match toast {
                Some(t) => t,
                None => hits.get(self.selected).map(|&id| idx.full_path(id)).unwrap_or_default(),
            };
            fp.text(pos2(fr.left() + 16.0, fr.center().y), Align2::LEFT_CENTER, left, FontId::proportional(12.0), th.sub);
            if fr.width() > 820.0 {
                fp.text(pos2(fr.right() - 16.0, fr.center().y), Align2::RIGHT_CENTER, "Enter open  ·  Ctrl+Enter reveal  ·  Ctrl+Shift+C copy path  ·  right-click for more", FontId::proportional(12.0), th.sub);
            }
        });
        let _ = ctx;
        if let Some(a) = action {
            self.do_action(ctx, a);
        }
    }

    pub fn filter_dropdown(&mut self, ctx: &Context, th: &Skin) {
        let t = ctx.animate_bool_with_time(Id::new("fd_anim"), self.filter_open, 0.24);
        if t <= 0.002 {
            self.filter_rect = None;
            return;
        }
        let e = ease_out(t);
        let w = 700.0;
        let btn = self.filter_btn;
        let x = (btn.right() - w).max(240.0);
        let y = btn.bottom() + 10.0 - (1.0 - e) * 18.0;
        let reveal_h = self.filter_h.max(140.0) * e + 30.0;
        let clip = Rect::from_min_size(pos2(x - 60.0, btn.bottom()), vec2(w + 120.0, reveal_h + 70.0));

        let presets: Vec<(String, String)> = self
            .plugins
            .iter()
            .filter(|p| self.plugin_enabled(p))
            .flat_map(|p| p.manifest.filter.iter().map(|f| (f.name.clone(), f.query.clone())))
            .collect();
        let mut preset_pick: Option<String> = None;
        let mut reset = false;

        let out = Area::new(Id::new("filter_dd")).order(Order::Foreground).fixed_pos(pos2(x, y)).show(ctx, |ui| {
            if e < 0.999 {
                ui.set_clip_rect(clip);
            }
            ui.set_opacity(e);
            Frame::none()
                .fill(th.panel)
                .stroke(Stroke::new(1.0, th.border))
                .rounding(Rounding::same(22.0))
                .inner_margin(Margin::same(22.0))
                .shadow(Shadow { offset: vec2(0.0, 14.0), blur: 36.0, spread: 0.0, color: Color32::from_black_alpha(150) })
                .show(ui, |ui| {
                    ui.set_width(w - 44.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Filters").size(18.0).strong());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.add(Label::new(RichText::new("Reset all").size(13.0).color(th.accent)).sense(Sense::click())).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                reset = true;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.columns(3, |cols| {
                        {
                            let ui = &mut cols[0];
                            section(ui, th, "File type");
                            for (i, c) in Cat::ALL.iter().enumerate() {
                                checkbox(ui, th, &mut self.types[i], c.label());
                            }
                            ui.add_space(8.0);
                            section(ui, th, "Options");
                            checkbox(ui, th, &mut self.case, "Match case");
                            checkbox(ui, th, &mut self.path, "Match folder path");
                            checkbox(ui, th, &mut self.regex, "Regular expression");
                        }
                        {
                            let ui = &mut cols[1];
                            section(ui, th, "Date modified");
                            for d in DatePreset::ALL {
                                if radio(ui, th, self.date == d && self.date_from.is_empty() && self.date_to.is_empty(), d.label()).clicked() {
                                    self.date = d;
                                    self.date_from.clear();
                                    self.date_to.clear();
                                }
                            }
                            ui.add_space(4.0);
                            for (buf, hint) in [(&mut self.date_from, "From  YYYY-MM-DD"), (&mut self.date_to, "To  YYYY-MM-DD")] {
                                let bad = !buf.is_empty() && parse_date(buf).is_none();
                                ui.add(TextEdit::singleline(buf).hint_text(hint).desired_width(ui.available_width() - 6.0).text_color(if bad { Color32::from_rgb(248, 113, 113) } else { th.text }));
                            }
                            ui.add_space(8.0);
                            section(ui, th, "Sort by");
                            for (s, l) in [(Sort::Relevance, "Best match"), (Sort::Name, "Name"), (Sort::Size, "Largest first"), (Sort::Date, "Newest first")] {
                                if radio(ui, th, self.sort == s, l).clicked() {
                                    self.sort = s;
                                }
                            }
                        }
                        {
                            let ui = &mut cols[2];
                            section(ui, th, "Size");
                            for s in SizePreset::ALL {
                                if radio(ui, th, self.size == s, s.label()).clicked() {
                                    self.size = s;
                                }
                            }
                            if !presets.is_empty() {
                                ui.add_space(8.0);
                                section(ui, th, "Plugin presets");
                                ui.horizontal_wrapped(|ui| {
                                    for (name, q) in &presets {
                                        let g = ui.painter().layout_no_wrap(name.clone(), FontId::proportional(12.5), th.accent);
                                        let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 20.0, 26.0), Sense::click());
                                        let hv = ctx.animate_bool_with_time(resp.id, resp.hovered(), 0.12);
                                        ui.painter().rect(r, 13.0, fade(th.accent, 0.10 + 0.12 * hv), Stroke::new(1.0, fade(th.accent, 0.5)));
                                        ui.painter().galley(pos2(r.left() + 10.0, r.center().y - g.size().y / 2.0), g, th.accent);
                                        if resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(q.as_str()).clicked() {
                                            preset_pick = Some(q.clone());
                                        }
                                    }
                                });
                            }
                        }
                    });
                });
        });
        let r = out.response.rect;
        self.filter_h = r.height();
        self.filter_rect = Some(r);

        if reset {
            self.reset_filters();
        }
        if let Some(q) = preset_pick {
            self.query = q;
            self.filter_open = false;
        }
        if self.filter_open && ctx.input(|i| i.pointer.any_pressed()) {
            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                if !r.contains(pos) && !self.filter_btn.contains(pos) {
                    self.filter_open = false;
                }
            }
        }
    }
}
