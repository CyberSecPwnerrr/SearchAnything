use crate::index::Cat;
use crate::widgets::{fade, mix};
use eframe::egui::*;
use std::f32::consts::{PI, TAU};

#[inline]
fn at(c: Pos2, s: f32, x: f32, y: f32) -> Pos2 {
    pos2(c.x + x * s, c.y + y * s)
}
fn rect(c: Pos2, s: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::from_min_max(at(c, s, x0, y0), at(c, s, x1, y1))
}
fn arc(c: Pos2, rx: f32, ry: f32, a0: f32, a1: f32, n: usize) -> Vec<Pos2> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            pos2(c.x + a.cos() * rx, c.y + a.sin() * ry)
        })
        .collect()
}
fn sw(s: f32, k: f32) -> f32 {
    (s * k).max(1.2)
}
fn rgb(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

pub fn cat_color(c: Cat) -> Color32 {
    match c {
        Cat::Folder => rgb(0xFFC107),
        Cat::Audio => rgb(0xEC4899),
        Cat::Video => rgb(0xA855F7),
        Cat::Image => rgb(0x22C55E),
        Cat::Doc => rgb(0x3B82F6),
        Cat::Archive => rgb(0xF59E0B),
        Cat::Code => rgb(0x14B8A6),
        Cat::App => rgb(0xEF4444),
        Cat::Other => rgb(0x94A3B8),
    }
}

pub fn folder(p: &Painter, c: Pos2, s: f32) {
    let back = rgb(0xD68C08);
    let front = rgb(0xFFCA42);
    p.rect_filled(rect(c, s, -0.48, -0.38, -0.02, 0.0), s * 0.07, back);
    p.rect_filled(rect(c, s, -0.48, -0.28, 0.48, 0.38), s * 0.09, back);
    p.rect_filled(rect(c, s, -0.48, -0.14, 0.48, 0.40), s * 0.09, front);
    p.line_segment([at(c, s, -0.40, -0.09), at(c, s, 0.40, -0.09)], Stroke::new(sw(s, 0.035), Color32::from_white_alpha(110)));
}

#[derive(Clone, Copy)]
enum Kind {
    Square,
    Hex,
    Shield,
    Circle,
    Corner,
}

struct Logo {
    exts: &'static [&'static str],
    kind: Kind,
    fill: u32,
    label: &'static str,
    fg: u32,
}

const fn logo(exts: &'static [&'static str], kind: Kind, fill: u32, label: &'static str, fg: u32) -> Logo {
    Logo { exts, kind, fill, label, fg }
}

const LOGOS: &[Logo] = &[
    logo(&["c"], Kind::Hex, 0x00599C, "C", 0xFFFFFF),
    logo(&["h"], Kind::Hex, 0x6E7F99, "H", 0xFFFFFF),
    logo(&["cpp", "cc", "cxx"], Kind::Hex, 0x00599C, "C++", 0xFFFFFF),
    logo(&["hpp", "hh", "hxx"], Kind::Hex, 0x6E7F99, "H++", 0xFFFFFF),
    logo(&["cs", "csproj", "sln"], Kind::Hex, 0x68217A, "C#", 0xFFFFFF),
    logo(&["go", "mod"], Kind::Square, 0x00ADD8, "GO", 0xFFFFFF),
    logo(&["js", "mjs", "cjs"], Kind::Corner, 0xF7DF1E, "JS", 0x1A1A1A),
    logo(&["ts"], Kind::Corner, 0x3178C6, "TS", 0xFFFFFF),
    logo(&["html", "htm", "xhtml"], Kind::Shield, 0xE44D26, "5", 0xFFFFFF),
    logo(&["css"], Kind::Shield, 0x1572B6, "3", 0xFFFFFF),
    logo(&["scss", "sass", "less"], Kind::Shield, 0xCD6799, "S", 0xFFFFFF),
    logo(&["php"], Kind::Circle, 0x777BB3, "php", 0xFFFFFF),
    logo(&["rb", "gemspec"], Kind::Circle, 0xCC342D, "Rb", 0xFFFFFF),
    logo(&["swift"], Kind::Square, 0xF05138, "Sw", 0xFFFFFF),
    logo(&["kt", "kts"], Kind::Square, 0x7F52FF, "K", 0xFFFFFF),
    logo(&["lua"], Kind::Circle, 0x000080, "Lua", 0xFFFFFF),
    logo(&["dart"], Kind::Square, 0x0175C2, "D", 0xFFFFFF),
    logo(&["vue"], Kind::Shield, 0x42B883, "V", 0x35495E),
    logo(&["svelte"], Kind::Square, 0xFF3E00, "S", 0xFFFFFF),
    logo(&["r"], Kind::Circle, 0x276DC3, "R", 0xFFFFFF),
    logo(&["ipynb"], Kind::Circle, 0xF37626, "NB", 0xFFFFFF),
    logo(&["asm", "s"], Kind::Square, 0x6D28D9, "ASM", 0xFFFFFF),
    logo(&["sh", "bash", "zsh", "fish"], Kind::Square, 0x1F2933, ">_", 0x4ADE80),
    logo(&["bat", "cmd"], Kind::Square, 0x1F2933, ">_", 0xCBD5E1),
    logo(&["ps1", "psm1"], Kind::Square, 0x012456, ">_", 0xFFFFFF),
    logo(&["json", "jsonc"], Kind::Square, 0x292929, "{}", 0xFBC02D),
    logo(&["xml", "xsd", "xaml"], Kind::Square, 0xF26B21, "XML", 0xFFFFFF),
    logo(&["yaml", "yml"], Kind::Square, 0xCB171E, "YML", 0xFFFFFF),
    logo(&["toml"], Kind::Square, 0x9C4221, "TOML", 0xFFFFFF),
    logo(&["ini", "cfg", "conf", "env"], Kind::Square, 0x607D8B, "INI", 0xFFFFFF),
    logo(&["md", "markdown"], Kind::Square, 0x0B7285, "MD", 0xFFFFFF),
    logo(&["pdf"], Kind::Square, 0xE53935, "PDF", 0xFFFFFF),
    logo(&["doc", "docx", "rtf", "odt"], Kind::Square, 0x2B579A, "W", 0xFFFFFF),
    logo(&["xls", "xlsx", "csv", "ods"], Kind::Square, 0x217346, "X", 0xFFFFFF),
    logo(&["ppt", "pptx", "odp"], Kind::Square, 0xD24726, "P", 0xFFFFFF),
    logo(&["svg"], Kind::Square, 0xFFB13B, "SVG", 0x3B2A00),
    logo(&["psd"], Kind::Square, 0x001E36, "Ps", 0x31A8FF),
    logo(&["msi"], Kind::Square, 0x0078D4, "MSI", 0xFFFFFF),
    logo(&["dll", "sys", "so"], Kind::Square, 0x6B7280, "DLL", 0xFFFFFF),
    logo(&["apk", "aab"], Kind::Circle, 0x3DDC84, "APK", 0x0B3D20),
    logo(&["deb"], Kind::Square, 0xA80030, "DEB", 0xFFFFFF),
    logo(&["rpm"], Kind::Square, 0xEE0000, "RPM", 0xFFFFFF),
    logo(&["dmg", "pkg"], Kind::Square, 0x4B5563, "DMG", 0xFFFFFF),
    logo(&["ttf", "otf", "woff", "woff2"], Kind::Square, 0x7C3AED, "Aa", 0xFFFFFF),
    logo(&["pcap", "pcapng", "cap"], Kind::Square, 0x1E88E5, "PCAP", 0xFFFFFF),
    logo(&["lnk"], Kind::Square, 0x0EA5E9, "LNK", 0xFFFFFF),
    logo(&["url", "webloc"], Kind::Square, 0x14B8A6, "URL", 0xFFFFFF),
    logo(&["gitignore", "gitattributes", "gitmodules"], Kind::Square, 0xF05032, "GIT", 0xFFFFFF),
    logo(&["dockerfile"], Kind::Square, 0x2496ED, "DOC", 0xFFFFFF),
    logo(&["lock"], Kind::Square, 0x475569, "LCK", 0xFFFFFF),
    logo(&["txt", "log"], Kind::Square, 0x64748B, "TXT", 0xFFFFFF),
    logo(&["epub", "mobi"], Kind::Square, 0x8B5E3C, "EPUB", 0xFFFFFF),
    logo(&["torrent"], Kind::Circle, 0x22C55E, "TOR", 0xFFFFFF),
    logo(&["bak", "old", "tmp"], Kind::Square, 0x78716C, "BAK", 0xFFFFFF),
];

fn text_size(label: &str, s: f32) -> f32 {
    match label.chars().count() {
        1 => s * 0.50,
        2 => s * 0.38,
        3 => s * 0.29,
        _ => s * 0.235,
    }
}

fn badge(p: &Painter, c: Pos2, s: f32, l: &Logo) {
    let fill = rgb(l.fill);
    let fg = rgb(l.fg);
    let font = FontId::proportional(text_size(l.label, s));
    match l.kind {
        Kind::Square | Kind::Corner => {
            p.rect_filled(rect(c, s, -0.42, -0.42, 0.42, 0.42), s * 0.12, fill);
            p.rect_stroke(rect(c, s, -0.42, -0.42, 0.42, 0.42), s * 0.12, Stroke::new(1.0, Color32::from_black_alpha(50)));
            if matches!(l.kind, Kind::Corner) {
                p.text(at(c, s, 0.36, 0.38), Align2::RIGHT_BOTTOM, l.label, FontId::proportional(s * 0.40), fg);
            } else {
                p.text(c, Align2::CENTER_CENTER, l.label, font, fg);
            }
        }
        Kind::Hex => {
            let pts: Vec<Pos2> = (0..6)
                .map(|i| {
                    let a = -PI / 2.0 + i as f32 * PI / 3.0;
                    at(c, s, a.cos() * 0.47, a.sin() * 0.47)
                })
                .collect();
            p.add(Shape::convex_polygon(pts, fill, Stroke::new(1.0, Color32::from_black_alpha(50))));
            p.text(c, Align2::CENTER_CENTER, l.label, font, fg);
        }
        Kind::Shield => {
            let pts = vec![at(c, s, -0.38, -0.42), at(c, s, 0.38, -0.42), at(c, s, 0.33, 0.20), at(c, s, 0.0, 0.46), at(c, s, -0.33, 0.20)];
            p.add(Shape::convex_polygon(pts, fill, Stroke::new(1.0, Color32::from_black_alpha(50))));
            let half = vec![at(c, s, 0.0, -0.42), at(c, s, 0.38, -0.42), at(c, s, 0.33, 0.20), at(c, s, 0.0, 0.46)];
            p.add(Shape::convex_polygon(half, Color32::from_white_alpha(38), Stroke::NONE));
            p.text(at(c, s, 0.0, -0.02), Align2::CENTER_CENTER, l.label, FontId::proportional(s * 0.46), fg);
        }
        Kind::Circle => {
            p.circle_filled(c, s * 0.44, fill);
            p.circle_stroke(c, s * 0.44, Stroke::new(1.0, Color32::from_black_alpha(50)));
            p.text(c, Align2::CENTER_CENTER, l.label, font, fg);
        }
    }
}

fn python(p: &Painter, c: Pos2, s: f32) {
    let blue = rgb(0x3776AB);
    let yellow = rgb(0xFFD43B);
    let edge = Stroke::new(1.0, Color32::from_black_alpha(70));
    let r = s * 0.13;
    for (r0, color) in [
        (rect(c, s, -0.42, -0.44, 0.10, -0.02), blue),
        (rect(c, s, -0.42, -0.18, -0.02, 0.30), blue),
        (rect(c, s, -0.10, 0.02, 0.42, 0.44), yellow),
        (rect(c, s, 0.02, -0.30, 0.42, 0.18), yellow),
    ] {
        p.rect_filled(r0, r, color);
    }
    p.rect_stroke(rect(c, s, -0.42, -0.44, 0.10, -0.02), r, edge);
    p.rect_stroke(rect(c, s, -0.10, 0.02, 0.42, 0.44), r, edge);
    p.circle_filled(at(c, s, -0.26, -0.30), s * 0.05, Color32::WHITE);
    p.circle_filled(at(c, s, 0.26, 0.30), s * 0.05, Color32::WHITE);
}

fn java(p: &Painter, c: Pos2, s: f32) {
    let blue = rgb(0x5382A1);
    let red = rgb(0xE76F00);
    let body = vec![at(c, s, -0.32, -0.06), at(c, s, 0.20, -0.06), at(c, s, 0.14, 0.34), at(c, s, -0.26, 0.34)];
    p.add(Shape::convex_polygon(body, blue, Stroke::NONE));
    p.add(Shape::line(arc(at(c, s, 0.20, 0.10), s * 0.14, s * 0.15, -PI / 2.0, PI / 2.0, 14), Stroke::new(sw(s, 0.06), blue)));
    p.line_segment([at(c, s, -0.38, 0.42), at(c, s, 0.28, 0.42)], Stroke::new(sw(s, 0.06), blue));
    for dx in [-0.16f32, 0.04] {
        let wave: Vec<Pos2> = (0..=10)
            .map(|i| {
                let t = i as f32 / 10.0;
                at(c, s, dx + (t * 6.0).sin() * 0.04, -0.14 - t * 0.28)
            })
            .collect();
        p.add(Shape::line(wave, Stroke::new(sw(s, 0.06), red)));
    }
}

fn react(p: &Painter, c: Pos2, s: f32) {
    let col = rgb(0x61DAFB);
    for k in 0..3 {
        let rot = k as f32 * PI / 3.0;
        let pts: Vec<Pos2> = arc(pos2(0.0, 0.0), s * 0.44, s * 0.17, 0.0, TAU, 32)
            .into_iter()
            .map(|q| pos2(c.x + q.x * rot.cos() - q.y * rot.sin(), c.y + q.x * rot.sin() + q.y * rot.cos()))
            .collect();
        p.add(Shape::closed_line(pts, Stroke::new(sw(s, 0.05), col)));
    }
    p.circle_filled(c, s * 0.07, col);
}

fn rust(p: &Painter, c: Pos2, s: f32) {
    let col = rgb(0xF74C00);
    gear(p, c, s * 1.05, col);
    p.text(c, Align2::CENTER_CENTER, "R", FontId::proportional(s * 0.34), col);
}

fn key(p: &Painter, c: Pos2, s: f32) {
    let col = rgb(0xF59E0B);
    let st = Stroke::new(sw(s, 0.07), col);
    p.circle_stroke(at(c, s, -0.18, -0.14), s * 0.17, st);
    p.line_segment([at(c, s, -0.06, -0.02), at(c, s, 0.36, 0.40)], st);
    p.line_segment([at(c, s, 0.20, 0.24), at(c, s, 0.32, 0.12)], st);
    p.line_segment([at(c, s, 0.30, 0.34), at(c, s, 0.40, 0.24)], st);
}

fn disc(p: &Painter, c: Pos2, s: f32) {
    p.circle_filled(c, s * 0.44, rgb(0x94A3B8));
    p.circle_stroke(c, s * 0.30, Stroke::new(sw(s, 0.03), Color32::from_white_alpha(120)));
    p.circle_filled(c, s * 0.10, rgb(0x1E293B));
    p.add(Shape::line(arc(c, s * 0.38, s * 0.38, -2.4, -1.4, 10), Stroke::new(sw(s, 0.05), Color32::from_white_alpha(170))));
}

fn database_color(p: &Painter, c: Pos2, s: f32) {
    database(p, c, s * 1.1, rgb(0xE38C00));
}

pub fn file(p: &Painter, c: Pos2, s: f32, cat: Cat, ext: &str) {
    if cat == Cat::Folder {
        return folder(p, c, s);
    }
    match ext {
        "py" | "pyw" | "pyc" | "pyi" => return python(p, c, s),
        "java" | "jar" | "class" => return java(p, c, s),
        "jsx" | "tsx" => return react(p, c, s),
        "rs" => return rust(p, c, s),
        "key" | "pem" | "crt" | "cer" | "pfx" | "p12" | "pub" | "gpg" | "asc" => return key(p, c, s),
        "iso" | "img" | "vhd" | "vhdx" | "vmdk" => return disc(p, c, s),
        "sql" | "db" | "sqlite" | "sqlite3" | "mdb" => return database_color(p, c, s),
        _ => {}
    }
    if let Some(l) = LOGOS.iter().find(|l| l.exts.contains(&ext)) {
        return badge(p, c, s, l);
    }
    generic(p, c, s, cat);
}

fn generic(p: &Painter, c: Pos2, s: f32, cat: Cat) {
    let tint = cat_color(cat);
    let fold = 0.20;
    let pts = vec![
        at(c, s, -0.32, -0.44),
        at(c, s, 0.32 - fold, -0.44),
        at(c, s, 0.32, -0.44 + fold),
        at(c, s, 0.32, 0.44),
        at(c, s, -0.32, 0.44),
    ];
    p.add(Shape::convex_polygon(pts, fade(tint, 0.17), Stroke::new(sw(s, 0.055), tint)));
    p.add(Shape::convex_polygon(
        vec![at(c, s, 0.32 - fold, -0.44), at(c, s, 0.32 - fold, -0.44 + fold), at(c, s, 0.32, -0.44 + fold)],
        fade(tint, 0.6),
        Stroke::NONE,
    ));
    let st = Stroke::new(sw(s, 0.06), tint);
    let line = |y: f32, x0: f32, x1: f32| p.line_segment([at(c, s, x0, y), at(c, s, x1, y)], st);
    match cat {
        Cat::Doc => {
            line(0.0, -0.17, 0.17);
            line(0.11, -0.17, 0.17);
            line(0.22, -0.17, 0.04);
        }
        Cat::Image => {
            p.circle_filled(at(c, s, -0.08, 0.0), s * 0.05, tint);
            p.add(Shape::convex_polygon(vec![at(c, s, -0.20, 0.27), at(c, s, 0.02, 0.0), at(c, s, 0.20, 0.27)], tint, Stroke::NONE));
        }
        Cat::Audio => {
            p.circle_filled(at(c, s, -0.06, 0.22), s * 0.075, tint);
            p.line_segment([at(c, s, 0.012, 0.22), at(c, s, 0.012, -0.06)], st);
            p.line_segment([at(c, s, 0.012, -0.06), at(c, s, 0.15, 0.02)], st);
        }
        Cat::Video => {
            p.add(Shape::convex_polygon(vec![at(c, s, -0.08, -0.02), at(c, s, -0.08, 0.28), at(c, s, 0.16, 0.13)], tint, Stroke::NONE));
        }
        Cat::Archive => {
            for k in 0..4 {
                let y = -0.08 + k as f32 * 0.085;
                let (x0, x1) = if k % 2 == 0 { (-0.07, 0.0) } else { (0.0, 0.07) };
                line(y, x0, x1);
            }
            p.rect_stroke(rect(c, s, -0.07, 0.24, 0.07, 0.34), s * 0.02, st);
        }
        Cat::Code => {
            p.add(Shape::line(vec![at(c, s, -0.04, 0.0), at(c, s, -0.17, 0.14), at(c, s, -0.04, 0.28)], st));
            p.add(Shape::line(vec![at(c, s, 0.04, 0.0), at(c, s, 0.17, 0.14), at(c, s, 0.04, 0.28)], st));
        }
        Cat::App => {
            p.rect_stroke(rect(c, s, -0.19, -0.02, 0.19, 0.30), s * 0.03, st);
            line(0.07, -0.19, 0.19);
        }
        _ => {
            line(0.08, -0.15, 0.15);
            line(0.19, -0.15, 0.06);
        }
    }
}

pub fn gear(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let w = sw(s, 0.075);
    p.circle_stroke(c, s * 0.27, Stroke::new(w, col));
    p.circle_stroke(c, s * 0.10, Stroke::new(w * 0.8, col));
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0;
        let d = vec2(a.cos(), a.sin());
        p.line_segment([c + d * s * 0.35, c + d * s * 0.48], Stroke::new(w * 1.9, col));
    }
}

pub fn filter(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let pts = vec![at(c, s, -0.44, -0.36), at(c, s, 0.44, -0.36), at(c, s, 0.1, 0.07), at(c, s, 0.1, 0.42), at(c, s, -0.1, 0.32), at(c, s, -0.1, 0.07)];
    p.add(Shape::closed_line(pts, Stroke::new(sw(s, 0.08), col)));
}

pub fn plug(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(sw(s, 0.08), col);
    p.rect_stroke(rect(c, s, -0.24, -0.06, 0.24, 0.30), s * 0.1, st);
    p.line_segment([at(c, s, -0.11, -0.06), at(c, s, -0.11, -0.34)], st);
    p.line_segment([at(c, s, 0.11, -0.06), at(c, s, 0.11, -0.34)], st);
    p.line_segment([at(c, s, 0.0, 0.30), at(c, s, 0.0, 0.46)], st);
}

pub fn bolt(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let pts = vec![at(c, s, 0.10, -0.46), at(c, s, -0.22, 0.06), at(c, s, -0.01, 0.06), at(c, s, -0.10, 0.46), at(c, s, 0.22, -0.08), at(c, s, 0.01, -0.08)];
    p.add(Shape::closed_line(pts, Stroke::new(sw(s, 0.07), col)));
}

pub fn clock(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(sw(s, 0.07), col);
    p.circle_stroke(c, s * 0.40, st);
    p.line_segment([c, at(c, s, 0.0, -0.24)], st);
    p.line_segment([c, at(c, s, 0.17, 0.08)], st);
}

pub fn database(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(sw(s, 0.07), col);
    p.add(Shape::closed_line(arc(at(c, s, 0.0, -0.28), s * 0.34, s * 0.12, 0.0, TAU, 28), st));
    p.line_segment([at(c, s, -0.34, -0.28), at(c, s, -0.34, 0.28)], st);
    p.line_segment([at(c, s, 0.34, -0.28), at(c, s, 0.34, 0.28)], st);
    p.add(Shape::line(arc(at(c, s, 0.0, 0.28), s * 0.34, s * 0.12, 0.0, PI, 20), st));
    p.add(Shape::line(arc(at(c, s, 0.0, 0.0), s * 0.34, s * 0.12, 0.0, PI, 20), Stroke::new(sw(s, 0.05), fade(col, 0.6))));
}

pub fn folder_outline(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(sw(s, 0.07), col);
    let pts = vec![at(c, s, -0.42, -0.30), at(c, s, -0.10, -0.30), at(c, s, 0.0, -0.18), at(c, s, 0.42, -0.18), at(c, s, 0.42, 0.34), at(c, s, -0.42, 0.34)];
    p.add(Shape::closed_line(pts, st));
}

pub fn refresh(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(sw(s, 0.08), col);
    p.add(Shape::line(arc(c, s * 0.34, s * 0.34, -0.3, 4.4, 32), st));
    let tip = pos2(c.x + 4.4f32.cos() * s * 0.34, c.y + 4.4f32.sin() * s * 0.34);
    p.line_segment([tip, tip + vec2(-0.02, -0.17) * s], st);
    p.line_segment([tip, tip + vec2(0.17, 0.0) * s], st);
}

pub fn globe(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(sw(s, 0.07), col);
    p.circle_stroke(c, s * 0.40, st);
    p.line_segment([at(c, s, -0.40, 0.0), at(c, s, 0.40, 0.0)], st);
    p.add(Shape::closed_line(arc(c, s * 0.17, s * 0.40, 0.0, TAU, 28), st));
}

pub fn chevron(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(sw(s, 0.1), col);
    p.add(Shape::line(vec![at(c, s, -0.12, -0.24), at(c, s, 0.14, 0.0), at(c, s, -0.12, 0.24)], st));
}

pub fn disk(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(sw(s, 0.07), col);
    p.rect_stroke(rect(c, s, -0.44, -0.14, 0.44, 0.34), s * 0.1, st);
    p.add(Shape::line(vec![at(c, s, -0.40, -0.14), at(c, s, -0.28, -0.40), at(c, s, 0.28, -0.40), at(c, s, 0.40, -0.14)], st));
    p.circle_filled(at(c, s, 0.28, 0.10), s * 0.045, col);
    p.line_segment([at(c, s, -0.30, 0.10), at(c, s, 0.06, 0.10)], st);
}

pub fn sparkle(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(sw(s, 0.07), col);
    let star = |cx: f32, cy: f32, k: f32| {
        let pts = vec![
            at(c, s, cx, cy - 0.42 * k),
            at(c, s, cx + 0.10 * k, cy - 0.10 * k),
            at(c, s, cx + 0.42 * k, cy),
            at(c, s, cx + 0.10 * k, cy + 0.10 * k),
            at(c, s, cx, cy + 0.42 * k),
            at(c, s, cx - 0.10 * k, cy + 0.10 * k),
            at(c, s, cx - 0.42 * k, cy),
            at(c, s, cx - 0.10 * k, cy - 0.10 * k),
        ];
        p.add(Shape::closed_line(pts, st));
    };
    star(-0.08, 0.06, 0.85);
    star(0.32, -0.34, 0.38);
}

pub fn github(p: &Painter, c: Pos2, s: f32, col: Color32, cut: Color32) {
    p.circle_filled(c, s * 0.5, col);
    p.circle_filled(at(c, s, 0.0, 0.06), s * 0.25, cut);
    p.add(Shape::convex_polygon(vec![at(c, s, -0.23, -0.08), at(c, s, -0.20, -0.30), at(c, s, -0.04, -0.17)], cut, Stroke::NONE));
    p.add(Shape::convex_polygon(vec![at(c, s, 0.23, -0.08), at(c, s, 0.20, -0.30), at(c, s, 0.04, -0.17)], cut, Stroke::NONE));
    p.rect_filled(rect(c, s, -0.06, 0.26, 0.06, 0.5), 0.0, cut);
}

pub fn user_dot(p: &Painter, c: Pos2, r: f32, a: Color32, b: Color32, letter: &str) {
    p.circle_filled(c, r, mix(a, b, 0.5));
    p.circle_stroke(c, r, Stroke::new(1.5, fade(Color32::WHITE, 0.35)));
    p.text(c, Align2::CENTER_CENTER, letter, FontId::proportional(r), Color32::WHITE);
}
