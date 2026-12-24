//! The hit: biggest in its first frames, then collapsing.
use super::{mesh::*, Ctx};
use crate::{math::*, stage::*};

/// Screen angle of the cut at the hit: the blade's direction of travel as the camera sees it.
pub fn cut_angle(c: &Ctx, cam: &Camera) -> f32 {
    let u = c.sw.spec.hit;
    let d = c.sw.tangent(u, 0.8);
    let (x, y) = (d.dot(cam.right()), d.dot(cam.up()));
    // a blade coming straight at the eye has no screen direction: keep a rising diagonal
    if x * x + y * y < 0.04 { return 0.54; }
    let a = y.atan2(x);
    // the streak reads best as a diagonal, never dead level
    let a = if a.sin() < 0.0 { a + std::f32::consts::PI } else { a };
    a.clamp(0.45, std::f32::consts::PI - 0.45)
}

/// A soft camera-facing glow of radius `r`.
pub(super) fn orb(f: &mut Frame, p: V3, r: f32, col: V3, sharp: f32) {
    let (x, y) = (f.cam.right() * r, f.cam.up() * r);
    let mut m = Mesh::default();
    m.quad([Vertex::new(p - x - y, [-1.0, -1.0]), Vertex::new(p + x - y, [1.0, -1.0]), Vertex::new(p + x + y, [1.0, 1.0]), Vertex::new(p - x + y, [-1.0, 1.0])]);
    f.draw(&m, Blend::Add, |q| {
        let d2 = q.uv[0] * q.uv[0] + q.uv[1] * q.uv[1];
        let v = (-d2 * sharp).exp() * (1.0 - d2).max(0.0);
        [col.x * v, col.y * v, col.z * v, 0.0]
    });
}

/// The start of the swing: a short flare on the blade so the first frames already carry force.
pub fn launch(c: &Ctx, f: &mut Frame, out: &mut Lines) {
    let (sw, t) = (c.sw, c.t);
    let k = smooth(0.0, 0.025, t) * (1.0 - smooth(0.07, 0.17, t));
    if k <= 0.01 || t >= sw.hit_tau() { return; }
    let cam = f.cam;
    let l = sw.len;
    let u = sw.head(t);
    let p = sw.at(u, 0.95, 0.0);
    let tg = sw.tangent(u, 0.95);
    let em = c.el.look.emission;
    let pal = &c.el.pal;
    // along the blade and along its travel: the flare says where the stroke is going
    out.needle(&cam, p - tg * (1.0 * l * k * (1.0 - 0.5 * c.el.look.burn)), p + tg * (0.35 * l * k), 0.74, 0.012 * l, 1.8 * k * em, pal.core, 0.9);
    let d = sw.dir(u);
    // a flame starts as a flare, not as a lens star
    let em = em * (1.0 - c.el.look.burn);
    out.needle(&cam, p - d * (0.75 * l * k), p + d * (0.45 * l * k), 0.62, 0.008 * l, 1.5 * k * em, pal.edge, 0.5);
    let em = c.el.look.emission;
    orb(f, p, 0.45 * l, pal.edge * (0.55 * k * em), 3.0);
    orb(f, p, 0.12 * l, pal.core * (1.8 * k * em), 4.0);
}

/// Needle star, long cut streak through the hit and coloured air around it.
pub fn star(c: &Ctx, f: &mut Frame, out: &mut Lines) {
    let (sw, t) = (c.sw, c.t);
    let a = t - sw.hit_tau();
    if !(-0.002..0.6).contains(&a) { return; }
    let cam = f.cam;
    let (r, u) = (cam.right(), cam.up());
    let cut = cut_angle(c, &cam);
    let k = c.el.look.star;
    let em = c.el.look.emission;
    let l = sw.len;
    let o = sw.hit_point.lerp(cam.eye, 0.08);
    let grow = 1.0 - (-(a.max(0.0) + 0.012) * 45.0).exp();
    let flash = (-a.max(0.0) * 22.0).exp();
    let dir = |d: f32| r * d.cos() + u * d.sin();
    let pal = &c.el.pal;
    if k > 0.05 {
        // the streak: the cut itself, far longer than anything else
        let fade = (1.0 - smooth(0.30, 0.55, a)) * (1.0 - 0.4 * smooth(0.18, 0.34, a));
        let thin = (1.0 - 0.8 * smooth(0.0, 0.28, a)) * (1.0 + 1.3 * flash);
        let cd = dir(cut);
        let side = dir(cut + 1.5708);
        let rows: [(f32, f32, f32, f32, f32, usize); 5] = [(0.0, 2.1, 2.2, 0.018, 2.2, 0), (0.05, 1.8, 1.4, 0.0045, 1.4, 2), (-0.06, 1.8, 1.2, 0.004, 1.3, 3), (0.12, 1.2, 1.5, 0.003, 1.1, 1), (-0.13, 1.4, 0.8, 0.0025, 1.0, 4)];
        let lines = c.el.look.lines;
        for (i, &(off, back, front, w, i0, col)) in rows.iter().enumerate() {
            let reach = k * (0.55 + 0.45 * lines) * grow * (1.0 - 0.6 * smooth(0.1, 0.45, a)) * l;
            let p = o + side * (off * l) + cd * (a * 0.3 * l);
            let color = if col == 0 { pal.core } else { pal.alt(col - 1) };
            out.needle(&cam, p - cd * (back * reach), p + cd * (front * reach), back / (back + front), w * l * thin * k, i0 * fade * em, color, if i == 0 { 1.0 } else { 0.2 });
        }
        let live = 1.0 - smooth(0.08, 0.30, a);
        let slim = 1.0 - 0.34 * smooth(0.03, 0.12, a) - 0.45 * smooth(0.12, 0.2, a);
        if live > 0.0 {
            // uneven hero spikes around the cut, largest in the first frames
            for (i, &(d, len, w)) in [(1.53f32, 1.55f32, 0.017f32), (-1.57, 0.8, 0.012), (2.47, 1.15, 0.016), (-0.68, 1.1, 0.015), (0.55, 0.7, 0.008), (-2.9, 0.75, 0.009)].iter().enumerate() {
                let len = len * k * grow * (1.0 + 0.55 * flash) * (1.0 - 0.45 * smooth(0.05, 0.28, a)) * l;
                let d = cut + d;
                out.needle(&cam, o - dir(d) * (0.05 * l), o + dir(d) * len, 0.09, w * l * slim * k, 2.0 * live * em, if i % 2 == 0 { pal.edge } else { pal.alt(i) }, if i < 2 { 0.9 } else { 0.2 });
            }
            for n in 0..30u32 {
                let q = |j: u32| hash(n * 31 + j + 500);
                let d = n as f32 / 30.0 * 6.283 + q(0) * 0.2;
                let len = (0.28 + 0.78 * q(1) * q(1)) * k * grow * (1.0 + 0.4 * flash) * l;
                let s = (0.04 + a * (0.4 + q(2))) * l;
                out.needle(&cam, o + dir(d) * s, o + dir(d) * (s + len), 0.25, l * (0.0030 + 0.0036 * q(3)) * slim, 1.4 * live * em * k, pal.alt(n as usize), if n % 6 == 0 { 0.7 } else { 0.05 });
            }
        }
    }
    // coloured air and the hot core
    let fl = c.el.look.flash;
    let hz = (1.0 - smooth(0.08, 0.40, a)) * grow;
    if fl > 0.02 && hz > 0.0 {
        let punch = 1.0 + 0.6 * flash;
        orb(f, o, 1.15 * l * punch, pal.alt(0) * (0.09 * hz * fl * em), 3.0);
        orb(f, o, 0.55 * l * punch, pal.edge * (0.35 * hz * fl * em), 3.0);
        let core = (1.0 - smooth(0.04, 0.24, a)) * grow;
        orb(f, o, l * (0.10 + 0.12 * flash), pal.core * (2.6 * core * fl * em), 4.0);
    }
}

/// Capsule shell around the target for marks left on it.
fn shell(a: V3, b: V3, rad: f32) -> Mesh {
    let ax = (b - a).norm();
    let e1 = ax.cross(v3(0.0, 0.0, 1.0)).norm();
    let e2 = ax.cross(e1);
    let mut m = Mesh::default();
    const NS: usize = 72;
    const NR: usize = 48;
    for j in 0..=NR {
        let h = j as f32 / NR as f32;
        let (centre, lat) = if j <= NR / 2 { (a, -(1.0 - h * 2.0) * 1.5708) } else { (b, (h * 2.0 - 1.0).max(0.0) * 1.5708) };
        for i in 0..=NS {
            let ph = i as f32 / NS as f32 * 6.28318;
            let n = (e1 * ph.cos() + e2 * ph.sin()) * lat.cos() + ax * lat.sin();
            let mut v = Vertex::new(centre + n * rad, [0.0, 0.0]);
            v.n = n;
            m.push(v);
        }
    }
    for j in 0..NR { for i in 0..NS {
        let q = (j * (NS + 1) + i) as u32;
        let s = (NS + 1) as u32;
        m.tri(q, q + 1, q + s);
        m.tri(q + 1, q + s + 1, q + s);
    } }
    m
}

/// The cut left glowing on the target and the rim light on the player.
pub fn marks(c: &Ctx, f: &mut Frame) {
    let (sw, t) = (c.sw, c.t);
    let pal = &c.el.pal;
    let aura = c.el.look.aura * smooth(0.0, 0.10, t) * (1.0 - smooth(0.60, 1.05, t));
    if aura > 0.02 {
        let col = pal.alt(0);
        let m = shell(sw.player + v3(0.0, 0.42, 0.0), sw.player + v3(0.10, 1.35, -0.06), 0.47);
        f.draw(&m, Blend::Add, |q| {
            let nv = -q.n.dot(q.view);
            if nv <= 0.0 { return [0.0; 4]; }
            let band = 1.0 - smooth(0.36, 0.56, nv);
            let v = col * (band * 0.4 * aura);
            [v.x, v.y, v.z, 1.0]
        });
    }
    let a = t - sw.hit_tau();
    if !(0.0..0.90).contains(&a) { return; }
    let cam = f.cam;
    let cut = cut_angle(c, &cam);
    let (eye, r, u) = (cam.eye, cam.right(), cam.up());
    let normal = u * cut.cos() - r * cut.sin();
    let mid = sw.hit_point.lerp(eye, 0.05);
    let plane = normal.cross((mid - eye).norm()).cross(mid - eye).norm();
    let plane = if plane.dot(normal) < 0.0 { -plane } else { plane };
    let target = sw.target;
    let m = shell(target + v3(0.0, 0.42, 0.0), target + v3(0.0, 1.35, 0.0), 0.431);
    // a burnt cut is a charred gash with coals in it, not a line of light; a discharge leaves the same
    let burn = c.el.look.burn;
    super::fire::scorch(c, f, &m, plane);
    let heat = (1.0 - smooth(0.15, 0.80, a)) * c.el.look.emission * (1.0 - burn.max(c.el.look.bolts))
        // liquid closes over its cut at once
        * (1.0 - 0.75 * c.el.look.splash * smooth(0.04, 0.16, a));
    let rim = (-a * 14.0).exp() * (1.0 - 0.85 * burn);
    let (hot, after) = (pal.core, pal.alt(0));
    let cool = smooth(0.2, 0.6, a);
    f.draw(&m, Blend::Add, |q| {
        let nv = -q.n.dot(q.view);
        if nv <= 0.0 { return [0.0; 4]; }
        let d = (q.p - eye).dot(plane).abs();
        let across = (q.p - target).dot(r) / 0.45;
        let taper = (1.0 - across * across).clamp(0.05, 1.0).sqrt();
        let line = (-(d / (0.021 * taper)).powi(2)).exp() * (2.4 + 1.2 * noise(q.p * 9.0));
        let glow = (-(d / (0.050 * taper)).powi(2)).exp() * 0.7 + (-d / 0.11).exp() * 0.2;
        let col = hot.lerp(after, cool) * (line * heat) + after * (glow * heat) + hot * ((1.0 - nv).powi(4) * 1.6 * rim);
        [col.x, col.y, col.z, 1.0]
    });
}
