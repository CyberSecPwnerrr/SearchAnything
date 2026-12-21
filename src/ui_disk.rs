use crate::{
    app::*,
    diskusage::{self, DriveInfo},
    icons,
    index::Cat,
    theme::Skin,
    ui_pages::heading,
    widgets::*,
};
use eframe::egui::*;
use std::{
    path::Path,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

fn worst(row: &[f32], sum: f32, short: f32) -> f32 {
    let max = row.iter().cloned().fold(0.0, f32::max);
    let min = row.iter().cloned().fold(f32::MAX, f32::min);
    let s2 = short * short;
    ((s2 * max) / (sum * sum)).max((sum * sum) / (s2 * min))
}

pub fn squarify(sizes: &[f32], rect: Rect) -> Vec<Rect> {
    let total: f32 = sizes.iter().sum();
    if total <= 0.0 || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return vec![];
    }
    let scale = rect.width() * rect.height() / total;
    let areas: Vec<f32> = sizes.iter().map(|s| s * scale).collect();
    let mut out = Vec::with_capacity(areas.len());
    let mut free = rect;
    let mut i = 0;
    while i < areas.len() {
        let short = free.width().min(free.height());
        let mut end = i + 1;
        let mut sum = areas[i];
        let mut best = worst(&areas[i..end], sum, short);
        while end < areas.len() {
            let next = sum + areas[end];
            let w = worst(&areas[i..=end], next, short);
            if w <= best {
                best = w;
                sum = next;
                end += 1;
            } else {
                break;
            }
        }
        if free.width() >= free.height() {
            let col_w = (sum / free.height()).max(0.0);
            let mut y = free.top();
            for a in &areas[i..end] {
                let h = a / col_w.max(0.0001);
                out.push(Rect::from_min_size(pos2(free.left(), y), vec2(col_w, h)));
                y += h;
            }
            free.min.x += col_w;
        } else {
            let row_h = (sum / free.width()).max(0.0);
            let mut x = free.left();
            for a in &areas[i..end] {
                let w = a / row_h.max(0.0001);
                out.push(Rect::from_min_size(pos2(x, free.top()), vec2(w, row_h)));
                x += w;
            }
            free.min.y += row_h;
        }
        i = end;
    }
    out
}

fn usage_color(th: &Skin, frac: f32) -> (Color32, Color32) {
    if frac >= 0.90 {
        (Color32::from_rgb(248, 113, 113), Color32::from_rgb(239, 68, 68))
    } else if frac >= 0.75 {
        (Color32::from_rgb(251, 191, 36), Color32::from_rgb(245, 158, 11))
    } else {
        (th.accent, th.accent2)
    }
}

fn parent_of(scope: &str) -> Option<String> {
    let trimmed = scope.trim_end_matches(['\\', '/']);
    let parent = Path::new(trimmed).parent()?;
    let text = parent.to_string_lossy().into_owned();
    if text.is_empty() {
        return None;
    }
    Some(text)
}

impl App {
    fn disk_tick(&mut self, ctx: &Context) {
        if let Some(drives) = self.disk.drives_slot.lock().take() {
            self.disk.drives = drives;
            self.disk.drives_loading = false;
            if self.disk.scope.is_empty() {
                if let Some(first) = self.disk.drives.first() {
                    self.disk.scope = first.root.clone();
                }
            }
        }
        if self.disk.drives.is_empty() && !self.disk.drives_loading {
            self.disk.drives_loading = true;
            let (slot, c) = (self.disk.drives_slot.clone(), ctx.clone());
            thread::spawn(move || {
                *slot.lock() = Some(diskusage::drives());
                c.request_repaint();
            });
        }
        if self.disk.scope.is_empty() {
            if let Some(root) = self.indexer.roots.first() {
                self.disk.scope = root.to_string_lossy().into_owned();
            }
        }
        if let Some(report) = self.disk.slot.lock().take() {
            self.disk.report = Some(Arc::new(report));
            self.disk.computing = false;
        }
        let serial = self.indexer.index.read().serial;
        let needs = match &self.disk.report {
            Some(r) => r.scope != self.disk.scope || (r.serial != serial && self.disk.last_run.elapsed() > Duration::from_millis(1500)),
            None => true,
        };
        if needs && !self.disk.computing && !self.disk.scope.is_empty() {
            self.disk.computing = true;
            self.disk.last_run = Instant::now();
            let (index, slot, scope, c) = (self.indexer.index.clone(), self.disk.slot.clone(), self.disk.scope.clone(), ctx.clone());
            thread::spawn(move || {
                let report = {
                    let guard = index.read();
                    diskusage::analyze(&guard, &scope, 400, 250)
                };
                *slot.lock() = Some(report);
                c.request_repaint();
            });
        }
        if self.disk.computing || self.indexer.scanning.load(std::sync::atomic::Ordering::Relaxed) {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn drive_card(&mut self, ctx: &Context, ui: &mut Ui, th: &Skin, drive: &DriveInfo, index: usize) {
        let (rect, resp) = ui.allocate_exact_size(vec2(268.0, 118.0), Sense::click());
        let active = self.disk.scope.to_lowercase().starts_with(&drive.root.to_lowercase());
        let hv = ctx.animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
        let sel = ctx.animate_bool_with_time(resp.id.with("s"), active, 0.18);
        let p = ui.painter().clone();
        p.rect(rect, 20.0, mix(th.panel, th.elevated, hv * 0.6), Stroke::new(1.0 + sel, mix(th.border, th.accent, sel.max(hv * 0.5))));
        let frac = ctx.animate_value_with_time(Id::new(("drive_frac", index)), drive.used_frac(), 0.7);
        let (c0, c1) = usage_color(th, drive.used_frac());
        icons::disk(&p, pos2(rect.left() + 32.0, rect.top() + 32.0), 26.0, mix(th.sub, c0, 0.7));
        let name = if drive.label.trim().is_empty() { drive.root.clone() } else { format!("{} ({})", drive.label.trim(), drive.root.trim_end_matches(['\\', '/'])) };
        let g = ctx.fonts(|f| f.layout(name, FontId::proportional(15.0), th.text, rect.width() - 110.0));
        p.galley(pos2(rect.left() + 56.0, rect.top() + 16.0), g, th.text);
        p.text(pos2(rect.left() + 56.0, rect.top() + 42.0), Align2::LEFT_CENTER, &drive.kind, FontId::proportional(11.5), th.sub);
        p.text(pos2(rect.right() - 18.0, rect.top() + 28.0), Align2::RIGHT_CENTER, format!("{:.0}%", drive.used_frac() * 100.0), FontId::proportional(20.0), c0);
        let track = Rect::from_min_size(pos2(rect.left() + 18.0, rect.top() + 62.0), vec2(rect.width() - 36.0, 10.0));
        p.rect_filled(track, 5.0, fade(th.border, 0.9));
        if frac > 0.003 {
            let w = (track.width() * frac).max(10.0);
            p.rect_filled(Rect::from_min_size(track.min, vec2(w, 10.0)), 5.0, mix(c0, c1, frac));
        }
        let almost = drive.used_frac() >= 0.90;
        p.text(
            pos2(rect.left() + 18.0, rect.bottom() - 20.0),
            Align2::LEFT_CENTER,
            format!("{} free of {}", human(drive.free), human(drive.total)),
            FontId::proportional(12.5),
            if almost { c0 } else { th.sub },
        );
        if almost {
            p.text(pos2(rect.right() - 18.0, rect.bottom() - 20.0), Align2::RIGHT_CENTER, "Almost full", FontId::proportional(12.0), c0);
        }
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            self.disk.scope = drive.root.clone();
            self.disk.selected = 0;
        }
    }

    pub fn page_disk(&mut self, ctx: &Context, ui: &mut Ui, th: &Skin) {
        self.disk_tick(ctx);
        let mut action: Option<RowAct> = None;
        let mut new_scope: Option<String> = None;
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            heading(ui, th, "Disk usage", "See which drives are filling up and which files and folders take the most space.");
            ui.horizontal(|ui| {
                ui.label(RichText::new("DRIVES").size(12.0).strong().color(th.sub));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if button(ui, th, "Refresh").clicked() {
                        self.disk.drives.clear();
                        self.disk.report = None;
                    }
                });
            });
            ui.add_space(6.0);
            let drives = self.disk.drives.clone();
            if drives.is_empty() {
                ui.label(RichText::new("Reading drives...").color(th.sub));
            }
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(14.0, 14.0);
                for (i, d) in drives.iter().enumerate() {
                    self.drive_card(ctx, ui, th, d, i);
                }
            });
            ui.add_space(16.0);

            let scope = self.disk.scope.clone();
            ui.horizontal(|ui| {
                ui.label(RichText::new("SCOPE").size(12.0).strong().color(th.sub));
                ui.label(RichText::new(&scope).size(14.0).color(th.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if let Some(parent) = parent_of(&scope) {
                        if button(ui, th, "Up one level").clicked() {
                            new_scope = Some(parent);
                        }
                    }
                });
            });
            ui.add_space(8.0);

            let report = self.disk.report.clone();
            let working = self.disk.computing || report.as_ref().map(|r| r.scope != scope).unwrap_or(true);
            let Some(report) = report else {
                ui.label(RichText::new("Analyzing...").color(th.accent));
                return;
            };
            let mut summary = format!("{} in {} files", human(report.bytes), fmt_num(report.files as usize));
            if let Some(d) = drives.iter().find(|d| scope.to_lowercase() == d.root.to_lowercase()) {
                summary.push_str(&format!("  ·  {} used on the drive", human(d.used())));
            }
            summary.push_str(&format!("  ·  analyzed in {}", fmt_time(report.ms)));
            if working || self.indexer.scanning.load(std::sync::atomic::Ordering::Relaxed) {
                summary.push_str("  ·  updating...");
            }
            ui.label(RichText::new(summary).size(13.0).color(th.sub));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                for (view, label) in [(DiskView::Files, "Largest files"), (DiskView::Folders, "Folders"), (DiskView::Map, "Treemap")] {
                    if pill(ui, th, label, self.disk.view == view).clicked() {
                        self.disk.view = view;
                    }
                }
            });
            ui.add_space(10.0);

            let height = 470.0;
            let (card, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
            ui.painter().rect(card, 22.0, th.panel, Stroke::new(1.0, th.border));
            let index = self.indexer.index.clone();
            let idx = index.read();
            let max_size = report.top_files.first().map(|f| f.1).unwrap_or(1).max(1);
            match self.disk.view {
                DiskView::Files => {
                    let inner = card.shrink2(vec2(8.0, 8.0));
                    ui.allocate_new_ui(UiBuilder::new().max_rect(inner), |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let rows = report.top_files.len();
                        if rows == 0 {
                            ui.label(RichText::new("No files found in this scope yet.").color(th.sub));
                            return;
                        }
                        ScrollArea::vertical().max_height(inner.height()).auto_shrink([false, false]).show_rows(ui, 54.0, rows, |ui, range| {
                            for i in range {
                                let (id, size) = report.top_files[i];
                                let Some(e) = idx.entries.get(id as usize) else {
                                    ui.allocate_space(vec2(1.0, 54.0));
                                    continue;
                                };
                                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::click());
                                let p = ui.painter_at(rect);
                                let sel = i == self.disk.selected;
                                if sel {
                                    p.rect_filled(rect.shrink2(vec2(2.0, 2.0)), 12.0, fade(th.accent, 0.14));
                                } else if resp.hovered() {
                                    p.rect_filled(rect.shrink2(vec2(2.0, 2.0)), 12.0, fade(th.hover, 0.7));
                                }
                                let name = String::from_utf8_lossy(idx.name(e)).into_owned();
                                let ext = name.rsplit_once('.').map(|x| x.1.to_lowercase()).unwrap_or_default();
                                icons::file(&p, pos2(rect.left() + 34.0, rect.center().y), 32.0, e.cat, &ext);
                                let text_w = (rect.width() - 400.0).max(120.0);
                                let g = ctx.fonts(|f| f.layout(name.clone(), FontId::proportional(15.0), th.text, text_w));
                                p.galley(pos2(rect.left() + 64.0, rect.top() + 9.0), g, th.text);
                                let dir = idx.dirs[e.dir as usize].to_string();
                                let pg = ctx.fonts(|f| f.layout(dir, FontId::proportional(12.0), th.sub, text_w));
                                p.galley(pos2(rect.left() + 64.0, rect.top() + 30.0), pg, th.sub);
                                let right = rect.right() - 18.0;
                                p.text(pos2(right, rect.center().y), Align2::RIGHT_CENTER, human(size), FontId::proportional(14.0), th.text);
                                p.text(pos2(right - 90.0, rect.center().y), Align2::RIGHT_CENTER, format!("{:.1}%", size as f64 * 100.0 / report.bytes.max(1) as f64), FontId::proportional(12.0), th.sub);
                                let bar = Rect::from_min_size(pos2(right - 250.0, rect.center().y - 3.0), vec2(140.0, 6.0));
                                p.rect_filled(bar, 3.0, fade(th.border, 0.9));
                                let frac = size as f32 / max_size as f32;
                                p.rect_filled(Rect::from_min_size(bar.min, vec2((bar.width() * frac).max(6.0), 6.0)), 3.0, mix(th.accent, th.accent2, frac));
                                if resp.clicked() || resp.secondary_clicked() {
                                    self.disk.selected = i;
                                }
                                if resp.double_clicked() {
                                    action = Some(RowAct::Open(id));
                                }
                                resp.context_menu(|ui| {
                                    if ui.button("Open").clicked() { action = Some(RowAct::Open(id)); ui.close_menu(); }
                                    if ui.button("Open containing folder").clicked() { action = Some(RowAct::Reveal(id)); ui.close_menu(); }
                                    if ui.button("Copy full path").clicked() { action = Some(RowAct::CopyPath(id)); ui.close_menu(); }
                                    ui.separator();
                                    if ui.button("Exclude containing folder from index").clicked() { action = Some(RowAct::Exclude(id)); ui.close_menu(); }
                                });
                            }
                        });
                    });
                }
                DiskView::Folders => {
                    let inner = card.shrink2(vec2(8.0, 8.0));
                    ui.allocate_new_ui(UiBuilder::new().max_rect(inner), |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let mut rows: Vec<(String, String, u64, u64, bool)> = Vec::new();
                        if report.direct_bytes > 0 {
                            rows.push(("Files directly in this folder".into(), String::new(), report.direct_bytes, report.direct_files, false));
                        }
                        for f in &report.folders {
                            rows.push((f.name.clone(), f.path.clone(), f.bytes, f.files, true));
                        }
                        if rows.is_empty() {
                            ui.label(RichText::new("No folders found in this scope yet.").color(th.sub));
                            return;
                        }
                        let max_bytes = rows.iter().map(|r| r.2).max().unwrap_or(1).max(1);
                        ScrollArea::vertical().max_height(inner.height()).auto_shrink([false, false]).show_rows(ui, 54.0, rows.len(), |ui, range| {
                            for i in range {
                                let (name, path, bytes, files, clickable) = &rows[i];
                                let sense = if *clickable { Sense::click() } else { Sense::hover() };
                                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), sense);
                                let p = ui.painter_at(rect);
                                if resp.hovered() && *clickable {
                                    p.rect_filled(rect.shrink2(vec2(2.0, 2.0)), 12.0, fade(th.hover, 0.7));
                                }
                                icons::folder(&p, pos2(rect.left() + 34.0, rect.center().y), 32.0);
                                let text_w = (rect.width() - 420.0).max(120.0);
                                let g = ctx.fonts(|f| f.layout(name.clone(), FontId::proportional(15.0), th.text, text_w));
                                p.galley(pos2(rect.left() + 64.0, rect.top() + 9.0), g, th.text);
                                p.text(pos2(rect.left() + 64.0, rect.top() + 36.0), Align2::LEFT_CENTER, format!("{} files", fmt_num(*files as usize)), FontId::proportional(12.0), th.sub);
                                let right = rect.right() - 18.0;
                                p.text(pos2(right, rect.center().y), Align2::RIGHT_CENTER, human(*bytes), FontId::proportional(14.0), th.text);
                                p.text(pos2(right - 90.0, rect.center().y), Align2::RIGHT_CENTER, format!("{:.1}%", *bytes as f64 * 100.0 / report.bytes.max(1) as f64), FontId::proportional(12.0), th.sub);
                                let bar = Rect::from_min_size(pos2(right - 250.0, rect.center().y - 3.0), vec2(140.0, 6.0));
                                p.rect_filled(bar, 3.0, fade(th.border, 0.9));
                                let frac = *bytes as f32 / max_bytes as f32;
                                p.rect_filled(Rect::from_min_size(bar.min, vec2((bar.width() * frac).max(6.0), 6.0)), 3.0, mix(th.accent, th.accent2, frac));
                                if *clickable && resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                    new_scope = Some(path.clone());
                                }
                            }
                        });
                    });
                }
                DiskView::Map => {
                    let area = card.shrink(10.0);
                    let sizes: Vec<f32> = report.top_files.iter().map(|f| f.1 as f32).collect();
                    let cells = squarify(&sizes, area);
                    let p = ui.painter_at(card);
                    for (i, cell) in cells.iter().enumerate() {
                        let (id, size) = report.top_files[i];
                        let Some(e) = idx.entries.get(id as usize) else { continue };
                        let name = String::from_utf8_lossy(idx.name(e)).into_owned();
                        let rect = cell.shrink(0.8);
                        if rect.width() < 1.0 || rect.height() < 1.0 {
                            continue;
                        }
                        let resp = ui.interact(rect, Id::new(("treemap", i)), Sense::click());
                        let base = mix(icons::cat_color(e.cat), th.bg, 0.45);
                        let fill = if resp.hovered() { mix(base, Color32::WHITE, 0.25) } else { base };
                        p.rect_filled(rect, 4.0, fill);
                        if rect.width() > 84.0 && rect.height() > 36.0 {
                            let cp = ui.painter_at(rect.shrink(2.0));
                            cp.text(rect.min + vec2(7.0, 6.0), Align2::LEFT_TOP, &name, FontId::proportional(12.0), Color32::WHITE);
                            cp.text(rect.min + vec2(7.0, 22.0), Align2::LEFT_TOP, human(size), FontId::proportional(11.0), Color32::from_white_alpha(190));
                        }
                        let resp = resp.on_hover_text(format!("{}\n{}\n{}", name, idx.dirs[e.dir as usize], human(size))).on_hover_cursor(CursorIcon::PointingHand);
                        if resp.double_clicked() {
                            action = Some(RowAct::Open(id));
                        }
                        resp.context_menu(|ui| {
                            if ui.button("Open").clicked() { action = Some(RowAct::Open(id)); ui.close_menu(); }
                            if ui.button("Open containing folder").clicked() { action = Some(RowAct::Reveal(id)); ui.close_menu(); }
                            if ui.button("Copy full path").clicked() { action = Some(RowAct::CopyPath(id)); ui.close_menu(); }
                            ui.separator();
                            if ui.button("Exclude containing folder from index").clicked() { action = Some(RowAct::Exclude(id)); ui.close_menu(); }
                        });
                    }
                    if cells.is_empty() {
                        ui.painter().text(card.center(), Align2::CENTER_CENTER, "No files to draw yet", FontId::proportional(15.0), th.sub);
                    }
                }
            }
            drop(idx);
            ui.add_space(8.0);
            if self.disk.view == DiskView::Map {
                ui.horizontal_wrapped(|ui| {
                    for c in Cat::ALL.iter().filter(|c| **c != Cat::Folder) {
                        let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                        ui.painter().rect_filled(r, 3.0, mix(icons::cat_color(*c), th.bg, 0.45));
                        ui.label(RichText::new(c.label()).size(12.0).color(th.sub));
                        ui.add_space(8.0);
                    }
                });
            }
            ui.label(RichText::new("Sizes come from the live search index, so they update as the index does. Folders you excluded are not counted.").size(12.0).color(th.sub));
            ui.add_space(16.0);
        });
        if let Some(scope) = new_scope {
            self.disk.scope = scope;
            self.disk.selected = 0;
        }
        if let Some(a) = action {
            self.do_action(ctx, a);
        }
    }
}
