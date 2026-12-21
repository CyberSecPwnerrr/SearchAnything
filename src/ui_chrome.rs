
use crate::{app::*, icons, theme::Skin, widgets::*};
use crate::widgets::lerp;
use eframe::egui::*;
use std::f32::consts::TAU;
use std::sync::atomic::Ordering;

pub fn draw_shape(ctx: &Context, th: &Skin, full: Rect, kind: Anim, t: f32) {
    let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("shape")));
    match kind {
        Anim::Crt => {
            let t1 = ease_in_out((t / 0.55).min(1.0));
            let t2 = ease_in(((t - 0.55) / 0.45).clamp(0.0, 1.0));
            let h = lerp(full.height(), 3.0, t1);
            let w = lerp(full.width(), 0.0, t2).max(2.0);
            let alpha = 1.0 - ((t - 0.92) / 0.08).clamp(0.0, 1.0);
            let r = Rect::from_center_size(full.center(), vec2(w, h));
            let rad = (h.min(w) / 2.0).min(14.0);
            p.rect_filled(r.expand(8.0 * t1), rad + 8.0, fade(th.accent, 0.10 * t1 * alpha));
            p.rect_filled(r, rad, fade(mix(th.bg, mix(th.accent, Color32::WHITE, 0.6), t1), alpha));
        }
        Anim::Tray => {
            let e = ease_in_out(t);
            let target = Rect::from_min_size(full.right_bottom() - vec2(46.0, 46.0), vec2(30.0, 30.0));
            let r = Rect::from_min_max(full.min.lerp(target.min, e), full.max.lerp(target.max, e));
            let a = 1.0 - t * t;
            p.rect(r, 14.0f32.min(r.height() / 2.0), fade(mix(th.bg, th.accent, e * 0.5), a), Stroke::new(1.0, fade(th.accent, a)));
        }
    }
}

impl App {
    pub fn draw_main(&mut self, ctx: &Context, th: &Skin, interactive: bool, full: Rect, rounding: f32) {
        self.paint_background(ctx, th, full, rounding);
        if interactive {
            self.handle_keys(ctx);
        }
        self.sidebar(ctx, th);
        self.topbar(ctx, th);
        self.install_overlay(ctx, th);
        CentralPanel::default()
            .frame(Frame::none().inner_margin(Margin { left: 20.0, right: 24.0, top: 4.0, bottom: 16.0 }))
            .show(ctx, |ui| match self.page {
                Page::Search => self.page_search(ctx, ui, th),
                Page::Disk => self.page_disk(ctx, ui, th),
                Page::Plugins => self.page_plugins(ui, th),
                Page::Tool(pi) => self.page_tool(ctx, ui, th, pi),
                Page::Settings => self.page_settings(ctx, ui, th),
            });
    }

    fn paint_background(&self, ctx: &Context, th: &Skin, full: Rect, rounding: f32) {
        let p = ctx.layer_painter(LayerId::background());
        p.rect(full.shrink(0.5), rounding, th.bg, Stroke::new(1.0, th.border));
        let inner = full.shrink(1.0);
        let inner_round = (rounding - 1.0).max(0.0);
        glow_in(&p, pos2(full.left() + 110.0, full.bottom() - 80.0), 460.0, fade(th.accent, if th.dark { 0.30 } else { 0.16 }), inner, inner_round);
        glow_in(&p, pos2(full.right() - 60.0, full.top() + 30.0), 380.0, fade(th.accent2, if th.dark { 0.07 } else { 0.08 }), inner, inner_round);
    }

    fn sidebar(&mut self, ctx: &Context, th: &Skin) {
        SidePanel::left("sidebar").exact_width(224.0).resizable(false).frame(Frame::none()).show(ctx, |ui| {
            let card = ui.max_rect().shrink2(vec2(10.0, 10.0));
            let p = ui.painter().clone();
            p.rect(card, 22.0, fade(th.panel, 0.94), Stroke::new(1.0, th.border));

            let logo_r = Rect::from_min_size(card.min, vec2(card.width(), 78.0));
            let drag = ui.interact(logo_r, Id::new("logo_drag"), Sense::click_and_drag());
            if drag.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }
            paint_magnifier(&p, pos2(card.left() + 38.0, card.top() + 42.0), 32.0, th.accent, 2.6, 1.0);
            p.text(pos2(card.left() + 64.0, card.top() + 36.0), Align2::LEFT_CENTER, "SearchAnything", FontId::proportional(17.0), th.text);
            p.text(pos2(card.left() + 64.0, card.top() + 56.0), Align2::LEFT_CENTER, "by cybersecpwner", FontId::proportional(11.5), th.sub);

            let n_plugins = self.plugins.iter().filter(|p| self.plugin_enabled(p)).count();
            let mut items: Vec<(Page, String)> = vec![(Page::Search, "Search".into()), (Page::Disk, "Disk usage".into()), (Page::Plugins, "Plugins".into())];
            for (pi, pl) in self.plugins.iter().enumerate() {
                if self.plugin_enabled(pl) {
                    if let Some(tool) = &pl.manifest.tool {
                        if items.len() < 5 {
                            items.push((Page::Tool(pi), tool.name.clone()));
                        }
                    }
                }
            }
            items.push((Page::Settings, "Settings".into()));
            for (i, (pg, label)) in items.iter().enumerate() {
                let r = Rect::from_min_size(pos2(card.left() + 12.0, card.top() + 98.0 + i as f32 * 48.0), vec2(card.width() - 24.0, 40.0));
                let id = Id::new(("nav", i));
                let resp = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let hv = ctx.animate_bool_with_time(id.with("h"), resp.hovered(), 0.12);
                let st = ctx.animate_bool_with_time(id.with("s"), self.page == *pg, 0.18);
                p.rect_filled(r, 12.0, fade(th.hover, hv * 0.7 * (1.0 - st)));
                p.rect(r, 12.0, fade(th.elevated, st), Stroke::new(1.0, fade(th.border, st)));
                let col = mix(th.sub, th.text, st.max(hv));
                let ic = pos2(r.left() + 24.0, r.center().y);
                match pg {
                    Page::Search => paint_magnifier(&p, ic, 24.0, col, 1.8, 1.0),
                    Page::Disk => icons::disk(&p, ic, 22.0, col),
                    Page::Plugins => icons::plug(&p, ic, 22.0, col),
                    Page::Tool(_) => icons::sparkle(&p, ic, 22.0, col),
                    Page::Settings => icons::gear(&p, ic, 22.0, col),
                }
                p.text(pos2(r.left() + 48.0, r.center().y), Align2::LEFT_CENTER, label, FontId::proportional(15.0), col);
                if *pg == Page::Plugins && n_plugins > 0 {
                    let b = Rect::from_center_size(pos2(r.right() - 22.0, r.center().y), vec2(24.0, 20.0));
                    p.rect_filled(b, 10.0, fade(th.accent, 0.2));
                    p.text(b.center(), Align2::CENTER_CENTER, n_plugins.to_string(), FontId::proportional(11.5), th.accent);
                }
                if resp.clicked() {
                    if let Page::Tool(_) = pg {
                        for tool in self.tools.values_mut() {
                            tool.opened = std::time::Instant::now();
                        }
                    }
                    self.page = *pg;
                    self.filter_open = false;
                }
            }

            let bc = Rect::from_min_max(pos2(card.left() + 12.0, card.bottom() - 108.0), pos2(card.right() - 12.0, card.bottom() - 12.0));
            p.rect(bc, 16.0, th.elevated, Stroke::new(1.0, fade(th.border, 0.8)));
            let ac = pos2(bc.left() + 31.0, bc.top() + 31.0);
            match &self.avatar {
                Some(tex) => {
                    paint_avatar(&p, tex.id(), ac, 19.0);
                    p.circle_stroke(ac, 19.0, Stroke::new(1.5, fade(th.accent, 0.85)));
                }
                None => {
                    let initial: String = self.sysinfo.user.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_else(|| "U".into());
                    icons::user_dot(&p, ac, 19.0, th.accent, th.accent2, &initial);
                }
            }
            let text_w = bc.width() - 66.0;
            let name = ctx.fonts(|f| f.layout(self.sysinfo.user.clone(), FontId::proportional(14.0), th.text, text_w));
            p.galley(pos2(bc.left() + 60.0, bc.top() + 14.0), name, th.text);
            let os = ctx.fonts(|f| f.layout(self.sysinfo.label(), FontId::proportional(11.0), th.sub, text_w));
            p.galley(pos2(bc.left() + 60.0, bc.top() + 36.0), os, th.sub);
            p.line_segment([pos2(bc.left() + 14.0, bc.bottom() - 36.0), pos2(bc.right() - 14.0, bc.bottom() - 36.0)], Stroke::new(1.0, fade(th.border, 0.8)));
            let scanning = self.indexer.scanning.load(Ordering::Relaxed);
            let t = ctx.input(|i| i.time) as f32;
            let (dot, txt) = if scanning {
                (mix(th.accent, th.accent2, (t * 3.0).sin() * 0.5 + 0.5), format!("Indexing {}", fmt_compact(self.indexer.counted.load(Ordering::Relaxed))))
            } else {
                (Color32::from_rgb(52, 211, 153), format!("{} indexed", fmt_compact(self.indexer.index.read().entries.len())))
            };
            p.circle_filled(pos2(bc.left() + 20.0, bc.bottom() - 18.0), 4.0, dot);
            p.text(pos2(bc.left() + 32.0, bc.bottom() - 18.0), Align2::LEFT_CENTER, txt, FontId::proportional(12.0), th.sub);
        });
    }

    fn topbar(&mut self, ctx: &Context, th: &Skin) {
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let title = match self.page {
            Page::Search => "Search".to_string(),
            Page::Disk => "Disk usage".to_string(),
            Page::Plugins => "Plugins".to_string(),
            Page::Settings => "Settings & themes".to_string(),
            Page::Tool(pi) => self.plugins.get(pi).and_then(|p| p.manifest.tool.as_ref()).map(|t| t.name.clone()).unwrap_or_default(),
        };
        TopBottomPanel::top("topbar")
            .exact_height(46.0)
            .frame(Frame::none().inner_margin(Margin { left: 28.0, right: 14.0, top: 0.0, bottom: 0.0 }))
            .show_separator_line(false)
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let drag = ui.interact(rect, Id::new("drag"), Sense::click_and_drag());
                if drag.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                if drag.double_clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
                }
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new(title).size(15.0));
                    let status = self.update.lock().clone();
                    match status {
                        crate::update::UpdateStatus::Downloading { done, total } => {
                            let pct = if total > 0 { done * 100 / total } else { 0 };
                            ui.label(RichText::new(format!("Downloading update {pct}%")).size(12.5).color(th.accent));
                        }
                        crate::update::UpdateStatus::Ready(_, info) => {
                            ui.add_space(10.0);
                            if primary_button(ui, th, &format!("Update {} ready - restart", info.version), true, 0.0).clicked() {
                                self.apply_update();
                            }
                        }
                        crate::update::UpdateStatus::Available(info) => {
                            ui.add_space(10.0);
                            if button(ui, th, &format!("Update {} available", info.version)).clicked() {
                                self.download_update(ctx);
                            }
                        }
                        _ => {}
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if win_btn(ui, th, 2).on_hover_text("Close").clicked() {
                            self.begin_close(ctx, false);
                        }
                        if win_btn(ui, th, 1).clicked() {
                            ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
                        }
                        if win_btn(ui, th, 0).on_hover_text("Minimize to tray (Esc)").clicked() {
                            self.to_tray(ctx);
                        }
                        ui.add_space(6.0);
                        if github_btn(ui, th).clicked() {
                            let _ = open::that_detached(crate::app::REPO_URL);
                        }
                    });
                });
            });
    }

    fn install_overlay(&mut self, ctx: &Context, th: &Skin) {
        let status = self.install.lock().clone();
        let working = status == crate::install::InstallStatus::Working;
        if !self.install_prompt && !working {
            return;
        }
        let screen = ctx.screen_rect();
        let dim = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("install_dim")));
        dim.rect_filled(screen, 14.0, Color32::from_black_alpha(150));
        Area::new(Id::new("install_card")).order(Order::Foreground).fixed_pos(screen.center() - vec2(230.0, 140.0)).show(ctx, |ui| {
            Frame::none()
                .fill(th.panel)
                .stroke(Stroke::new(1.0, th.border))
                .rounding(Rounding::same(22.0))
                .inner_margin(Margin::same(24.0))
                .shadow(Shadow { offset: vec2(0.0, 16.0), blur: 40.0, spread: 0.0, color: Color32::from_black_alpha(160) })
                .show(ui, |ui| {
                    ui.set_width(412.0);
                    ui.label(RichText::new("Install SearchAnything").size(21.0).strong());
                    ui.add_space(6.0);
                    ui.label(RichText::new(format!("Copy the app to {} and add a Desktop shortcut so you can start it like any other program. Windows will ask for permission once.", crate::install::install_dir().display())).size(13.5).color(th.sub));
                    ui.add_space(14.0);
                    if working {
                        let t = ctx.input(|i| i.time) as f32;
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                            for k in 0..12 {
                                let a0 = t * 5.0 - k as f32 * 0.09;
                                let a1 = a0 + 0.09;
                                ui.painter().add(Shape::line(
                                    vec![pos2(r.center().x + a0.cos() * 9.0, r.center().y + a0.sin() * 9.0), pos2(r.center().x + a1.cos() * 9.0, r.center().y + a1.sin() * 9.0)],
                                    Stroke::new(2.4, fade(th.accent, 1.0 - k as f32 / 12.0)),
                                ));
                            }
                            ui.label(RichText::new("Installing... approve the Windows prompt").color(th.text));
                        });
                        ctx.request_repaint();
                    } else {
                        if let crate::install::InstallStatus::Failed(e) = &status {
                            ui.label(RichText::new(e).size(12.5).color(Color32::from_rgb(248, 113, 113)));
                            ui.add_space(8.0);
                        }
                        ui.horizontal(|ui| {
                            if primary_button(ui, th, "Install", true, 0.0).clicked() {
                                self.start_install(ctx);
                            }
                            if button(ui, th, "Not now").clicked() {
                                self.install_prompt = false;
                            }
                            if button(ui, th, "Don't ask again").clicked() {
                                self.install_prompt = false;
                                self.settings.install_prompt_dismissed = true;
                            }
                        });
                    }
                });
        });
    }

    pub fn draw_splash(&self, ctx: &Context, th: &Skin, full: Rect, rounding: f32, t: f32, alpha: f32) {
        let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("splash")));
        p.rect_filled(full.shrink(0.5), rounding, fade(th.bg, alpha));
        let c = full.center() - vec2(0.0, 30.0);
        glow_in(&p, c, 360.0, fade(th.accent, 0.20 * alpha), full.shrink(1.0), (rounding - 1.0).max(0.0));
        for k in 0..3 {
            let ph = (t * 0.9 + k as f32 / 3.0).fract();
            p.circle_stroke(c, 52.0 + ph * 90.0, Stroke::new(1.5, fade(th.accent, (1.0 - ph) * 0.30 * alpha)));
        }
        paint_magnifier(&p, c, 84.0, fade(th.accent, alpha), 4.0, (t / 0.9).min(1.0));

        let title = "SearchAnything";
        let font = FontId::proportional(36.0);
        let full_g = ctx.fonts(|f| f.layout_no_wrap(title.to_owned(), font.clone(), th.text));
        let shown = (((t - 0.6) / 0.7).clamp(0.0, 1.0) * title.len() as f32) as usize;
        let x = c.x - full_g.size().x / 2.0;
        let y = c.y + 100.0;
        p.text(pos2(x, y), Align2::LEFT_CENTER, &title[..shown], font.clone(), fade(th.text, alpha));
        if shown < title.len() && (t * 6.0) as i32 % 2 == 0 {
            let w = ctx.fonts(|f| f.layout_no_wrap(title[..shown].to_owned(), font, th.text)).size().x;
            p.rect_filled(Rect::from_min_size(pos2(x + w + 3.0, y - 15.0), vec2(3.0, 30.0)), 1.0, fade(th.accent, alpha));
        }
        let sub_a = ((t - 1.3) / 0.4).clamp(0.0, 1.0) * alpha;
        p.text(pos2(c.x, y + 34.0), Align2::CENTER_CENTER, "by cybersecpwner", FontId::proportional(15.0), fade(th.accent2, sub_a));

        let bw = 240.0;
        let by = full.bottom() - 70.0;
        let bar = Rect::from_center_size(pos2(c.x, by), vec2(bw, 4.0));
        p.rect_filled(bar, 2.0, fade(th.border, alpha));
        let prog = ease_out((t / (SPLASH - SPLASH_FADE)).min(1.0));
        p.rect_filled(Rect::from_min_size(bar.min, vec2(bw * prog, 4.0)), 2.0, fade(th.accent, alpha));
        let msg = if self.indexer.scanning.load(Ordering::Relaxed) { "Indexing your drives..." } else { "Ready" };
        p.text(pos2(c.x, by + 20.0), Align2::CENTER_CENTER, msg, FontId::proportional(12.5), fade(th.sub, alpha));
    }

    pub fn draw_theme_splash(&mut self, ctx: &Context, th: &Skin, full: Rect) {
        let Some((start, origin)) = self.theme_anim else { return };
        let t = (start.elapsed().as_secs_f32() / THEME_DUR).clamp(0.0, 1.0);
        if t >= 1.0 {
            self.theme_anim = None;
            return;
        }
        let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("theme_splash")));
        let maxr = [full.left_top(), full.right_top(), full.left_bottom(), full.right_bottom()]
            .iter()
            .map(|c| c.distance(origin))
            .fold(0.0, f32::max);
        let r = ease_out(t) * maxr * 1.08;
        p.circle_filled(origin, r, fade(th.bg, 0.55 * (1.0 - ease_in(t))));
        p.circle_filled(origin, r, fade(th.accent, 0.28 * (1.0 - t)));
        for k in 0..3 {
            let rr = (r - k as f32 * 26.0).max(0.0);
            let a = (1.0 - t).powf(1.2) * (1.0 - k as f32 * 0.3);
            p.circle_stroke(origin, rr, Stroke::new(6.0 - k as f32 * 1.7, fade(mix(th.accent, th.accent2, k as f32 / 2.0), a)));
        }
        for i in 0..32 {
            let a = i as f32 / 32.0 * TAU + (i as f32 * 1.7).sin() * 0.15;
            let jitter = 0.80 + ((i * 7) % 6) as f32 * 0.07;
            let pos = origin + vec2(a.cos(), a.sin()) * (r * jitter);
            let col = if i % 2 == 0 { th.accent } else { th.accent2 };
            p.circle_filled(pos, (3.0 + (i % 4) as f32 * 1.7) * (1.0 - t), fade(col, 1.0 - t));
        }
    }
}
