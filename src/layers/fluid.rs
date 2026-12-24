//! Wet light on heavy liquid: the sheet's relief becomes one smoothed front depth, and normals taken from that depth
//! carry reflections, glints and foam over the painted colour. The paint alone reads as silk, the light alone as jelly.
use super::{body, Ctx};
use crate::{math::*, stage::*};
use rayon::prelude::*;

/// One picture-sized layer of liquid.
struct Layer {
    w: usize,
    h: usize,
    /// View depth of the nearest surface, metres; infinite where there is none.
    z: Vec<f32>,
    /// Metres of liquid along the view ray.
    t: Vec<f32>,
    /// Share of the liquid that is air bubbles.
    foam: Vec<f32>,
    /// 0 the deep inner side of the nearest surface, 1 its bright lip.
    lip: Vec<f32>,
}

struct Hit { facing: f32, uv: [f32; 2], c: [f32; 4] }

impl Layer {
    fn new(w: usize, h: usize) -> Layer { Layer { w, h, z: vec![f32::INFINITY; w * h], t: vec![0.0; w * h], foam: vec![0.0; w * h], lip: vec![0.0; w * h] } }
    /// Rasterise `m`; `f` gives [metres towards the eye, thickness added, foam, lip] for a covered pixel, or nothing.
    fn add(&mut self, cam: &Camera, m: &Mesh, scene: &[f32], f: impl Fn(&Hit) -> Option<[f32; 4]> + Sync) {
        let (w, h) = (self.w, self.h);
        let pr: Vec<(f32, f32, f32)> = m.v.par_iter().map(|v| cam.project(v.p)).collect();
        const BAND: usize = 24;
        let mut bins: Vec<Vec<u32>> = vec![vec![]; h.div_ceil(BAND)];
        for (k, t) in m.i.iter().enumerate() {
            let q = t.map(|i| pr[i as usize]);
            if q.iter().any(|q| q.2 < 0.1 || !q.0.is_finite()) { continue; }
            let (lo, hi) = (q[0].1.min(q[1].1).min(q[2].1), q[0].1.max(q[1].1).max(q[2].1));
            if hi < 0.0 || lo >= h as f32 { continue; }
            for b in &mut bins[lo.max(0.0) as usize / BAND..=(hi as usize).min(h - 1) / BAND] { b.push(k as u32); }
        }
        self.z.par_chunks_mut(BAND * w).zip(self.t.par_chunks_mut(BAND * w)).zip(self.foam.par_chunks_mut(BAND * w)).zip(self.lip.par_chunks_mut(BAND * w)).enumerate().for_each(|(b, (((zs, ts), fs), ls))| {
            let y0 = b * BAND;
            for &k in &bins[b] {
                let t = m.i[k as usize];
                let [a, bb, c] = t.map(|i| pr[i as usize]);
                let area = (bb.0 - a.0) * (c.1 - a.1) - (bb.1 - a.1) * (c.0 - a.0);
                if area.abs() < 1e-6 { continue; }
                let v = t.map(|i| &m.v[i as usize]);
                let xl = a.0.min(bb.0).min(c.0).max(0.0) as usize;
                let xh = (a.0.max(bb.0).max(c.0).ceil().max(0.0) as usize).min(w);
                let yl = (a.1.min(bb.1).min(c.1).max(0.0) as usize).max(y0);
                let yh = (a.1.max(bb.1).max(c.1).ceil().max(0.0) as usize).min((y0 + BAND).min(h));
                for y in yl..yh { for x in xl..xh {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let e = |p: (f32, f32, f32), q: (f32, f32, f32)| ((q.0 - p.0) * (py - p.1) - (q.1 - p.1) * (px - p.0)) / area;
                    let (w0, w1, w2) = (e(bb, c), e(c, a), e(a, bb));
                    // half-open, so a shared edge is counted once
                    if w0 < 0.0 || w1 < 0.0 || w2 <= 0.0 { continue; }
                    let q = [w0 / a.2, w1 / bb.2, w2 / c.2];
                    let z = 1.0 / (q[0] + q[1] + q[2]);
                    let i = (y - y0) * w + x;
                    if z >= scene[y * w + x] { continue; }
                    let q = q.map(|q| q * z);
                    let mixv = |g: &dyn Fn(&Vertex) -> f32| g(v[0]) * q[0] + g(v[1]) * q[1] + g(v[2]) * q[2];
                    let n = (v[0].n * q[0] + v[1].n * q[1] + v[2].n * q[2]).norm();
                    let hit = Hit { facing: -n.dot(cam.ray(px, py)), uv: std::array::from_fn(|j| mixv(&|v| v.uv[j])), c: std::array::from_fn(|j| mixv(&|v| v.c[j])) };
                    let Some([toward, add, foam, lip]) = f(&hit) else { continue };
                    if z - toward < zs[i] { zs[i] = z - toward; ls[i] = lip; }
                    ts[i] += add;
                    if add > 0.0 { fs[i] = fs[i].max(foam); }
                } }
            }
        });
    }
    /// Smooth the front depth over `metres`, only across surfaces closer together than `gap`.
    fn smooth(&mut self, cam: &Camera, metres: f32, gap: f32) {
        let (w, h) = (self.w as i32, self.h as i32);
        for (dx, dy) in [(1, 0), (0, 1)] {
            let src = std::mem::take(&mut self.z);
            self.z = (0..src.len()).into_par_iter().map(|i| {
                let z = src[i];
                if !z.is_finite() { return z; }
                let (x, y) = (i as i32 % w, i as i32 / w);
                let r = (metres * cam.pixels(z)).clamp(1.0, 60.0);
                let step = (r / 8.0).max(1.0);
                let (mut s, mut ws) = (z, 1.0);
                for k in 1..=8 {
                    let o = k as f32 * step;
                    let g = (-2.0 * (o / r).powi(2)).exp();
                    // both sides or none: a one-sided mean bends the surface at an edge
                    let at = |sg: i32| { let (x, y) = (x + dx * sg * o as i32, y + dy * sg * o as i32); if x < 0 || y < 0 || x >= w || y >= h { return None; } let q = src[(y * w + x) as usize]; (q.is_finite() && (q - z).abs() < gap).then_some(q) };
                    if let (Some(a), Some(b)) = (at(1), at(-1)) { s += (a + b) * g; ws += 2.0 * g; }
                }
                s / ws
            }).collect();
        }
    }
}

/// Lace of bubbles: `amount` 0..1 closes the lace into solid white, `p` places it.
fn froth(amount: f32, p: V3) -> f32 {
    if amount <= 0.01 { return 0.0; }
    let ridge = |q: V3| 1.0 - (2.0 * noise(q) - 1.0).abs();
    let bend = noise(p * 0.45) * 2.0;
    let lace = 0.6 * ridge(p + v3(bend, bend, 0.0)) + 0.4 * ridge(p * 2.6 + v3(0.0, bend, 9.0));
    smooth(1.02 - 0.75 * amount, 1.12 - 0.60 * amount, lace + 0.12)
}

/// Light arriving from direction `d`: a cool sky over a dark ground, a broad key and a rim behind.
fn sky(d: V3, key: V3, rim: V3) -> V3 {
    let up = d.y;
    let base = if up > 0.0 { v3(0.50, 0.62, 0.78).lerp(v3(0.13, 0.25, 0.52), smooth(0.0, 0.8, up)) } else { v3(0.30, 0.36, 0.44).lerp(v3(0.015, 0.020, 0.03), smooth(0.0, 0.25, -up)) };
    base + v3(1.0, 0.97, 0.92) * (2.6 * smooth(0.80, 0.97, d.dot(key)) + 14.0 * smooth(0.985, 0.996, d.dot(key))) + v3(0.8, 0.95, 1.0) * (1.6 * smooth(0.86, 0.97, d.dot(rim)))
}

/// Wet light on heavy liquid: painted colour underneath, and over it relief, reflections, glints and foam.
pub fn wet(c: &Ctx, f: &mut Frame) {
    let (t, l) = (c.t, c.sw.len);
    let cam = f.cam;
    let (w, h) = (cam.w, cam.h);
    let Some(m) = body::sheet_mesh(c) else { return };
    let grain = c.grain();
    let relief = |q: &Hit| {
        let (u, v) = (q.uv[0], q.uv[1]);
        let fl = body::flow(c, q.uv, [q.c[0], q.c[1], q.c[2]]);
        if fl.cover < 0.10 { return None; }
        let g = u * grain;
        // currents: each octave rides on the one before, so they wander instead of combing the stroke
        let w1 = noise(v3(g * 5.0 - t * 4.0, v * 2.6, 44.0)) - 0.5;
        let s = v + 0.30 * w1;
        let broad = noise(v3(g * 4.5 - t * 5.0, s * 4.5, 11.0));
        let mid = noise(v3(g * 11.0 - t * 9.0 + broad * 1.5, s * 11.0, 23.0));
        let fine = noise(v3(g * 28.0 - t * 15.0 + mid * 2.0, s * 27.0, 37.0));
        let relief = 0.55 * broad + 0.30 * mid + 0.15 * (1.0 - (2.0 * fine - 1.0).abs());
        let belly = (smooth(0.02, 0.55, v) * smooth(1.02, 0.80, v)).powf(0.7);
        let thick = l * (0.030 + 0.20 * belly) * (0.25 + 1.5 * relief) * fl.cover.sqrt() / q.facing.abs().max(0.25);
        // air is beaten in along the lip, and most of it where the crest breaks
        let lip = 0.42 + 0.10 * smooth(0.55, 0.95, u);
        // it gathers on the streaks and leaves the troughs between them clear
        let foam = lip * smooth(0.74, 0.99, v + (mid - 0.5) * 0.40) * mix(0.45, 1.25, smooth(0.62, 0.36, fl.a * 0.4 + fl.b * 0.6));
        Some([thick * 0.5, thick, froth(foam, v3(g * 34.0 - t * 14.0, s * 13.0, 3.0)), smooth(0.35, 0.75, v)])
    };
    let mut y = Layer::new(w, h);
    y.add(&cam, &m, f.depth(), relief);
    y.smooth(&cam, 0.008 * l, 0.12 * l);
    let pal = &c.el.pal;
    let tint = pal.at(0.6);
    let key = (cam.up() * 0.75 - cam.right() * 0.50 - cam.forward() * 0.35).norm();
    let rim = (cam.up() * 0.35 + cam.right() * 0.55 + cam.forward() * 0.75).norm();
    let late = (1.0 - smooth(0.82, 1.06, t)) * c.el.look.opacity;
    let (z, th, fo) = (&y.z, &y.t, &y.foam);
    let point = |x: i32, yy: i32| -> Option<V3> {
        if x < 0 || yy < 0 || x >= w as i32 || yy >= h as i32 { return None; }
        let d = z[yy as usize * w + x as usize];
        if !d.is_finite() { return None; }
        let r = cam.ray(x as f32 + 0.5, yy as f32 + 0.5);
        Some(cam.eye + r * (d / r.dot(cam.forward())))
    };
    let layer: Vec<Option<(V3, f32)>> = (0..w * h).into_par_iter().map(|i| {
        let (x, yy) = ((i % w) as i32, (i / w) as i32);
        let p = point(x, yy)?;
        let view = cam.ray(x as f32 + 0.5, yy as f32 + 0.5);
        // the smaller of the two one-sided differences keeps silhouettes sharp
        let diff = |dx: i32, dy: i32| {
            let a = point(x + dx, yy + dy).map(|q| q - p);
            let b = point(x - dx, yy - dy).map(|q| p - q);
            match (a, b) { (Some(a), Some(b)) => Some(if a.dot(cam.forward()).abs() < b.dot(cam.forward()).abs() { a } else { b }), (a, b) => a.or(b) }
        };
        let mut n = match (diff(1, 0), diff(0, 1)) { (Some(a), Some(b)) => a.cross(b).norm(), _ => -view };
        if n.dot(view) > 0.0 { n = -n; }
        let face = sat(-n.dot(view));
        let paint = f.behind(x as f32, yy as f32);
        let lit = sat(0.5 + 0.5 * n.dot(key));
        let from = sky(view.reflect(n), key, rim);
        let fres = 0.04 + 0.96 * (1.0 - face).powi(5);
        let mirror = from.lerp(tint * from.peak(), 0.6) * (fres.min(0.6) * (0.35 + 0.65 * y.lip[i]));
        let glint = pal.core * (smooth(0.988, 0.998, view.reflect(n).dot(key)) * 2.4);
        // already bright paint takes less extra light, or the lip burns out to one white patch
        let room = sat(1.15 - paint.peak() * 0.75);
        let mut col = paint * (0.62 + mix(0.34, 0.62, room) * lit) + mirror * room + glint;
        // foam is grainy, shaded by its own bumps, and leaves the water tinted under its thin parts
        let foam = sat(fo[i]);
        let q = p * (1.0 / l);
        let grain = noise(q * 38.0) * 0.6 + noise(q * 90.0) * 0.4;
        let froth = tint.lerp(pal.core, smooth(0.32, 0.66, grain + 0.20 * foam)) * ((0.60 + 0.80 * lit) * (0.75 + 0.5 * grain));
        col = col.lerp(froth, foam * 0.8);
        Some((col, smooth(0.0, 0.02 * l, th[i]) * late))
    }).collect();
    f.over(&layer);
}
