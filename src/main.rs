#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod app;
mod cleaner;
mod cssthemes;
mod diskusage;
mod icon;
mod icons;
mod index;
mod install;
mod instance;
mod native;
mod plugins;
mod search;
mod seed;
mod settings;
mod sysinfo;
mod theme;
mod tray;
mod update;
mod ui_chrome;
mod ui_disk;
mod ui_pages;
mod ui_search;
mod ui_tools;
mod widgets;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let takeover = std::env::args().any(|a| a == "--takeover");
    let listener = match instance::acquire(takeover) {
        instance::Launch::Forwarded => return Ok(()),
        instance::Launch::Primary(listener) => listener,
    };
    let icon = egui::IconData { rgba: icon::rgba(64, [41, 121, 255], [8, 8, 11]), width: 64, height: 64 };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("SearchAnything")
            .with_app_id("searchanything")
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([960.0, 600.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_icon(icon),
        centered: true,
        vsync: true,
        ..Default::default()
    };
    eframe::run_native("SearchAnything", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, listener)))))
}
