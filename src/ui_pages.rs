use crate::{app::*, cssthemes, install, plugins, theme::Skin, update, widgets::*};
use eframe::egui::*;
use std::sync::atomic::Ordering;
use std::time::Instant;

pub fn card<R>(ui: &mut Ui, th: &Skin, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::none()
        .fill(th.panel)
        .stroke(Stroke::new(1.0, th.border))
        .rounding(Rounding::same(18.0))
        .inner_margin(Margin::same(18.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn heading(ui: &mut Ui, th: &Skin, title: &str, sub: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(title).size(30.0).strong());
    ui.label(RichText::new(sub).size(14.0).color(th.sub));
    ui.add_space(14.0);
}

impl App {
    pub fn page_plugins(&mut self, ui: &mut Ui, th: &Skin) {
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            heading(ui, th, "Plugins", "Extend SearchAnything with actions, search providers, filter presets, themes and tools.");
            ui.horizontal(|ui| {
                if button(ui, th, "Open plugins folder").clicked() {
                    let _ = open::that_detached(plugins::primary_dir());
                }
                if button(ui, th, "Reload plugins").clicked() {
                    self.reload_plugins();
                    self.toast = Some(("Plugins reloaded".into(), Instant::now()));
                }
            });
            ui.add_space(12.0);

            if !self.plugin_errors.is_empty() {
                card(ui, th, |ui| {
                    ui.label(RichText::new("Some plugins failed to load").strong().color(Color32::from_rgb(248, 113, 113)));
                    for e in &self.plugin_errors {
                        ui.label(RichText::new(e).size(12.5).color(th.sub));
                    }
                });
                ui.add_space(10.0);
            }

            if self.plugins.is_empty() {
                card(ui, th, |ui| {
                    ui.label(RichText::new("No plugins found").size(16.0).strong());
                    ui.label(RichText::new(format!("Put a folder with a plugin.toml in:\n{}", plugins::primary_dir().display())).color(th.sub));
                });
            }

            for i in 0..self.plugins.len() {
                let pl = self.plugins[i].clone();
                let mut enabled = self.plugin_enabled(&pl);
                card(ui, th, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&pl.manifest.name).size(17.0).strong());
                                if !pl.manifest.version.is_empty() {
                                    ui.label(RichText::new(format!("v{}", pl.manifest.version)).size(12.0).color(th.sub));
                                }
                            });
                            if !pl.manifest.author.is_empty() {
                                ui.label(RichText::new(format!("by {}", pl.manifest.author)).size(12.0).color(th.accent2));
                            }
                            if !pl.manifest.description.is_empty() {
                                ui.label(RichText::new(&pl.manifest.description).color(th.sub));
                            }
                            let m = &pl.manifest;
                            let tools = m.tool.as_ref().map(|t| t.task.len()).unwrap_or(0);
                            ui.label(
                                RichText::new(format!(
                                    "{} actions  ·  {} providers  ·  {} filters  ·  {} themes  ·  {} cleaner tasks",
                                    m.action.len(), m.provider.len(), m.filter.len(), m.theme.len(), tools
                                ))
                                .size(12.0)
                                .color(th.sub),
                            );
                            if !m.provider.is_empty() {
                                let kws: Vec<String> = m.provider.iter().map(|p| format!("{} → {}", p.keyword, p.name)).collect();
                                ui.label(RichText::new(format!("Keywords: {}", kws.join(", "))).size(12.0).color(th.accent));
                            }
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if toggle(ui, th, &mut enabled).changed() {
                                self.settings.disabled_plugins.retain(|x| x != &pl.id);
                                if !enabled {
                                    self.settings.disabled_plugins.push(pl.id.clone());
                                    if let Page::Tool(_) = self.page {
                                        self.page = Page::Plugins;
                                    }
                                }
                                self.rebuild_skins();
                            }
                        });
                    });
                });
                ui.add_space(10.0);
            }

            card(ui, th, |ui| {
                ui.label(RichText::new("Build your own").size(16.0).strong());
                ui.label(RichText::new("A plugin is just a folder with a plugin.toml. No compiling needed.\nOpen the Example plugin for a commented walkthrough, or read docs/PLUGINS.md.").color(th.sub));
            });
        });
    }

    pub fn page_settings(&mut self, ctx: &Context, ui: &mut Ui, th: &Skin) {
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            heading(ui, th, "Settings & themes", "Make SearchAnything yours.");

            card(ui, th, |ui| {
                ui.label(RichText::new("Theme").size(16.0).strong());
                ui.label(RichText::new("Pick a theme. It splashes in from where you click.").size(12.5).color(th.sub));
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                    for i in 0..self.skins.len() {
                        let s = self.skins[i];
                        let (rect, resp) = ui.allocate_exact_size(vec2(158.0, 92.0), Sense::click());
                        let sel = i == self.theme;
                        let hv = ctx.animate_bool_with_time(resp.id, resp.hovered(), 0.12);
                        let p = ui.painter();
                        p.rect(rect, 16.0, s.bg, Stroke::new(if sel { 2.0 } else { 1.0 }, if sel { s.accent } else { mix(s.border, s.accent, hv) }));
                        let inner = Rect::from_min_size(rect.min + vec2(12.0, 12.0), vec2(rect.width() - 24.0, 30.0));
                        p.rect_filled(inner, 9.0, s.panel);
                        p.rect_filled(Rect::from_min_size(inner.min + vec2(8.0, 10.0), vec2(inner.width() * 0.5, 10.0)), 5.0, s.elevated);
                        p.circle_filled(pos2(inner.right() - 14.0, inner.center().y), 7.0, s.accent);
                        p.circle_filled(pos2(inner.right() - 30.0, inner.center().y), 5.0, s.accent2);
                        p.text(pos2(rect.left() + 14.0, rect.bottom() - 18.0), Align2::LEFT_CENTER, s.name, FontId::proportional(13.5), s.text);
                        if sel {
                            p.circle_filled(pos2(rect.right() - 18.0, rect.bottom() - 18.0), 6.0, s.accent);
                        }
                        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() && !sel {
                            self.theme = i;
                        }
                    }
                });
                ui.add_space(10.0);
                ui.label(RichText::new("Custom themes are plain CSS-style files in the themes folder.").size(12.5).color(th.sub));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if button(ui, th, "Open themes folder").clicked() {
                        let _ = open::that_detached(cssthemes::primary_dir());
                    }
                    if button(ui, th, "Reload themes").clicked() {
                        self.reload_themes();
                        self.toast = Some(("Themes reloaded".into(), Instant::now()));
                    }
                });
                for e in &self.css_errors {
                    ui.label(RichText::new(e).size(12.0).color(Color32::from_rgb(248, 113, 113)));
                }
            });
            ui.add_space(12.0);

            card(ui, th, |ui| {
                ui.label(RichText::new("Excluded folders").size(16.0).strong());
                ui.label(RichText::new("These folders (and everything inside) are never indexed. You can also right-click any result.").size(12.5).color(th.sub));
                ui.add_space(8.0);
                let mut remove: Option<usize> = None;
                for (i, path) in self.settings.excluded.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(path).size(13.0));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if button(ui, th, "Remove").clicked() {
                                remove = Some(i);
                            }
                        });
                    });
                }
                if self.settings.excluded.is_empty() {
                    ui.label(RichText::new("Nothing excluded yet.").size(13.0).color(th.sub));
                }
                if let Some(i) = remove {
                    self.remove_exclusion(i);
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 120.0).max(200.0);
                    ui.add(TextEdit::singleline(&mut self.exclude_input).hint_text("Paste a folder path, e.g. D:\\Games").desired_width(w));
                    if button(ui, th, "Exclude").clicked() && !self.exclude_input.trim().is_empty() {
                        let path = std::mem::take(&mut self.exclude_input);
                        self.exclude_path(path);
                    }
                });
            });
            ui.add_space(12.0);

            card(ui, th, |ui| {
                ui.label(RichText::new("Behavior").size(16.0).strong());
                ui.add_space(6.0);
                for (label, sub, which) in [
                    ("Close button minimizes to tray", "Keep SearchAnything running in the background", 0),
                    ("Animations", "Startup splash, close / tray effects and the theme splash", 1),
                ] {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(label).size(14.5));
                            ui.label(RichText::new(sub).size(12.0).color(th.sub));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let v = if which == 0 { &mut self.settings.close_to_tray } else { &mut self.settings.animations };
                            toggle(ui, th, v);
                        });
                    });
                    ui.add_space(6.0);
                }
            });
            ui.add_space(12.0);

            card(ui, th, |ui| {
                ui.label(RichText::new("Index").size(16.0).strong());
                let n = self.indexer.index.read().entries.len();
                let ms = self.indexer.scan_ms.load(Ordering::Relaxed);
                ui.label(
                    RichText::new(format!(
                        "{} items across {} drive(s). Last full scan: {}.",
                        fmt_num(n),
                        self.indexer.roots.len(),
                        if ms > 0 { format!("{:.1} s", ms as f32 / 1000.0) } else { "n/a".into() }
                    ))
                    .color(th.sub),
                );
                ui.label(RichText::new(format!("Cache: {}", self.indexer.cache_path.display())).size(12.0).color(th.sub));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if button(ui, th, "Rescan now").clicked() {
                        self.rescan();
                    }
                    if button(ui, th, "Clear index cache").clicked() {
                        self.indexer.clear_cache();
                        self.toast = Some(("Cache cleared".into(), Instant::now()));
                    }
                });
            });
            ui.add_space(12.0);

            card(ui, th, |ui| {
                ui.label(RichText::new("Updates").size(16.0).strong());
                ui.label(RichText::new(format!("Installed version {}", update::current_version())).size(12.5).color(th.sub));
                ui.add_space(6.0);
                let status = self.update.lock().clone();
                let green = Color32::from_rgb(52, 211, 153);
                let (text, color) = match &status {
                    update::UpdateStatus::Idle => ("Not checked yet".to_string(), th.sub),
                    update::UpdateStatus::Checking => ("Checking GitHub...".to_string(), th.accent),
                    update::UpdateStatus::UpToDate => ("You are on the latest version".to_string(), green),
                    update::UpdateStatus::Available(i) => (format!("Version {} is available", i.version), th.accent),
                    update::UpdateStatus::Downloading { done, total } => (format!("Downloading... {} of {}", human(*done), human(*total)), th.accent),
                    update::UpdateStatus::Ready(_, i) => (format!("Version {} is downloaded and ready", i.version), green),
                    update::UpdateStatus::Error(e) => (e.clone(), Color32::from_rgb(248, 113, 113)),
                };
                ui.label(RichText::new(text).color(color));
                if let update::UpdateStatus::Downloading { done, total } = &status {
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().min(420.0), 8.0), Sense::hover());
                    ui.painter().rect_filled(r, 4.0, fade(th.border, 0.9));
                    let frac = if *total > 0 { *done as f32 / *total as f32 } else { 0.0 };
                    ui.painter().rect_filled(Rect::from_min_size(r.min, vec2((r.width() * frac).max(8.0), 8.0)), 4.0, mix(th.accent, th.accent2, frac));
                }
                if let update::UpdateStatus::Available(i) | update::UpdateStatus::Ready(_, i) = &status {
                    let notes: String = i.notes.chars().take(500).collect();
                    if !notes.trim().is_empty() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(notes).size(12.0).color(th.sub));
                    }
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let busy = matches!(status, update::UpdateStatus::Checking | update::UpdateStatus::Downloading { .. });
                    if !busy && button(ui, th, "Check for updates").clicked() {
                        self.check_updates(ctx);
                    }
                    match &status {
                        update::UpdateStatus::Available(_) => {
                            if primary_button(ui, th, "Download update", true, 0.0).clicked() {
                                self.download_update(ctx);
                            }
                        }
                        update::UpdateStatus::Ready(_, _) => {
                            if primary_button(ui, th, "Restart and update", true, 0.0).clicked() {
                                self.apply_update();
                            }
                        }
                        _ => {}
                    }
                    if let update::UpdateStatus::Available(i) | update::UpdateStatus::Ready(_, i) = &status {
                        if button(ui, th, "View release").clicked() {
                            let _ = open::that_detached(&i.page);
                        }
                    }
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Check for updates automatically").size(14.5));
                        ui.label(RichText::new("Looks at the GitHub releases when the app starts and downloads new versions").size(12.0).color(th.sub));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        toggle(ui, th, &mut self.settings.auto_update);
                    });
                });
            });
            ui.add_space(12.0);

            if cfg!(windows) {
                card(ui, th, |ui| {
                    ui.label(RichText::new("Installation").size(16.0).strong());
                    let installed = install::is_installed();
                    let location = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default();
                    ui.label(RichText::new(if installed { format!("Installed in {}", install::install_dir().display()) } else { format!("Running portable from {location}") }).size(12.5).color(th.sub));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if !installed {
                            if primary_button(ui, th, "Install to Program Files", true, 0.0).clicked() {
                                self.install_prompt = true;
                            }
                        } else if button(ui, th, "Re-create shortcuts").clicked() {
                            let ok = std::env::current_exe().map(|p| install::create_shortcuts(&p)).unwrap_or(false);
                            self.toast = Some((if ok { "Shortcuts created".into() } else { "Could not create shortcuts".into() }, Instant::now()));
                        }
                    });
                });
                ui.add_space(12.0);
            }

            card(ui, th, |ui| {
                ui.label(RichText::new("About").size(16.0).strong());
                ui.label(RichText::new(format!("SearchAnything v{} - free and open source, made by cybersecpwner", update::current_version())).color(th.sub));
                ui.add_space(8.0);
                if button(ui, th, "Open GitHub repository").clicked() {
                    let _ = open::that_detached(REPO_URL);
                }
            });
        });
    }
}
