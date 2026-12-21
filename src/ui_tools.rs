use crate::{
    app::*,
    cleaner::{self, Mode, Progress, Status, TaskState},
    plugins::{TaskDef, ToolDef},
    sysinfo,
    theme::Skin,
    ui_pages::{card, heading},
    widgets::*,
};
use eframe::egui::*;
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    sync::Arc,
    time::{Duration, Instant},
};

fn one_line(text: &str, font: FontId, color: Color32, width: f32) -> text::LayoutJob {
    let mut job = text::LayoutJob::single_section(text.to_owned(), TextFormat { font_id: font, color, ..Default::default() });
    job.wrap = text::TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, ..Default::default() };
    job
}

fn spinner(p: &Painter, c: Pos2, r: f32, t: f32, color: Color32, width: f32) {
    for k in 0..12 {
        let a0 = t * 5.0 - k as f32 * 0.09;
        let a1 = a0 + 0.09;
        let pts = vec![pos2(c.x + a0.cos() * r, c.y + a0.sin() * r), pos2(c.x + a1.cos() * r, c.y + a1.sin() * r)];
        p.add(Shape::line(pts, Stroke::new(width, fade(color, 1.0 - k as f32 / 12.0))));
    }
}

fn paint_ring(ctx: &Context, p: &Painter, th: &Skin, rect: Rect, pr: &Progress, key: &str, burst: Option<Instant>) {
    p.rect(rect, 22.0, th.panel, Stroke::new(1.0, th.border));
    let running = matches!(pr.mode, Mode::Scanning | Mode::Cleaning);
    let c = rect.center() - vec2(0.0, 8.0);
    let r = (rect.width().min(rect.height()) * 0.31).min(78.0);
    glow_in(p, c, r * 2.0, fade(th.accent, if running { 0.30 } else { 0.14 }), rect.shrink(1.0), 21.0);
    let frac = match pr.mode {
        Mode::Idle => 0.0,
        Mode::ScanDone | Mode::CleanDone => 1.0,
        _ => (pr.done as f32 + 0.5) / pr.total.max(1) as f32,
    };
    let shown = ctx.animate_value_with_time(Id::new(("ring_frac", key)), frac, 0.45);
    p.circle_stroke(c, r, Stroke::new(10.0, fade(th.border, 0.9)));
    let n = 120;
    let upto = (shown.clamp(0.0, 1.0) * n as f32) as usize;
    for i in 0..upto {
        let a0 = -FRAC_PI_2 + i as f32 / n as f32 * TAU;
        let a1 = -FRAC_PI_2 + (i as f32 + 1.4) / n as f32 * TAU;
        let col = mix(th.accent, th.accent2, i as f32 / n as f32);
        p.add(Shape::line(vec![pos2(c.x + a0.cos() * r, c.y + a0.sin() * r), pos2(c.x + a1.cos() * r, c.y + a1.sin() * r)], Stroke::new(10.0, col)));
    }
    let t = ctx.input(|i| i.time) as f32;
    if running {
        spinner(p, c, r + 16.0, t, th.accent2, 3.0);
    }
    let (value, label) = match pr.mode {
        Mode::Idle => (0u64, "Ready to scan"),
        Mode::Scanning => (pr.found, "Scanning..."),
        Mode::ScanDone => (pr.found, "Can be freed"),
        Mode::Cleaning => (pr.freed, "Cleaning..."),
        Mode::CleanDone => (pr.freed, "Freed"),
    };
    let animated = ctx.animate_value_with_time(Id::new(("ring_val", key)), value as f32, 0.6);
    p.text(c - vec2(0.0, 4.0), Align2::CENTER_CENTER, human(animated as u64), FontId::proportional(26.0), th.text);
    p.text(c + vec2(0.0, 20.0), Align2::CENTER_CENTER, label, FontId::proportional(12.5), th.sub);
    if running {
        p.text(pos2(c.x, rect.bottom() - 22.0), Align2::CENTER_CENTER, format!("{} / {} tasks", pr.done, pr.total), FontId::proportional(12.5), th.sub);
    }
    if let Some(start) = burst {
        let el = start.elapsed().as_secs_f32();
        if el < 1.8 {
            for k in 0..3 {
                let tt = ((el - k as f32 * 0.18) / 1.2).clamp(0.0, 1.0);
                p.circle_stroke(c, r + 10.0 + ease_out(tt) * 130.0, Stroke::new(3.5 * (1.0 - tt), fade(mix(th.accent, th.accent2, k as f32 / 2.0), 1.0 - tt)));
            }
            let tt = (el / 1.4).clamp(0.0, 1.0);
            for i in 0..28 {
                let a = i as f32 / 28.0 * TAU + (i as f32 * 1.3).sin() * 0.2;
                let d = r + 8.0 + ease_out(tt) * (70.0 + (i % 5) as f32 * 12.0);
                p.circle_filled(pos2(c.x + a.cos() * d, c.y + a.sin() * d), (2.0 + (i % 3) as f32 * 1.6) * (1.0 - tt), fade(if i % 2 == 0 { th.accent } else { th.accent2 }, 1.0 - tt));
            }
            ctx.request_repaint();
        }
    }
}

fn task_row(ctx: &Context, ui: &mut Ui, th: &Skin, key: Id, task: &TaskDef, state: &TaskState, checked: &mut bool, max_bytes: u64, running: bool, mode: Mode) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::click());
    let hv = ctx.animate_bool_with_time(key.with("h"), resp.hovered() && !running, 0.12);
    let p = ui.painter().clone();
    p.rect_filled(rect.shrink2(vec2(2.0, 1.0)), 12.0, fade(th.hover, hv * 0.6));
    let t = ctx.animate_bool_with_time(key.with("c"), *checked, 0.15);
    let bx = Rect::from_center_size(pos2(rect.left() + 26.0, rect.center().y), vec2(20.0, 20.0));
    p.rect(bx, 6.0, mix(th.elevated, th.accent, t), Stroke::new(1.3, mix(th.border, th.accent, t)));
    if t > 0.02 {
        let (a, b, c) = (bx.min + vec2(5.0, 10.5), bx.min + vec2(8.6, 14.0), bx.min + vec2(15.0, 6.2));
        let s = Stroke::new(2.0, Color32::WHITE);
        p.line_segment([a, a.lerp(b, (t * 2.0).min(1.0))], s);
        if t > 0.5 {
            p.line_segment([b, b.lerp(c, (t - 0.5) * 2.0)], s);
        }
    }
    let right = rect.right() - 20.0;
    let bar_w = 130.0;
    let bar_x1 = right - 34.0;
    let bar_x0 = bar_x1 - bar_w;
    let name_rect = p.text(pos2(rect.left() + 50.0, rect.center().y - 10.0), Align2::LEFT_CENTER, &task.name, FontId::proportional(15.0), th.text);
    if task.admin {
        let b = Rect::from_min_size(pos2(name_rect.right() + 8.0, rect.center().y - 19.0), vec2(42.0, 17.0));
        p.rect(b, 8.0, fade(Color32::from_rgb(245, 158, 11), 0.15), Stroke::new(1.0, fade(Color32::from_rgb(245, 158, 11), 0.6)));
        p.text(b.center(), Align2::CENTER_CENTER, "ADMIN", FontId::proportional(9.5), Color32::from_rgb(245, 158, 11));
    }
    let desc_w = (bar_x0 - 24.0 - (rect.left() + 50.0)).max(60.0);
    let desc = ctx.fonts(|f| f.layout_job(one_line(&task.description, FontId::proportional(12.0), th.sub, desc_w)));
    p.galley(pos2(rect.left() + 50.0, rect.center().y + 3.0), desc, th.sub);

    let frac = if max_bytes == 0 { 0.0 } else { (state.bytes as f32 / max_bytes as f32).clamp(0.0, 1.0) };
    let shown = ctx.animate_value_with_time(key.with("b"), frac, 0.5);
    let track = Rect::from_min_size(pos2(bar_x0, rect.center().y + 12.0), vec2(bar_w, 5.0));
    p.rect_filled(track, 3.0, fade(th.border, 0.9));
    if shown > 0.005 {
        p.rect_filled(Rect::from_min_size(track.min, vec2((bar_w * shown).max(5.0), 5.0)), 3.0, mix(th.accent, th.accent2, shown));
    }
    let label = match (state.status, mode) {
        (Status::Done, Mode::CleanDone) => format!("freed {}", human(state.freed)),
        (Status::Pending, _) if state.bytes == 0 => "-".to_string(),
        _ => human(state.bytes),
    };
    let label_col = if matches!((state.status, mode), (Status::Done, Mode::CleanDone)) { Color32::from_rgb(52, 211, 153) } else { th.sub };
    p.text(pos2(bar_x1, rect.center().y - 8.0), Align2::RIGHT_CENTER, label, FontId::proportional(12.5), label_col);

    let ic = pos2(right - 8.0, rect.center().y);
    let time = ctx.input(|i| i.time) as f32;
    match state.status {
        Status::Running => spinner(&p, ic, 8.0, time, th.accent, 2.4),
        Status::Done => {
            let green = Color32::from_rgb(52, 211, 153);
            p.circle_stroke(ic, 9.0, Stroke::new(1.5, fade(green, 0.5)));
            p.add(Shape::line(vec![ic + vec2(-4.0, 0.5), ic + vec2(-1.2, 3.4), ic + vec2(4.4, -3.2)], Stroke::new(2.0, green)));
        }
        Status::Skipped => {
            let amber = Color32::from_rgb(245, 158, 11);
            p.circle_stroke(ic, 9.0, Stroke::new(1.5, fade(amber, 0.5)));
            p.line_segment([ic + vec2(-4.0, 0.0), ic + vec2(4.0, 0.0)], Stroke::new(2.0, amber));
        }
        Status::Failed => {
            let red = Color32::from_rgb(248, 113, 113);
            p.circle_stroke(ic, 9.0, Stroke::new(1.5, fade(red, 0.5)));
            p.line_segment([ic + vec2(-3.5, -3.5), ic + vec2(3.5, 3.5)], Stroke::new(2.0, red));
            p.line_segment([ic + vec2(-3.5, 3.5), ic + vec2(3.5, -3.5)], Stroke::new(2.0, red));
        }
        Status::Pending => {}
    }
    if !state.note.is_empty() {
        resp.clone().on_hover_text(&state.note);
    }
    let clicked = resp.on_hover_cursor(CursorIcon::PointingHand).clicked() && !running;
    if clicked {
        *checked = !*checked;
    }
    clicked
}

impl App {
    fn launch_tool(&mut self, ctx: &Context, tool: &ToolDef, id: &str, mode: Mode, sel: &[bool], vis: &[usize]) {
        let jobs: Vec<(usize, TaskDef)> = vis.iter().copied().filter(|&i| sel[i]).map(|i| (i, tool.task[i].clone())).collect();
        if jobs.is_empty() {
            return;
        }
        let Some(state) = self.tools.get(id) else { return };
        let c = ctx.clone();
        let repaint: cleaner::Repaint = Arc::new(move || c.request_repaint());
        cleaner::start(mode, jobs, self.sysinfo.clone(), state.shared.clone(), repaint);
    }

    pub fn page_tool(&mut self, ctx: &Context, ui: &mut Ui, th: &Skin, pi: usize) {
        let Some(plugin) = self.plugins.get(pi).cloned() else {
            self.page = Page::Plugins;
            return;
        };
        let Some(tool) = plugin.manifest.tool.clone() else {
            self.page = Page::Plugins;
            return;
        };
        let id = plugin.id.clone();
        let fresh = self.tools.get(&id).map(|t| t.sel.len() != tool.task.len()).unwrap_or(true);
        if fresh {
            let initial = tool.preset.first().map(|p| p.tasks.clone()).unwrap_or_default();
            let sel = tool.task.iter().map(|t| initial.contains(&t.id)).collect();
            self.tools.insert(
                id.clone(),
                ToolState { sel, shared: cleaner::new_shared(tool.task.len()), confirm_until: None, opened: Instant::now(), last_mode: Mode::Idle, burst: None },
            );
        }
        let info = self.sysinfo.clone();
        let vis: Vec<usize> = (0..tool.task.len()).filter(|&i| cleaner::applicable(&tool.task[i], &info)).collect();
        let (mut sel, shared, mut confirm, opened, mut burst, last_mode) = {
            let st = &self.tools[&id];
            (st.sel.clone(), st.shared.clone(), st.confirm_until, st.opened, st.burst, st.last_mode)
        };
        let pr = shared.lock().clone();
        let running = matches!(pr.mode, Mode::Scanning | Mode::Cleaning);
        if pr.mode != last_mode && pr.mode == Mode::CleanDone {
            burst = Some(Instant::now());
            self.toast = Some((format!("Freed {}", human(pr.freed)), Instant::now()));
        }
        if confirm.map(|c| Instant::now() > c).unwrap_or(false) {
            confirm = None;
        }
        if running || confirm.is_some() || opened.elapsed() < Duration::from_secs(2) {
            ctx.request_repaint();
        }

        let mut do_scan = false;
        let mut do_clean = false;
        let mut preset: Option<usize> = None;
        let mut select_all: Option<bool> = None;
        let mut restart_admin = false;
        let n_sel = vis.iter().filter(|&&i| sel[i]).count();
        let max_bytes = vis.iter().map(|&i| pr.tasks.get(i).map(|t| t.bytes).unwrap_or(0)).max().unwrap_or(0);
        let est: u64 = vis.iter().filter(|&&i| sel[i]).map(|&i| pr.tasks.get(i).map(|t| t.bytes).unwrap_or(0)).sum();
        let admin_selected = vis.iter().filter(|&&i| sel[i] && tool.task[i].admin).count();

        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            heading(ui, th, &tool.name, &tool.description);
            let total_w = ui.available_width();
            let (area, _) = ui.allocate_exact_size(vec2(total_w, 256.0), Sense::hover());
            let ring_rect = Rect::from_min_size(area.min, vec2((total_w * 0.34).clamp(260.0, 340.0), area.height()));
            let info_rect = Rect::from_min_max(pos2(ring_rect.right() + 16.0, area.top()), area.max);
            paint_ring(ctx, &ui.painter().clone(), th, ring_rect, &pr, &id, burst);
            ui.painter().rect(info_rect, 22.0, th.panel, Stroke::new(1.0, th.border));
            ui.allocate_new_ui(UiBuilder::new().max_rect(info_rect.shrink(20.0)), |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(if info.os_name.is_empty() { "Detecting Windows version...".to_string() } else { info.os_name.clone() }).size(19.0).strong());
                    let (txt, col) = if info.admin { ("Administrator", Color32::from_rgb(52, 211, 153)) } else { ("Standard user", Color32::from_rgb(245, 158, 11)) };
                    ui.label(RichText::new(format!("●  {txt}")).size(12.5).color(col));
                });
                let detail = if info.windows { format!("Build {}  ·  {}", info.build, if info.display_version.is_empty() { "version unknown".into() } else { info.display_version.clone() }) } else { "Cleaner tasks are designed for Windows".to_string() };
                ui.label(RichText::new(detail).size(12.5).color(th.sub));
                ui.add_space(10.0);
                ui.label(RichText::new("PRESETS").size(11.0).strong().color(th.sub));
                ui.horizontal_wrapped(|ui| {
                    for (k, pr_def) in tool.preset.iter().enumerate() {
                        let active = !vis.is_empty() && vis.iter().all(|&i| sel[i] == pr_def.tasks.contains(&tool.task[i].id));
                        if pill(ui, th, &pr_def.name, active).clicked() && !running {
                            preset = Some(k);
                        }
                    }
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if button(ui, th, "Scan").clicked() && !running && n_sel > 0 {
                        do_scan = true;
                    }
                    let pulse = if confirm.is_some() { (ctx.input(|i| i.time) as f32 * 6.0).sin() * 0.5 + 0.5 } else { 0.0 };
                    let label = if confirm.is_some() { format!("Click again to clean {}", n_sel) } else { "Clean now".to_string() };
                    if primary_button(ui, th, &label, !running && n_sel > 0, pulse).clicked() {
                        do_clean = true;
                    }
                    if button(ui, th, "Select all").clicked() && !running {
                        select_all = Some(true);
                    }
                    if button(ui, th, "None").clicked() && !running {
                        select_all = Some(false);
                    }
                });
                ui.add_space(8.0);
                let mut summary = format!("{} of {} tasks selected", n_sel, vis.len());
                if est > 0 {
                    summary.push_str(&format!("  ·  about {} to free", human(est)));
                }
                ui.label(RichText::new(summary).size(12.5).color(th.sub));
                if admin_selected > 0 && !info.admin && info.windows {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{admin_selected} selected task(s) need administrator rights and will be skipped.")).size(12.0).color(Color32::from_rgb(245, 158, 11)));
                        if button(ui, th, "Restart as administrator").clicked() {
                            restart_admin = true;
                        }
                    });
                }
            });
            ui.add_space(18.0);

            let mut groups: Vec<String> = Vec::new();
            for &i in &vis {
                let g = if tool.task[i].group.is_empty() { "General".to_string() } else { tool.task[i].group.clone() };
                if !groups.contains(&g) {
                    groups.push(g);
                }
            }
            let mut counter = 0usize;
            for group in groups {
                ui.label(RichText::new(group.to_uppercase()).size(12.0).strong().color(th.sub));
                ui.add_space(4.0);
                card(ui, th, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for &i in &vis {
                        let g = if tool.task[i].group.is_empty() { "General" } else { tool.task[i].group.as_str() };
                        if g != group {
                            continue;
                        }
                        let a = ease_out(((opened.elapsed().as_secs_f32() - counter as f32 * 0.03) / 0.3).clamp(0.0, 1.0));
                        counter += 1;
                        let state = pr.tasks.get(i).cloned().unwrap_or_default();
                        let mut checked = sel[i];
                        ui.scope(|ui| {
                            ui.set_opacity(a);
                            task_row(ctx, ui, th, Id::new((&id, i)), &tool.task[i], &state, &mut checked, max_bytes, running, pr.mode);
                        });
                        sel[i] = checked;
                    }
                });
                ui.add_space(14.0);
            }
            ui.label(RichText::new("Cleaner tasks only empty the cache and temp folders listed in the plugin. Documents, desktop and downloads are protected and never touched.").size(12.0).color(th.sub));
            ui.add_space(20.0);
        });

        if let Some(k) = preset {
            for &i in &vis {
                sel[i] = tool.preset[k].tasks.contains(&tool.task[i].id);
            }
        }
        if let Some(all) = select_all {
            for &i in &vis {
                sel[i] = all;
            }
        }
        if restart_admin {
            let ok = sysinfo::relaunch_elevated();
            self.toast = Some((if ok { "Waiting for the administrator prompt...".into() } else { "Could not request administrator rights".into() }, Instant::now()));
        }
        if let Some(st) = self.tools.get_mut(&id) {
            st.sel = sel.clone();
            st.last_mode = pr.mode;
            st.burst = burst;
        }
        if do_scan {
            self.launch_tool(ctx, &tool, &id, Mode::Scanning, &sel, &vis);
        }
        if do_clean {
            if confirm.is_some() {
                confirm = None;
                self.launch_tool(ctx, &tool, &id, Mode::Cleaning, &sel, &vis);
            } else {
                confirm = Some(Instant::now() + Duration::from_secs(4));
            }
        }
        if let Some(st) = self.tools.get_mut(&id) {
            st.confirm_until = confirm;
        }
    }
}
