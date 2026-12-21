use crate::plugins::ThemeDef;
use crate::widgets::mix;
use eframe::egui::{self, Color32, FontId, Rounding, Stroke, TextStyle, Visuals};

#[derive(Clone, Copy)]
pub struct Skin {
    pub name: &'static str,
    pub dark: bool,
    pub bg: Color32,
    pub panel: Color32,
    pub elevated: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub accent: Color32,
    pub accent2: Color32,
    pub text: Color32,
    pub sub: Color32,
}

const fn c(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub const SKINS: [Skin; 7] = [
    Skin { name: "Obsidian", dark: true, bg: c(8, 8, 11), panel: c(14, 14, 18), elevated: c(22, 22, 28), hover: c(32, 32, 40), border: c(38, 38, 48), accent: c(41, 121, 255), accent2: c(0, 200, 255), text: c(240, 242, 248), sub: c(140, 146, 162) },
    Skin { name: "Midnight", dark: true, bg: c(12, 14, 26), panel: c(19, 22, 38), elevated: c(28, 32, 52), hover: c(36, 41, 66), border: c(44, 50, 80), accent: c(122, 162, 255), accent2: c(187, 134, 252), text: c(230, 233, 245), sub: c(140, 148, 180) },
    Skin { name: "Cyber Green", dark: true, bg: c(4, 8, 6), panel: c(9, 16, 12), elevated: c(15, 26, 20), hover: c(22, 40, 31), border: c(28, 62, 46), accent: c(0, 255, 136), accent2: c(0, 200, 255), text: c(210, 255, 230), sub: c(105, 158, 132) },
    Skin { name: "Dracula", dark: true, bg: c(30, 31, 41), panel: c(40, 42, 54), elevated: c(52, 55, 70), hover: c(62, 66, 84), border: c(68, 71, 90), accent: c(189, 147, 249), accent2: c(255, 121, 198), text: c(248, 248, 242), sub: c(150, 155, 185) },
    Skin { name: "Ocean", dark: true, bg: c(7, 18, 28), panel: c(12, 30, 44), elevated: c(18, 42, 60), hover: c(24, 54, 76), border: c(30, 66, 90), accent: c(56, 189, 248), accent2: c(45, 212, 191), text: c(224, 242, 254), sub: c(125, 160, 185) },
    Skin { name: "Sunset", dark: true, bg: c(22, 12, 18), panel: c(36, 20, 28), elevated: c(52, 28, 38), hover: c(66, 36, 49), border: c(82, 44, 58), accent: c(251, 113, 133), accent2: c(251, 191, 36), text: c(255, 235, 238), sub: c(190, 145, 155) },
    Skin { name: "Daylight", dark: false, bg: c(240, 242, 249), panel: c(255, 255, 255), elevated: c(236, 239, 247), hover: c(226, 230, 243), border: c(212, 218, 234), accent: c(79, 70, 229), accent2: c(14, 165, 233), text: c(24, 28, 45), sub: c(100, 108, 135) },
];

pub fn parse_hex(s: &str) -> Option<Color32> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some(Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

pub fn from_def(d: &ThemeDef) -> Option<Skin> {
    if d.name.trim().is_empty() {
        return None;
    }
    let bg = parse_hex(&d.bg)?;
    let accent = parse_hex(&d.accent)?;
    let dark = d.dark.unwrap_or(true);
    let text = parse_hex(&d.text).unwrap_or(if dark { c(235, 238, 245) } else { c(24, 28, 45) });
    let opt = |s: &str, f: Color32| parse_hex(s).unwrap_or(f);
    Some(Skin {
        name: Box::leak(d.name.clone().into_boxed_str()),
        dark,
        bg,
        panel: opt(&d.panel, mix(bg, text, 0.04)),
        elevated: opt(&d.elevated, mix(bg, text, 0.08)),
        hover: opt(&d.hover, mix(bg, text, 0.13)),
        border: opt(&d.border, mix(bg, text, 0.16)),
        accent,
        accent2: opt(&d.accent2, accent),
        text,
        sub: opt(&d.sub, mix(text, bg, 0.45)),
    })
}

pub fn apply(ctx: &egui::Context, t: &Skin) {
    let mut v = if t.dark { Visuals::dark() } else { Visuals::light() };
    v.override_text_color = Some(t.text);
    v.panel_fill = t.bg;
    v.window_fill = t.panel;
    v.window_stroke = Stroke::new(1.0, t.border);
    v.window_rounding = Rounding::same(14.0);
    v.menu_rounding = Rounding::same(12.0);
    v.extreme_bg_color = t.elevated;
    v.faint_bg_color = t.elevated;
    let r = Rounding::same(9.0);
    v.widgets.noninteractive.bg_fill = t.panel;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.border);
    v.widgets.noninteractive.rounding = r;
    v.widgets.inactive.bg_fill = t.elevated;
    v.widgets.inactive.weak_bg_fill = t.elevated;
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.inactive.rounding = r;
    v.widgets.hovered.bg_fill = t.hover;
    v.widgets.hovered.weak_bg_fill = t.hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, t.accent);
    v.widgets.hovered.rounding = r;
    v.widgets.active.bg_fill = t.hover;
    v.widgets.active.weak_bg_fill = t.hover;
    v.widgets.active.bg_stroke = Stroke::new(1.0, t.accent);
    v.widgets.active.rounding = r;
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(t.accent.r(), t.accent.g(), t.accent.b(), 70);
    v.selection.stroke = Stroke::new(1.0, t.accent);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.text_styles.insert(TextStyle::Body, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(12.0));
    });
}
