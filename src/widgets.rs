use crate::theme::Skin;
use eframe::egui::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

pub fn fade(c: Color32, a: f32) -> Color32 {
    let [r, g, b, al] = c.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, (al as f32 * a.clamp(0.0, 1.0)) as u8)
}
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}
pub fn ease_in(t: f32) -> f32 {
    t * t
}
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 }
}

pub fn fmt_num(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
pub fn fmt_compact(n: usize) -> String {
    if n >= 1_000_000 {
        format!("{:.2}M", n as f64 / 1e6)
    } else if n >= 10_000 {
        format!("{:.1}K", n as f64 / 1e3)
    } else {
        fmt_num(n)
    }
}
pub fn human(n: u64) -> String {
    const U: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let (mut v, mut i) = (n as f64, 0);
    while v >= 1024.0 && i < 4 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 { format!("{n} B") } else { format!("{v:.1} {}", U[i]) }
}
pub fn time_parts(ms: f32) -> (String, &'static str) {
    if ms >= 1000.0 {
        (format!("{:.2}", ms / 1000.0), "s")
    } else if ms >= 100.0 {
        (format!("{ms:.0}"), "ms")
    } else if ms >= 10.0 {
        (format!("{ms:.1}"), "ms")
    } else if ms >= 0.01 {
        (format!("{ms:.2}"), "ms")
    } else {
        ("<0.01".to_string(), "ms")
    }
}
pub fn fmt_time(ms: f32) -> String {
    let (n, u) = time_parts(ms);
    format!("{n} {u}")
}
pub fn fmt_date(ts: u32) -> String {
    if ts == 0 {
        return "-".into();
    }
    chrono::DateTime::<chrono::Utc>::from_timestamp(ts as i64, 0)
        .map(|d| d.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "-".into())
}

pub fn paint_magnifier(p: &Painter, c: Pos2, size: f32, col: Color32, w: f32, prog: f32) {
    let r = size * 0.30;
    let lens = c + vec2(-0.08, -0.08) * size;
    let n = 72usize;
    let upto = (n as f32 * (prog * 1.6).min(1.0)) as usize;
    let pts: Vec<Pos2> = (0..=upto)
        .map(|i| {
            let a = FRAC_PI_4 + i as f32 / n as f32 * TAU;
            lens + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    if pts.len() > 1 {
        p.add(Shape::line(pts, Stroke::new(w, col)));
    }
    let hp = ((prog - 0.6) / 0.4).clamp(0.0, 1.0);
    if hp > 0.0 {
        let d = vec2(0.7071, 0.7071);
        let a = lens + d * r;
        let b = lens + d * (r + size * 0.36 * hp);
        p.line_segment([a, b], Stroke::new(w * 1.5, col));
        p.circle_filled(b, w * 0.75, col);
    }
}

pub fn win_btn(ui: &mut Ui, th: &Skin, kind: u8) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(38.0, 28.0), Sense::click());
    let hv = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
    let hover_bg = if kind == 2 { Color32::from_rgb(232, 17, 35) } else { th.hover };
    let p = ui.painter();
    p.rect_filled(rect, 8.0, fade(hover_bg, hv));
    let col = if kind == 2 && hv > 0.5 { Color32::WHITE } else { th.text };
    let c = rect.center();
    let s = Stroke::new(1.5, col);
    match kind {
        0 => {
            p.line_segment([c + vec2(-5.0, 3.0), c + vec2(5.0, 3.0)], s);
        }
        1 => {
            p.rect_stroke(Rect::from_center_size(c, vec2(10.0, 10.0)), 2.0, s);
        }
        _ => {
            p.line_segment([c + vec2(-5.0, -5.0), c + vec2(5.0, 5.0)], s);
            p.line_segment([c + vec2(-5.0, 5.0), c + vec2(5.0, -5.0)], s);
        }
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn icon_btn(
    ui: &mut Ui,
    th: &Skin,
    id: Id,
    center: Pos2,
    size: f32,
    active: bool,
    tip: &str,
    draw: impl FnOnce(&Painter, Pos2, f32, Color32),
) -> Response {
    let rect = Rect::from_center_size(center, vec2(size, size));
    let resp = ui.interact(rect, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let hv = ui.ctx().animate_bool_with_time(id.with("hv"), resp.hovered(), 0.12);
    let p = ui.painter();
    let bg = if active { fade(th.accent, 0.16) } else { fade(th.hover, hv) };
    let st = if active { Stroke::new(1.0, fade(th.accent, 0.7)) } else { Stroke::new(1.0, fade(th.border, hv)) };
    p.rect(rect, 11.0, bg, st);
    draw(p, center, size * 0.56, if active { th.accent } else { mix(th.sub, th.text, hv) });
    resp.on_hover_text(tip)
}

pub fn checkbox(ui: &mut Ui, th: &Skin, v: &mut bool, label: &str) -> Response {
    let g = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(13.5), th.text);
    let (rect, mut resp) = ui.allocate_exact_size(vec2(30.0 + g.size().x, 26.0), Sense::click());
    if resp.clicked() {
        *v = !*v;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(resp.id, *v, 0.14);
    let hv = if resp.hovered() { 1.0 } else { 0.0 };
    let bx = Rect::from_min_size(rect.min + vec2(0.0, 4.0), vec2(18.0, 18.0));
    let p = ui.painter();
    p.rect(bx, 5.0, mix(th.elevated, th.accent, t), Stroke::new(1.3, mix(mix(th.border, th.sub, hv), th.accent, t)));
    if t > 0.02 {
        let (a, b, c) = (bx.min + vec2(4.5, 9.5), bx.min + vec2(7.8, 12.8), bx.min + vec2(13.6, 5.6));
        let s = Stroke::new(2.0, Color32::WHITE);
        p.line_segment([a, a.lerp(b, (t * 2.0).min(1.0))], s);
        if t > 0.5 {
            p.line_segment([b, b.lerp(c, (t - 0.5) * 2.0)], s);
        }
    }
    p.galley(pos2(rect.min.x + 28.0, rect.center().y - g.size().y / 2.0), g, th.text);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn radio(ui: &mut Ui, th: &Skin, selected: bool, label: &str) -> Response {
    let g = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(13.5), th.text);
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0 + g.size().x, 26.0), Sense::click());
    let t = ui.ctx().animate_bool_with_time(resp.id, selected, 0.14);
    let c = pos2(rect.min.x + 9.0, rect.center().y);
    let hv = if resp.hovered() { 1.0 } else { 0.0 };
    let p = ui.painter();
    p.circle(c, 9.0, th.elevated, Stroke::new(1.3, mix(mix(th.border, th.sub, hv), th.accent, t)));
    p.circle_filled(c, 4.6 * t, th.accent);
    p.galley(pos2(rect.min.x + 28.0, rect.center().y - g.size().y / 2.0), g, th.text);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn toggle(ui: &mut Ui, th: &Skin, v: &mut bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(46.0, 26.0), Sense::click());
    if resp.clicked() {
        *v = !*v;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(resp.id, *v, 0.16);
    let p = ui.painter();
    p.rect(rect, 13.0, mix(th.elevated, th.accent, t), Stroke::new(1.0, mix(th.border, th.accent, t)));
    let x = lerp(rect.left() + 13.0, rect.right() - 13.0, t);
    p.circle_filled(pos2(x, rect.center().y), 9.0, Color32::WHITE);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn chip(ui: &mut Ui, th: &Skin, label: &str) -> Response {
    let g = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(12.5), th.accent);
    let (rect, resp) = ui.allocate_exact_size(vec2(g.size().x + 40.0, 26.0), Sense::click());
    let hv = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
    let p = ui.painter();
    p.rect(rect, 13.0, fade(th.accent, 0.12 + 0.1 * hv), Stroke::new(1.0, fade(th.accent, 0.55)));
    p.galley(pos2(rect.min.x + 12.0, rect.center().y - g.size().y / 2.0), g, th.accent);
    let c = pos2(rect.right() - 14.0, rect.center().y);
    let s = Stroke::new(1.4, th.accent);
    p.line_segment([c + vec2(-3.0, -3.0), c + vec2(3.0, 3.0)], s);
    p.line_segment([c + vec2(-3.0, 3.0), c + vec2(3.0, -3.0)], s);
    resp.on_hover_text("Remove filter").on_hover_cursor(CursorIcon::PointingHand)
}

pub fn button(ui: &mut Ui, th: &Skin, label: &str) -> Response {
    let g = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(13.5), th.text);
    let (rect, resp) = ui.allocate_exact_size(vec2(g.size().x + 32.0, 34.0), Sense::click());
    let hv = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
    ui.painter().rect(rect, 12.0, mix(th.elevated, th.hover, hv), Stroke::new(1.0, mix(th.border, th.accent, hv)));
    ui.painter().galley(pos2(rect.left() + 16.0, rect.center().y - g.size().y / 2.0), g, th.text);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn primary_button(ui: &mut Ui, th: &Skin, label: &str, enabled: bool, pulse: f32) -> Response {
    let fg = if enabled { Color32::WHITE } else { th.sub };
    let g = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(13.5), fg);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(vec2(g.size().x + 36.0, 36.0), sense);
    let hv = ui.ctx().animate_bool_with_time(resp.id, resp.hovered() && enabled, 0.12);
    let fill = if enabled { mix(th.accent, th.accent2, hv * 0.4 + pulse * 0.6) } else { th.elevated };
    ui.painter().rect(rect, 12.0, fill, Stroke::new(1.0, if enabled { fade(Color32::WHITE, 0.25) } else { th.border }));
    ui.painter().galley(pos2(rect.left() + 18.0, rect.center().y - g.size().y / 2.0), g, fg);
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

pub fn pill(ui: &mut Ui, th: &Skin, label: &str, active: bool) -> Response {
    let g = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(13.0), th.text);
    let (rect, resp) = ui.allocate_exact_size(g.size() + vec2(24.0, 10.0), Sense::click());
    let hv = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
    let t = ui.ctx().animate_bool_with_time(resp.id.with("a"), active, 0.16);
    let bg = mix(mix(th.elevated, th.hover, hv), th.accent, t * 0.2);
    ui.painter().rect(rect, rect.height() / 2.0, bg, Stroke::new(1.0, mix(fade(th.border, 0.9), th.accent, t)));
    let col = mix(mix(th.sub, th.text, hv), th.accent, t);
    ui.painter().galley(pos2(rect.left() + 12.0, rect.center().y - g.size().y / 2.0), g, col);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn github_btn(ui: &mut Ui, th: &Skin) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(38.0, 28.0), Sense::click());
    let hv = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
    ui.painter().rect_filled(rect, 8.0, fade(th.hover, hv));
    crate::icons::github(ui.painter(), rect.center(), 20.0, mix(th.sub, th.text, hv), mix(th.bg, th.panel, 0.5));
    resp.on_hover_text("GitHub repository").on_hover_cursor(CursorIcon::PointingHand)
}

pub fn paint_avatar(p: &Painter, tex: TextureId, c: Pos2, r: f32) {
    let mut mesh = Mesh::with_texture(tex);
    let n = 48usize;
    mesh.vertices.push(epaint::Vertex { pos: c, uv: pos2(0.5, 0.5), color: Color32::WHITE });
    for i in 0..=n {
        let a = i as f32 / n as f32 * TAU;
        mesh.vertices.push(epaint::Vertex {
            pos: c + vec2(a.cos(), a.sin()) * r,
            uv: pos2(0.5 + 0.5 * a.cos(), 0.5 + 0.5 * a.sin()),
            color: Color32::WHITE,
        });
    }
    for i in 0..n {
        mesh.add_triangle(0, 1 + i as u32, 2 + i as u32);
    }
    p.add(Shape::mesh(mesh));
}

#[derive(Clone)]
struct Vert {
    pos: Pos2,
    col: [f32; 4],
}

fn rounded_polygon(rect: Rect, radius: f32) -> Vec<Pos2> {
    let r = radius.min(rect.width() / 2.0).min(rect.height() / 2.0).max(0.0);
    let corners = [
        (rect.right() - r, rect.top() + r, -FRAC_PI_2),
        (rect.right() - r, rect.bottom() - r, 0.0),
        (rect.left() + r, rect.bottom() - r, FRAC_PI_2),
        (rect.left() + r, rect.top() + r, PI),
    ];
    let mut pts = Vec::new();
    for (cx, cy, start) in corners {
        for i in 0..=10 {
            let a = start + i as f32 / 10.0 * FRAC_PI_2;
            pts.push(pos2(cx + a.cos() * r, cy + a.sin() * r));
        }
    }
    pts
}

fn cut(poly: Vec<Vert>, a: Pos2, b: Pos2) -> Vec<Vert> {
    let side = |p: Pos2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
    let cross = |u: &Vert, v: &Vert, su: f32, sv: f32| {
        let t = su / (su - sv);
        Vert {
            pos: u.pos + (v.pos - u.pos) * t,
            col: [
                u.col[0] + (v.col[0] - u.col[0]) * t,
                u.col[1] + (v.col[1] - u.col[1]) * t,
                u.col[2] + (v.col[2] - u.col[2]) * t,
                u.col[3] + (v.col[3] - u.col[3]) * t,
            ],
        }
    };
    let mut out = Vec::with_capacity(poly.len() + 2);
    for i in 0..poly.len() {
        let cur = &poly[i];
        let prev = &poly[(i + poly.len() - 1) % poly.len()];
        let (sc, sp) = (side(cur.pos), side(prev.pos));
        if sc >= 0.0 {
            if sp < 0.0 {
                out.push(cross(prev, cur, sp, sc));
            }
            out.push(cur.clone());
        } else if sp >= 0.0 {
            out.push(cross(prev, cur, sp, sc));
        }
    }
    out
}

pub fn glow_in(p: &Painter, c: Pos2, radius: f32, color: Color32, rect: Rect, rounding: f32) {
    let clip = rounded_polygon(rect, rounding);
    let [r, g, b, a] = color.to_array();
    let centre = Vert { pos: c, col: [r as f32, g as f32, b as f32, a as f32] };
    let n = 56;
    let ring: Vec<Vert> = (0..=n)
        .map(|i| {
            let ang = i as f32 / n as f32 * TAU;
            Vert { pos: c + vec2(ang.cos(), ang.sin()) * radius, col: [0.0; 4] }
        })
        .collect();
    let mut mesh = Mesh::default();
    for i in 0..n {
        let mut poly = vec![centre.clone(), ring[i].clone(), ring[i + 1].clone()];
        for k in 0..clip.len() {
            poly = cut(poly, clip[k], clip[(k + 1) % clip.len()]);
            if poly.len() < 3 {
                break;
            }
        }
        if poly.len() < 3 {
            continue;
        }
        let base = mesh.vertices.len() as u32;
        for v in &poly {
            mesh.colored_vertex(v.pos, Color32::from_rgba_premultiplied(v.col[0].round() as u8, v.col[1].round() as u8, v.col[2].round() as u8, v.col[3].round() as u8));
        }
        for j in 1..poly.len() - 1 {
            mesh.add_triangle(base, base + j as u32, base + j as u32 + 1);
        }
    }
    if !mesh.is_empty() {
        p.add(Shape::mesh(mesh));
    }
}
