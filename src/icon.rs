
pub fn rgba(size: u32, accent: [u8; 3], bg: [u8; 3]) -> Vec<u8> {
    let s = size as f32;
    let px = 1.0 / s;
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let p = ((x as f32 + 0.5) / s, (y as f32 + 0.5) / s);
            let q = ((p.0 - 0.5).abs() - 0.28, (p.1 - 0.5).abs() - 0.28);
            let d_box = (q.0.max(0.0).powi(2) + q.1.max(0.0).powi(2)).sqrt() + q.0.max(q.1).min(0.0) - 0.22;
            let a_box = cov(d_box, px);
            let ring = (((p.0 - 0.43).powi(2) + (p.1 - 0.43).powi(2)).sqrt() - 0.21).abs() - 0.045;
            let handle = seg(p, (0.585, 0.585), (0.80, 0.80)) - 0.05;
            let a_fg = cov(ring.min(handle), px);
            for i in 0..3 {
                out.push((bg[i] as f32 * (1.0 - a_fg) + accent[i] as f32 * a_fg) as u8);
            }
            out.push((a_box * 255.0) as u8);
        }
    }
    out
}

fn cov(d: f32, px: f32) -> f32 {
    (0.5 - d / px).clamp(0.0, 1.0)
}

fn seg(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let pa = (p.0 - a.0, p.1 - a.1);
    let ba = (b.0 - a.0, b.1 - a.1);
    let h = ((pa.0 * ba.0 + pa.1 * ba.1) / (ba.0 * ba.0 + ba.1 * ba.1)).clamp(0.0, 1.0);
    ((pa.0 - ba.0 * h).powi(2) + (pa.1 - ba.1 * h).powi(2)).sqrt()
}
