//! What the stroke does to the place it happens in: air it drags along and ground it burns. Shared by every hot body.
use super::Ctx;
use crate::{math::*, stage::*};

fn fbm(p: V3) -> f32 { noise(p) * 0.55 + noise(p * 2.07 + v3(3.1, 7.7, 1.3)) * 0.29 + noise(p * 4.3 + v3(9.2, 1.1, 5.4)) * 0.16 }

/// How far the cut comes down at the hit rather than going round: 0 level, 1 overhead.
pub fn falling(c: &Ctx) -> f32 { sat(-c.sw.tangent(c.sw.spec.hit, 1.0).y * 1.5) }

/// What the dragged air is made of.
pub struct Air {
    /// Share of the cover that soot of a flame has.
    pub thick: f32,
    /// Colour of the particles, as a multiple of soot.
    pub tint: V3,
    /// Light the body throws on them from inside.
    pub light: V3,
}

/// Air the stroke drags along: billows of fine particles close to the body, long along its way, lit from its side.
pub fn air(c: &Ctx, f: &mut Frame, kind: &Air) {
    let (tint, light) = (kind.tint, kind.light);
    let (sw, t, l) = (c.sw, c.t, c.sw.len);
    let cam = f.cam;
    let u1 = sw.head(t).min(1.0);
    let late = 1.0 - smooth(0.45, 0.95, t);
    let mut m = Mesh::default();
    for i in 0..90u32 {
        let q = |k: u32| h1(i + 41000, k);
        let u = u1 * q(1).powf(0.8);
        let age = t - sw.pass(u) + 0.03;
        let run = 1.0 - (-age * 5.0).exp();
        let far = q(2).powf(1.5) * 0.95;
        let mut p = sw.at(u, 1.0, 0.0) + sw.dir(u) * (far * run * l) - sw.tangent(u, 1.0) * (0.55 * far * run * l) + UP * ((0.10 + 0.55 * q(3)) * l * run);
        p.y = p.y.max(0.16 * l);
        let r = l * (0.20 + 0.26 * q(5).powi(2)) * (0.5 + 0.8 * run);
        let k = smooth(0.03, 0.17, age) * (1.0 - 0.7 * far / 0.95) * (0.4 + 0.6 * q(6)) * late * smooth(0.02, 0.15, u);
        let hot = (1.0 - 0.75 * far / 0.95) * (-age * 3.5).exp() + 1.2 / (1.0 + ((p - sw.hit_point).len() / (0.7 * l)).powi(2)) * smooth(0.0, 0.03, t - sw.hit_tau()) * (-(t - sw.hit_tau()).max(0.0) * 4.0).exp();
        let g = sw.tangent(u, 1.0);
        let (x, y) = (g.dot(cam.right()), g.dot(cam.up()));
        let go = (cam.right() * x + cam.up() * y) * (1.0 / (x * x + y * y).sqrt().max(1e-3));
        let across = go.cross(cam.forward());
        m.quad([(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| {
            let mut q = p + go * (a * r * 1.7) + across * (b * r);
            if q.y < 0.03 { q = q.lerp(cam.eye, (0.03 - q.y) / (cam.eye.y - q.y).max(0.1)); }
            let mut v = Vertex::new(q, [a, b]); v.c = [k, hot, 0.0, 0.0]; v
        }));
    }
    // over a cut that comes down the smoke stands against the sky, where a little is plenty
    let falls = falling(c);
    let thick = (0.74 - 0.24 * falls) * kind.thick;
    let mid = sw.centre * (1.0 / l);
    let e1 = sw.dir(0.25).norm();
    let axis = e1.cross(sw.dir(0.55)).norm();
    let e2 = axis.cross(e1);
    f.draw(&m, Blend::Premul, move |q| {
        let r2 = q.uv[0].powi(2) + q.uv[1].powi(2);
        if r2 >= 1.0 { return [0.0; 4]; }
        let s = q.p * (1.0 / l);
        let bend = v3(noise(s * 1.8 + v3(0.0, t, 4.0)) - 0.5, noise(s * 1.8 + v3(7.0, 0.0, t)) - 0.5, 0.0);
        let fld = |s: V3| {
            let o = s - mid;
            let (x, y) = (o.dot(e1), o.dot(e2));
            let r = (x * x + y * y).sqrt();
            let a = x.atan2(y) + r * 0.7;
            let w = v3(a.sin() * 2.1 + bend.x * 1.7, r * 2.3 + bend.y * 1.9, a.cos() * 2.1 + o.dot(axis) * 2.3 - t * 1.2);
            let round = o * 2.6 + bend * 1.2 - UP * (t * 1.6);
            let puff = |k: f32| 1.0 - (noise(round * k) * 2.0 - 1.0).abs();
            noise(w * 1.4) * 0.40 + puff(1.0) * 0.26 + puff(2.3) * 0.20 + noise(w * 8.0) * 0.14 - 0.06
        };
        let n = fld(s);
        let lit = smooth(-0.06, 0.09, n - fld(s + v3(0.45, 0.8, 0.4) * 0.12));
        let a = (1.0 - r2).powf(1.5) * q.c[0] * smooth(0.40, 0.62, n) * thick;
        let col = tint * v3(0.026, 0.023, 0.022).lerp(v3(0.092, 0.085, 0.079), lit) + light * (q.c[1].powi(2) * (1.0 - lit));
        [col.x * a, col.y * a, col.z * a, a]
    });
}

/// Burnt ground under the stroke and round the target: char that only darkens, with coals that cool in patches.
/// `forks` adds the fern of burnt veins that a discharge leaves where it runs out along the floor.
pub fn ground(c: &Ctx, f: &mut Frame, amt: f32, forks: f32, ember: impl Fn(f32) -> V3 + Sync) {
    if !f.ground { return; }
    let (sw, t, l) = (c.sw, c.t, c.sw.len);
    let runs = super::bolt::trunks(c);
    let pts: Vec<(V3, f32, f32)> = (0..48).filter_map(|i| {
        let u = (i as f32 + 0.5) / 48.0;
        let age = t - sw.pass(u);
        let p = sw.at(u, 0.74, 0.0);
        (age > 0.0).then(|| (v3(p.x, 0.0, p.z), age, smooth(1.6 * l, 0.4 * l, p.y) * smooth(0.0, 0.12, u)))
    }).collect();
    let a = t - sw.hit_tau();
    let foot = v3(sw.target.x, 0.0, sw.target.z);
    let mid = v3(sw.centre.x, 0.012, sw.centre.z);
    let size = 2.6 * l;
    let v = |x: f32, z: f32| Vertex::new(mid + v3(x * size, 0.0, z * size), [x, z]);
    let mut m = Mesh::default();
    m.quad([v(-1.0, -1.0), v(1.0, -1.0), v(1.0, 1.0), v(-1.0, 1.0)]);
    let fade = 1.0 - smooth(0.85, 1.08, t);
    f.draw(&m, Blend::Premul, move |q| {
        let p = v3(q.p.x, 0.0, q.p.z);
        // swept: long round the turn, fine across it
        let o = (p - v3(mid.x, 0.0, mid.z)) * (1.0 / l);
        let r = (o.x * o.x + o.z * o.z).sqrt();
        let turn = o.x.atan2(o.z);
        let n = fbm(v3(turn.sin() * 1.5, r * 5.5 + (noise(p * (2.0 / l)) - 0.5) * 2.0, turn.cos() * 1.5));
        let fine = noise(p * (22.0 / l)) * 0.6 + noise(p * (55.0 / l)) * 0.4;
        let (mut soot, mut heat) = (0.0f32, 0.0f32);
        for (o, age, k) in &pts {
            let d = (p - *o).len() / l + (n - 0.5) * 0.50;
            let w = smooth(0.46, 0.04, d) * k * smooth(0.0, 0.05, *age);
            soot = soot.max(w);
            heat = heat.max(w * (-age * 3.0).exp());
        }
        if a > 0.0 {
            let d = (p - foot).len() / l + (n - 0.5) * 0.7;
            let w = smooth(0.85, 0.15, d) * smooth(0.0, 0.06, a);
            soot = soot.max(w); heat = heat.max(w * (-a * 2.5).exp());
        }
        let k = soot * (0.72 + 0.28 * smooth(0.30, 0.65, fine)) * 0.72 * fade * amt;
        // a fire leaves coals; a discharge leaves hairline cracks, lit for a moment
        let coal = if forks > 0.0 {
            let w = p * (6.0 / l) + v3(n, 0.0, fine) * 1.2;
            heat * heat * smooth(0.045, 0.0, (noise(w) - 0.5).abs()) * smooth(0.45, 0.60, noise(p * (2.3 / l) + v3(5.0, 0.0, 2.0)))
        } else { heat * smooth(0.56, 0.70, fine) * smooth(0.42, 0.58, n) };
        let mut hot = ember(coal);
        let mut k = k;
        if forks > 0.0 && a > 0.0 {
            // a vein is where a warped distance to a run crosses zero; its twigs are the same at a third the size
            let o = (p - foot) * (1.0 / l);
            let mut vein = 0.0f32;
            for (i, (go, long)) in runs.iter().enumerate() {
                let (x, y) = (o.x * go.x + o.z * go.z, o.x * go.z - o.z * go.x);
                let long = long / l + 0.2;
                if x < 0.05 || x > long { continue; }
                let e = 1.0 - x / long;
                for (n, (freq, amp, w)) in [(2.6f32, 0.16f32, 0.022f32), (3.4, 0.26, 0.012), (4.6, 0.34, 0.008)].into_iter().enumerate() {
                    for side in 0..=n.min(1) {
                        let s = (i * 7 + n * 31 + side * 3) as f32;
                        let at = |x: f32| (noise(v3(x * freq, s, 3.0)) - 0.5 + 0.35 * (noise(v3(x * freq * 3.1, s, 8.0)) - 0.5)) * 2.0 * amp * smooth(0.0, 0.5, x) + (side as f32 * 2.0 - 1.0) * n.min(1) as f32 * 0.22 * x;
                        let (here, slope) = (at(x), (at(x + 0.01) - at(x - 0.01)) * 50.0);
                        vein = vein.max(smooth(w * (0.4 + e), 0.0, (y - here).abs() / (1.0 + slope * slope).sqrt()) * smooth(0.0, 0.25, e));
                    }
                }
            }
            let vein = vein * forks;
            k = k.max(0.85 * vein * fade);
            // the live channels are the light: the burn only smoulders
            hot += ember(0.55) * (0.5 * vein * smooth(0.06, 0.14, a) * (-a * 5.0).exp());
        }
        [0.018 * k + hot.x * fade, 0.015 * k + hot.y * fade, 0.013 * k + hot.z * fade, k]
    });
}

/// The same two layers for a churning liquid: its fumes, and ground it has eaten into. Heavy clean liquid brings its own
/// spray (see `claws`). Pure light gets neither: tried, and it reads as dirt by day and as a dull cloud by night.
pub fn fumes(c: &Ctx, f: &mut Frame) {
    let (l, pal) = (&c.el.look, &c.el.pal);
    let amt = l.sheet * smooth(0.5, 0.8, l.curl) * (1.0 - l.burn.max(l.bolts).max(l.claws)) * (1.0 - l.lines);
    if amt <= 0.05 { return; }
    let glow = pal.edge;
    ground(c, f, 0.9 * amt, 0.0, move |heat| glow * (0.12 * heat));
    air(c, f, &Air { thick: 0.75 * amt, tint: v3(0.35, 0.35, 0.35) + pal.at(0.3) * 3.0, light: pal.at(0.5) * (0.35 * amt) });
}
