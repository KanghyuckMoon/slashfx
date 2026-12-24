//! Stage response (dim, lights, floor) and the soft companions of the body: haze and edge lines.
use super::{body::{role, R_OUT, WIDTH}, mesh::*, Ctx};
use crate::{math::*, path::TAU_SWING, stage::*};

/// Darken the stage a little so energy carries.
pub fn dim(c: &Ctx, f: &mut Frame) {
    let t = c.t;
    let a = t - c.sw.hit_tau();
    let hit = if a >= 0.0 { (-a * 16.0).exp() } else { 0.0 };
    let k = c.el.look.dim * (0.55 * smooth(0.0, 0.12, t) * (1.0 - smooth(0.55, 1.08, t)) + 0.26 * hit);
    if k <= 0.005 { return; }
    let (e, fw, r, u) = (f.cam.eye, f.cam.forward(), f.cam.right(), f.cam.up());
    let m0 = e + fw;
    let mut m = Mesh::default();
    let v = |x: f32, y: f32| Vertex::new(m0 + r * x + u * y, [x, y]);
    m.quad([v(-2.0, -1.5), v(2.0, -1.5), v(2.0, 1.5), v(-2.0, 1.5)]);
    f.draw(&m, Blend::Alpha, |_| [0.002, 0.003, 0.006, k]);
}

/// Point lights of the stroke and the burst on the floor and capsules.
pub fn lights(c: &Ctx, f: &mut Frame) {
    let (sw, t) = (c.sw, c.t);
    let u1 = sw.head(t);
    let em = c.el.look.emission * sat(c.el.traits.glow + 0.15);
    let env = smooth(0.0, 0.08, t) * (1.0 - smooth(0.4, 1.0, t));
    let a = t - sw.hit_tau();
    let flash = if a >= 0.0 { (-a * 9.0).exp() } else { 0.0 };
    let l = sw.len;
    // a discharge lights the floor in hard flickers
    let snap = 1.0 + c.el.look.bolts * (0.9 + 1.6 * hash((t / 0.034) as u32 * 7 + 3));
    let mut v = vec![Light { p: sw.hit_point + UP * (0.2 * l), color: c.el.pal.core * (2.6 * flash * em * snap), radius: 2.5 * l }];
    for du in [0.05f32, 0.30, 0.55] {
        let u = (u1 - du).max(0.0);
        v.push(Light { p: sw.at(u, 1.1, 0.2) + UP * (0.7 * l), color: c.el.pal.at(u) * (1.3 * env * em * snap * (1.0 + 0.8 * c.el.look.bolts)), radius: 1.8 * l });
    }
    // heavy liquid landing throws the light of the blow over the floor
    if c.falls() > 0.05 && a >= 0.0 {
        let k = c.falls() * em * smooth(0.0, 0.03, a) * (-a * 7.0).exp();
        v.push(Light { p: v3(sw.hit_point.x, 0.55 * l, sw.hit_point.z), color: c.el.pal.edge.lerp(c.el.pal.core, 0.4) * (3.2 * k), radius: 2.2 * l });
    }
    // a discharge going to ground lights the floor harder than anything in the air
    let bolts = c.el.look.bolts;
    if bolts > 0.02 && a >= 0.0 {
        let ebb = (1.0 - smooth(0.12, 0.50, a)) * (0.5 + 0.5 * (-a * 8.0).exp());
        // strung along the trunks, so the light on the floor has the shape of the discharge
        for (go, long) in super::bolt::trunks(c) {
            for k in 2..5 {
                let p = v3(sw.target.x, 0.13 * l, sw.target.z) + go * (0.25 * l + long * k as f32 / 4.0);
                v.push(Light { p, color: c.el.pal.edge.lerp(c.el.pal.core, 0.25) * (0.32 * super::bolt::grounding(c) * ebb * bolts * em * snap), radius: 1.3 * l });
            }
        }
    }
    f.light_stage(&v);
}

/// Flat disc on the floor in world units.
fn disc(centre: V3, radius: f32) -> Mesh {
    let mut m = Mesh::default();
    let (na, nr) = (96usize, 5usize);
    for i in 0..=nr { for j in 0..=na {
        let (r, a) = (i as f32 / nr as f32, j as f32 / na as f32 * std::f32::consts::TAU);
        m.push(Vertex::new(centre + v3(a.sin(), 0.0, a.cos()) * (r * radius), [r, a]));
    } }
    for i in 0..nr { for j in 0..na {
        let a = (i * (na + 1) + j) as u32;
        let b = a + na as u32 + 1;
        m.tri(a, b, a + 1);
        m.tri(a + 1, b, b + 1);
    } }
    m
}

/// Light pool, swirl and shock ring.
pub fn floor(c: &Ctx, f: &mut Frame) {
    if !f.ground { return; }
    let (sw, t) = (c.sw, c.t);
    let pal = &c.el.pal;
    let l = sw.len;
    // the floor answers in proportion to how near the blade comes: a low sweep floods it, a high one leaves
    // only a small mark under the hit
    let near = sw.floor_near;
    let centre = v3(sw.hit_point.x, 0.012, sw.hit_point.z).lerp(v3(sw.centre.x, 0.012, sw.centre.z), near);
    let hit = t - sw.hit_tau();
    // fire lights the floor from where it burns (`fire::glow`), so its own pool waits for the hit
    let wait = mix(1.0, smooth(0.0, 0.06, hit), c.el.look.burn);
    let pool = c.el.look.pool * smooth(0.02, 0.14, t) * (1.0 - smooth(0.45, 0.95, t)) * wait;
    if pool > 0.01 {
        let col = pal.floor * (0.045 * pool);
        f.draw(&disc(centre, l * (0.8 + 1.0 * near)), Blend::Add, |q| { let k = (1.0 - q.uv[0] * q.uv[0]).max(0.0).powi(2); [col.x * k, col.y * k, col.z * k, 1.0] });
    }
    // falling liquid spreads over the floor only once it has landed
    let land = c.falls() * smooth(0.0, 0.20, hit);
    let near = near.max(0.55 * land);
    let swirl = c.el.look.swirl * (0.35 + 0.65 * near) * mix(1.0, smooth(0.0, 0.05, hit), c.falls());
    if swirl > 0.02 {
        let grow = smooth(0.0, 0.26, t);
        let die = smooth(0.55, 1.08, t);
        let radius = l * (0.65 + 1.2 * near) * (0.45 + 0.55 * grow);
        let appear = smooth(0.02, 0.18, t) * swirl;
        let (dark, floor, core) = (pal.dark, pal.floor, pal.core);
        let glow = sat(c.el.traits.glow + 0.35);
        let lap = c.el.look.claws;
        let falls = c.falls();
        f.draw(&disc(centre, radius), Blend::Premul, move |q| {
            let d = q.p - centre;
            let r = (d.x * d.x + d.z * d.z).sqrt() / radius;
            let a = d.x.atan2(d.z);
            let s = a + r * 4.2 - t * 5.0;
            let n = noise(v3(s.cos() * 2.2, s.sin() * 2.2, r * 13.0));
            let n2 = noise(v3(s.cos() * 5.0, s.sin() * 5.0, r * 34.0 + 7.0));
            let line = sat(1.0 - (n - 0.5).abs() / 0.07);
            let fine = sat(1.0 - (n2 - 0.5).abs() / 0.08);
            let body = smooth(1.0, 0.70, r + (n - 0.5) * 0.25);
            let mut col = (dark * 0.6).lerp(floor * 0.22, smooth(0.25, 0.8, r) * n);
            col = col.lerp(floor * 0.55, line * smooth(0.2, 0.55, r)) + floor * (fine * fine * smooth(0.35, 0.8, r) * 0.35);
            let mut al = body * 0.82 * appear;
            let jag = noise(v3(a.cos() * 9.0, a.sin() * 9.0, t * 7.0)) - 0.5 + 0.5 * (1.0 - lap) * (noise(v3(a.cos() * 27.0, a.sin() * 27.0, t * 11.0)) - 0.5);
            let jag = mix(jag, noise(v3(a.cos() * 3.0, a.sin() * 3.0, t * 3.0)) - 0.5, lap);
            let ring_r = 0.66 + 0.10 * smooth(0.15, 0.9, t) + jag * 0.11;
            // heavy liquid laps in broken arcs; only sharp matter draws a jagged ring
            let arcs = mix(1.0, smooth(0.42, 0.60, noise(v3(s.cos() * 1.7, s.sin() * 1.7, 19.0 + t))), lap);
            let ring = sat(1.0 - (r - ring_r).abs() / (0.022 * mix(1.0, 0.3 + arcs, lap))) * arcs;
            let halo = (-((r - ring_r) / 0.07).powi(2)).exp();
            let ri = appear * (0.25 + 0.75 * smooth(0.07, 0.15, t)) * (1.0 - die) * glow;
            col += (floor.lerp(core, 0.3) * (ring * 1.4) + floor * (halo * 0.2)) * ri;
            al = sat(al + ring * ri * 0.6);
            // breaks into arcs while it dies
            let keep = if die > 0.0 { smooth(-0.04, 0.04, n * 0.65 + n2 * 0.35 - die * 0.85) } else { 1.0 };
            // a poured puddle thins out whole, from the rim in, and never opens into holes
            let keep = mix(keep, (1.0 - 0.75 * smooth(0.1, 1.0, die)) * smooth(1.0 - 0.45 * die, 0.75 - 0.60 * die, r + (n - 0.5) * 0.35), falls);
            let k = keep * (1.0 - smooth(0.92, 1.12, t));
            if lap > 0.5 {
                // wet sand: only darker, with thin films of water that catch light
                let film = smooth(0.50, 0.72, noise(q.p * (2.6 / l)) * 0.6 + noise(q.p * (8.0 / l)) * 0.4) * smooth(0.9, 0.4, r) * 0.45;
                let col = v3(0.020, 0.026, 0.030).lerp(v3(0.07, 0.17, 0.20), film);
                let al = body * 0.72 * appear.min(1.0) * k.max(0.0);
                let g = (fine * fine * film * 0.3 + line * line * 0.10 * smooth(0.2, 0.55, r)) * al;
                return [col.x * al + g, col.y * al + g, col.z * al + g, al];
            }
            [col.x * al * k, col.y * al * k, col.z * al * k, al * k]
        });
    }
    let ring = c.el.look.ring * (0.5 + 0.5 * near);
    if ring > 0.02 && (0.0..0.55).contains(&hit) {
        let rad = l * (0.25 + 1.2 * (1.0 - (-hit * 14.0).exp()) + hit * 0.3) * (0.55 + 0.45 * near);
        let at = v3(sw.target.x, 0.02, sw.target.z);
        let size = rad * 1.15;
        let k = (1.0 - smooth(0.01, 0.20, hit)) * ring;
        let col = pal.edge;
        f.draw(&disc(at, size), Blend::Add, |q| {
            // a torn shock front, not a drawn circle: wandering radius and width, with gaps
            let (s, co) = q.uv[1].sin_cos();
            let wander = noise(v3(co * 3.5, s * 3.5, 7.0)) - 0.5;
            let thick = noise(v3(co * 2.0, s * 2.0, 3.0));
            let keep = smooth(0.40, 0.62, noise(v3(co * 2.6, s * 2.6, 11.0 + hit * 3.0)));
            let d = q.uv[0] * size + wander * 0.04 * rad;
            let x = (d - rad) / (l * (0.003 + 0.016 * thick * thick * thick));
            let line = (-x * x).exp();
            let inner = if d < rad { (-(rad - d) / (0.10 * l)).exp() * noise(v3(co * 14.0, s * 14.0, 2.0)) } else { 0.0 };
            let v = (line * 0.55 + inner * 0.22) * k * keep * (0.4 + thick);
            [col.x * v, col.y * v, col.z * v, 1.0]
        });
    }
}

/// Soft inner light: a full-width ribbon of path colour that the body sits in.
pub fn haze(c: &Ctx, f: &mut Frame) {
    let (sw, t) = (c.sw, c.t);
    let amt = c.el.look.haze;
    let u1 = sw.head(t);
    let life = 1.0 - smooth(0.35, 0.70, t);
    let u0 = (sat((t + 0.08 - 0.32) / 0.45) * smooth(0.34, 0.44, t)).min(0.92);
    if amt <= 0.02 || life <= 0.0 || u1 <= u0 + 0.02 { return; }
    const N: usize = 90;
    let rows: [(f32, f32); 7] = [(-0.5, 0.0), (-0.1, 0.2), (0.05, 0.65), (0.25, 1.0), (0.6, 0.8), (1.0, 0.5), (1.3, 0.0)];
    let mut m = Mesh::default();
    for i in 0..=N {
        let x = i as f32 / N as f32;
        let u = mix(u0, u1, x);
        let col = c.el.pal.at(u);
        let end = smooth(0.0, 0.2, x) * smooth(0.0, 0.22, 1.0 - x);
        let w = c.profile(u) * WIDTH;
        for &(v, a) in &rows {
            let mut p = Vertex::new(sw.at(u, R_OUT - v * w, 0.0), [u, v]);
            p.c = [col.x, col.y, col.z, a * end * life * amt * sat(w * 4.0)];
            m.push(p);
        }
    }
    let n = rows.len() as u32;
    for i in 0..N as u32 { for j in 0..n - 1 {
        let a = i * n + j;
        m.tri(a, a + 1, a + n);
        m.tri(a + 1, a + n + 1, a + n);
    } }
    // glass scatters the inner light: wider and softer under a solid body
    let g = (0.17 - 0.04 * c.el.look.facets) * c.el.look.emission;
    f.draw(&m, Blend::Add, |q| { let k = q.c[3] * g * (0.6 + 0.8 * noise(q.p * 2.2)); [q.c[0] * k, q.c[1] * k, q.c[2] * k, 0.0] });
}

/// Thin lines riding the outer edge, offset into a spectrum when the element has many hues.
pub fn edges(c: &Ctx, cam: &Camera, out: &mut Lines) {
    let (sw, t) = (c.sw, c.t);
    let amt = c.el.look.edges;
    let life = 1.0 - smooth(0.40, 0.60, t);
    if amt <= 0.02 || life <= 0.0 { return; }
    let u1 = sw.head(t);
    let u0 = smooth(0.34, 0.74, t) * 0.85;
    let iri = c.el.look.iridescence;
    // (radius offset, lateral place, start, end, strength, colour role)
    let set: [(f32, f32, f32, f32, f32, usize); 6] = [
        (0.0, 0.0, 0.0, 1.0, 1.0, 0),
        (0.045, 0.0, 0.04, 1.0, 0.8, 1),
        (0.028, 0.0, 0.10, 0.96, 0.7, 2),
        (-0.02, 0.0, 0.3, 0.9, 0.6, 3),
        (0.0, 0.45, 0.12, 0.88, 0.5, 0),
        (0.0, 0.85, 0.55, 1.0, 0.5, 1),
    ];
    for (i, &(off, v, a, b, k, col)) in set.iter().enumerate() {
        let lo = a.max(u0);
        let hi = b.min(u1 - 0.02 * (1.0 - smooth(TAU_SWING, 0.42, t)));
        if hi <= lo + 0.02 { continue; }
        let pts: Vec<Pt> = (0..=110).map(|j| {
            let x = j as f32 / 110.0;
            let u = mix(lo, hi, x);
            let wd = c.profile(u) * WIDTH;
            let jag = c.el.look.jagged * 0.08 * (noise(v3(u * 30.0, i as f32 * 5.0, t * 6.0)) - 0.5);
            let r = R_OUT + off * (0.4 + iri) - v * wd + jag;
            let taper = smooth(0.0, 0.2, x) * smooth(0.0, 0.06, 1.0 - x);
            let br = smooth(0.18, 0.6, noise(v3(u * 11.0, i as f32 * 3.1, 0.0))) * 1.4;
            let br = br * (1.0 - smooth(0.36, 0.55, t) * smooth(0.45, 0.6, noise(v3(u * 26.0, 7.0, 0.0))));
            Pt { p: sw.at(u, r, 0.06 * (v * 9.0 + u * 23.0).sin() * sat(wd) + 0.012), w: sw.len * 0.0022 * (0.35 + 0.65 * taper), i: k * br * life * taper * amt * c.el.look.emission }
        }).collect();
        let col = if iri > 0.5 { role(c, col) } else { c.el.pal.edge };
        out.add(cam, &pts, col, if i == 0 { 0.6 } else { 0.1 });
    }
}
