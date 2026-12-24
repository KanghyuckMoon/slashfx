//! Round streams of heavy liquid: they stand off the crest, hook over, neck and break into drops.
use super::{body::sheet_point, mesh::*, Ctx};
use crate::{math::*, stage::*};

/// A thread of liquid: points and half widths.
struct Stream { pts: Vec<(V3, f32)> }

/// Sides of a tube.
const NR: usize = 9;
/// Append a round tube through `pts`. uv = (along, around 0..1), c = (key, 0, 0, alpha).
fn tube(m: &mut Mesh, cam: &Camera, pts: &[V3], radius: impl Fn(f32) -> f32, key: f32, alpha: f32) {
    let n = pts.len();
    let base = m.v.len() as u32;
    // a stream is always longer than thick, or its end shows as a cut pipe
    let length: f32 = pts.windows(2).map(|w| (w[1] - w[0]).len()).sum();
    let widest = (0..n).map(|i| radius(i as f32 / (n - 1) as f32)).fold(1e-6, f32::max);
    let slim = (0.16 * length / widest).min(1.0);
    for i in 0..n {
        let s = i as f32 / (n - 1) as f32;
        let tg = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).norm();
        let side = tg.cross((pts[i] - cam.eye).norm()).norm();
        let up = side.cross(tg).norm();
        let r = radius(s) * slim;
        for j in 0..=NR {
            let ph = j as f32 / NR as f32 * std::f32::consts::TAU;
            let d = side * ph.cos() + up * ph.sin();
            let mut v = Vertex::new(pts[i] + d * r, [s, j as f32 / NR as f32]);
            v.n = d;
            v.c = [key, 0.0, 0.0, if r > 0.0 { alpha } else { 0.0 }];
            m.push(v);
        }
    }
    for i in 0..n as u32 - 1 { for j in 0..NR as u32 {
        let a = base + i * (NR as u32 + 1) + j;
        let b = a + NR as u32 + 1;
        m.tri(a, b, a + 1);
        m.tri(a + 1, b, b + 1);
    } }
}

/// Thickness along a stream: a wide foot, a lumpy neck and a round head; as `d` goes to 1 the necks close and drops are left.
fn neck(s: f32, d: f32, k: u32) -> f32 {
    let foot = 1.10 * (1.0 - s).powi(5);
    let head = 0.55 * (1.0 - ((s - 0.93) / 0.07).powi(2)).max(0.0).sqrt();
    let wave = smooth(0.30, 0.68, noise(v3(s * (5.0 + 6.0 * h1(k, 7)), k as f32 * 5.3, 8.0)));
    let lump = 0.80 + 0.40 * noise(v3(s * 7.0, k as f32 * 3.1, 2.0));
    let body = (0.62 - 0.36 * s) * smooth(1.0, 0.94, s) * lump;
    (body + foot).max(head) * (1.0 - smooth(0.15, 0.75, d) * (1.25 - 1.1 * wave)).max(0.0) * (1.0 - smooth(0.75, 1.0, d))
}

/// Heavy liquid landing: a crown wall runs outward over the floor with tongues curling off its rim.
fn landing(c: &Ctx, cam: &Camera, m: &mut Mesh, beads: &mut Mesh) {
    let (sw, falls, l) = (c.sw, c.falls(), c.sw.len);
    let b = c.t - sw.hit_tau() - 0.02;
    if falls <= 0.05 || b <= 0.0 { return; }
    let foot = v3(sw.hit_point.x, 0.0, sw.hit_point.z);
    let run = 1.0 - (-b * 5.5).exp();
    let rise = (1.0 - (-b * 15.0).exp()) * (1.0 - smooth(0.16, 0.52, b));
    let d = smooth(0.14, 0.50, b);
    if d >= 1.0 { return; }
    let radius = |ph: f32| l * (0.24 + 0.72 * run) * (0.88 + 0.30 * noise(v3(ph.cos() * 1.3, ph.sin() * 1.3, 31.0)));
    // the rim stands in lobes of different height
    let height = |ph: f32| l * falls * rise * (0.10 + 0.62 * smooth(0.30, 0.78, noise(v3(ph.cos() * 1.9, ph.sin() * 1.9, 5.0))) + 0.10 * noise(v3(ph.cos() * 7.0, ph.sin() * 7.0, 6.0)));
    let wall = |ph: f32, s: f32| {
        let o = v3(ph.cos(), 0.0, ph.sin());
        let h = height(ph);
        foot + o * (radius(ph) + h * (0.75 * s * s) - 0.10 * l * (1.0 - s).powi(3)) + UP * (h * (s * 1.4).sin() + 0.02)
    };
    const NA: usize = 160;
    const NS: usize = 12;
    let base = m.v.len() as u32;
    for i in 0..=NA { for j in 0..=NS {
        let (ph, s) = (i as f32 / NA as f32 * std::f32::consts::TAU, j as f32 / NS as f32);
        let p = wall(ph, s);
        let n = (wall(ph + 0.03, s) - wall(ph - 0.03, s)).cross(wall(ph, s + 0.04) - wall(ph, s - 0.04)).norm();
        let mut v = Vertex::new(p, [0.08 + 0.92 * s, i as f32 / NA as f32]);
        v.n = if n.dot(p - cam.eye) > 0.0 { -n } else { n };
        v.c = [3.0, 1.0, d, falls];
        m.push(v);
    } }
    for i in 0..NA as u32 { for j in 0..NS as u32 {
        let a = base + i * (NS as u32 + 1) + j;
        let b = a + NS as u32 + 1;
        m.tri(a, b, a + 1);
        m.tri(a + 1, b, b + 1);
    } }
    const N: usize = 24;
    for i in 0..34u32 {
        let q = |k: u32| h1(i + 6000, k);
        let ph = (i as f32 + 1.7 * q(1)) / 34.0 * std::f32::consts::TAU;
        let o = v3(ph.cos(), 0.0, ph.sin());
        let h = height(ph);
        let root = wall(ph, 0.70);
        let tall = (0.10 * l * rise + h * 0.75) * (0.5 + 0.9 * q(2));
        let bend = 1.4 + 1.1 * q(3);
        let lean = v3(-o.z, 0.0, o.x) * (q(5) - 0.5);
        let pts: Vec<V3> = (0..=N).map(|j| {
            let x = j as f32 / N as f32;
            let th = x * bend;
            let mut p = root + (UP * (th.sin() * 0.9) + o * ((1.0 - th.cos()) * 0.8 + 0.35 * th) + lean * (x * x)) * tall;
            p.y = p.y.max(0.02);
            p
        }).collect();
        let fat = l * (0.014 + 0.042 * q(4).powi(2)) * rise.sqrt() * falls;
        tube(m, cam, &pts, |s| fat * neck(s, d, i + 300), i as f32 + 0.5, falls);
        for k in 0..3u32 {
            let r = |j: u32| h1(i * 8 + k + 7000, j);
            let v0 = (o * (0.8 + 1.6 * r(1)) + UP * (0.5 + 1.8 * r(2))) * c.el.look.spread;
            let p = c.fly(pts[N], v0, (b - 0.05 * r(3)).max(0.0) * 0.8, i * 8 + k).0;
            sphere(beads, p, l * (0.004 + 0.020 * r(4).powi(3)) * rise.max(0.6 * (1.0 - d)), v0 * 0.1, 1.0);
        }
    }
    // the rim shatters into fine spray, stretched along its flight
    for i in 0..420u32 {
        let q = |k: u32| h1(i + 8000, k);
        let born = 0.10 * q(1);
        let (age, life) = (b - born, 0.22 + 0.40 * q(2));
        if age <= 0.0 || age > life { continue; }
        let ph = q(3) * std::f32::consts::TAU;
        let o = v3(ph.cos(), 0.0, ph.sin());
        let lift = height(ph) / (l * falls * rise.max(1e-3));
        let v0 = (o * (0.5 + 2.4 * q(4)) + UP * ((0.6 + 3.2 * q(5)) * (0.35 + lift))) * c.el.look.spread;
        let (p, v) = c.fly(foot + o * (l * (0.30 + 0.35 * q(6))) + UP * (0.10 * l), v0, age, i + 8800);
        sphere(beads, p, l * (0.0025 + 0.008 * q(7).powi(3)) * falls * (1.0 - smooth(0.5, 1.0, age / life)), v * (0.45 / l), 1.0);
    }
}

/// Fine spray hanging over the landing: soft puffs that spread, thin and drift down.
fn mist(c: &Ctx, f: &mut Frame) {
    let (sw, falls, l) = (c.sw, c.falls(), c.sw.len);
    let b = c.t - sw.hit_tau() - 0.02;
    if falls <= 0.05 || b <= 0.0 { return; }
    let cam = f.cam;
    let foot = v3(sw.hit_point.x, 0.0, sw.hit_point.z);
    let mut m = Mesh::default();
    for i in 0..26u32 {
        let q = |k: u32| h1(i + 9500, k);
        let (age, life) = (b - 0.05 * q(1), 0.40 + 0.35 * q(2));
        if age <= 0.0 || age > life { continue; }
        let run = 1.0 - (-age * 5.0).exp();
        let ph = (i as f32 + q(3)) / 26.0 * std::f32::consts::TAU;
        let o = v3(ph.cos(), 0.0, ph.sin());
        let p = foot + o * (l * (0.25 + (0.45 + 0.40 * q(4)) * run)) + UP * (l * (0.10 + 0.55 * q(5) * run - 0.25 * age * age));
        let r = l * (0.16 + 0.26 * run) * (0.7 + 0.6 * q(6));
        let a = 0.13 * falls * smooth(0.0, 0.05, age) * (1.0 - smooth(0.25, 1.0, age / life));
        let (x, y) = (cam.right() * r, cam.up() * r);
        m.quad([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(s, t): (f32, f32)| {
            let mut v = Vertex::new(p + x * s + y * t, [s, t]);
            v.c = [i as f32, a, 0.0, 1.0];
            v
        }));
    }
    let t = c.t;
    let col = c.el.pal.at(0.6).lerp(c.el.pal.core, 0.65) * 0.80;
    f.draw(&m, Blend::Premul, move |q| {
        let (x, y) = (q.uv[0], q.uv[1]);
        let k = q.c[0] * 3.7;
        let n = 0.6 * noise(v3(x * 1.8 + k, y * 1.8 - t * 1.5, k)) + 0.4 * noise(v3(x * 5.0 + k, y * 5.0 - t * 2.5, k + 4.0));
        let a = q.c[1] * smooth(1.0, 0.1, (x * x + y * y).sqrt()) * smooth(0.28, 0.72, n);
        [col.x * a, col.y * a, col.z * a, 0.25 * a]
    });
    // the blow itself: a short bright heart where the water strikes
    let k = falls * smooth(0.0, 0.02, b) * (-b * 11.0).exp() * c.el.look.emission;
    if k > 0.01 {
        super::burst::orb(f, sw.hit_point, 0.85 * l, c.el.pal.edge * (0.55 * k), 3.0);
        super::burst::orb(f, sw.hit_point - UP * (0.2 * l), 0.30 * l, c.el.pal.core * (2.0 * k), 3.5);
    }
}

/// Streams off the floor under a downward cut.
pub fn claws(c: &Ctx, f: &mut Frame) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.claws);
    if amt <= 0.05 { return; }
    let cam = f.cam;
    let l = sw.len;
    let h = sw.spec.hit;
    let mut m = Mesh::default();
    let mut beads = Mesh::default();
    const N: usize = 30;
    let a = t - sw.hit_tau();
    if (0.0..0.55).contains(&a) {
        let throw = sw.tangent(h, 1.0);
        // a downward cut drives the liquid into the floor: a crown stands up around the target's foot
        let down = smooth(0.35, 0.8, -throw.y);
        let b = a - 0.03;
        if down > 0.05 && b > 0.0 && c.falls() < 0.05 {
            let foot = v3(sw.hit_point.x, 0.0, sw.hit_point.z);
            let d = sat((b - 0.14) / 0.34);
            for i in 0..44u32 {
                let q = |k: u32| h1(i + 6000, k);
                if d >= 1.0 { break; }
                let ph = (i as f32 + 1.7 * q(1)) / 44.0 * std::f32::consts::TAU;
                let o = v3(ph.cos(), 0.0, ph.sin());
                let grow = 1.0 - (-b * 13.0).exp();
                // the rim rises in lobes, not as an even fence
                let lobe = 0.60 + 0.8 * noise(v3(ph.cos() * 1.6, ph.sin() * 1.6, 5.0));
                let tall = l * down * (0.24 + 0.50 * q(2).powi(3)) * lobe * grow * (1.0 - 0.5 * d);
                let root = foot + o * (l * (0.26 + 0.55 * grow * 0.6));
                let bend = 1.2 + 0.7 * q(3);
                let pts: Vec<V3> = (0..=N).map(|j| {
                    let th = j as f32 / N as f32 * bend;
                    let mut p = root + (UP * th.sin() + o * ((1.0 - th.cos()) * 0.8 + 0.25 * th)) * tall;
                    p.y = p.y.max(0.02);
                    p
                }).collect();
                let fat = l * (0.024 + 0.062 * q(4).powi(2)) * grow * down;
                tube(&mut m, &cam, &pts, |s| fat * neck(s, d, i + 300), i as f32 + 0.5, amt);
                let tip = pts[N];
                sphere(&mut beads, tip + (o * q(5) + UP * (q(6) - 0.2)) * (0.16 * l), l * (0.006 + 0.018 * q(7).powi(3)) * grow * (1.0 - d), UP * 0.2, 1.0);
            }
        }
    }
    landing(c, &cam, &mut m, &mut beads);
    m.sort_back_to_front(&cam);
    let pal = c.el.pal.clone();
    let light = (cam.up() * 0.70 - cam.right() * 0.45 - cam.forward() * 0.55).norm();
    let back = (cam.right() * 0.75 - cam.up() * 0.35 - cam.forward() * 0.55).norm();
    f.draw(&m, Blend::Premul, move |q| {
        let n = q.n.norm();
        let face = -n.dot(q.view);
        if face <= 0.0 || q.c[3] <= 0.01 { return [0.0; 4]; }
        let key = q.c[0];
        let (s, around) = (q.uv[0], q.uv[1]);
        let body = pal.at(0.6);
        // thick matter: what is behind shows bent through the middle, the turned-away flanks go deep, the outline is pale
        let bg = q.scene(-n.dot(cam.right()) * 26.0, n.dot(cam.up()) * 26.0);
        let round = (around * std::f32::consts::TAU).sin();
        let flow = noise(v3(s * 4.0 - t * 8.0, round * 2.6 + key * 1.7, 3.0));
        let deep = pal.dark.lerp(body, 0.18 + 0.25 * hash(key as u32 + 5));
        let mut col = bg * 0.45 + body.lerp(pal.core, 0.25) * 0.27 + deep * 0.10;
        col = col.lerp(deep, 0.75 * smooth(0.78, 0.45, face) * smooth(0.18, 0.34, face) * smooth(0.25, -0.35, n.dot(light)));
        col = col.lerp(deep, 0.55 * smooth(0.58, 0.70, flow));
        col = col.lerp(body.lerp(pal.core, 0.45), smooth(0.34, 0.12, face) * 0.85);
        col = col.lerp(pal.core, sat(1.0 - (flow - 0.46).abs() / 0.035) * 0.65);
        if q.c[1] > 0.0 {
            // a thin wall: streaks run up it, dark at the foot, clear in the middle, bright only along the rim
            let up = noise(v3(around * 62.0, s * 1.2 - t * 7.0, 11.0));
            let thin = noise(v3(around * 170.0, s * 1.8 - t * 9.0, 12.0));
            let fold = noise(v3(around * 13.0, s * 0.8 - t * 3.0, 14.0));
            col = (pal.dark * 0.8).lerp(body * 0.62, 0.55 * smooth(0.45, 0.95, s) + 0.45 * smooth(0.45, 0.68, fold));
            col = col.lerp(pal.dark, 0.65 * smooth(0.50, 0.36, fold) * smooth(1.0, 0.7, s));
            col = col.lerp(bg * 0.45 + body * 0.22, 0.28 * smooth(0.50, 0.32, up));
            col = col.lerp(pal.core, sat(1.0 - (up - 0.5).abs() / 0.040) * 0.50 + sat(1.0 - (thin - 0.5).abs() / 0.07) * 0.28 * smooth(0.2, 0.8, s) + 0.6 * smooth(0.86, 0.99, s));
        }
        // foam gathers in the head
        col = col.lerp(pal.core * 0.95, 0.45 * smooth(0.72, 0.95, s) * smooth(0.40, 0.55, flow) * (1.0 - 0.6 * q.c[1]));
        col += pal.core * (smooth(0.90, 0.95, n.dot(light)) * (1.7 - 1.3 * q.c[1]) + 0.35 * smooth(0.93, 0.97, n.dot(back)));
        let mut al = q.c[3] * smooth(0.0, 0.08, s);
        // the wall of a crown opens into holes from its rim as it thins out
        if q.c[1] > 0.0 {
            let tear = noise(v3(around * 60.0, s * 3.0 - t * 2.0, 9.0)) * 0.65 + noise(v3(around * 150.0, s * 7.0, 19.0)) * 0.35;
            let open = smooth(0.0, 0.05, tear - (0.12 + 0.34 * s.powi(4) + 0.65 * q.c[2]));
            col += pal.core * (0.5 * open * (1.0 - open) * 4.0);
            // thin water is seen through, thick folds and the foaming rim are not
            let rim = smooth(0.80, 0.98, s + 0.25 * (noise(v3(around * 80.0, s * 3.0, 15.0)) - 0.5));
            let foam = rim * smooth(0.35, 0.60, noise(v3(around * 240.0, s * 16.0 - t * 5.0, 16.0)));
            col = col.lerp(pal.core * 1.05, 0.85 * foam);
            let thick = smooth(0.34, 0.66, noise(v3(around * 13.0, s * 0.8 - t * 3.0, 14.0)));
            al *= open * mix(0.24, 0.90, thick.max(foam).max(smooth(0.45, 0.0, s)));
        }
        [col.x * al, col.y * al, col.z * al, al]
    });
    beads.sort_back_to_front(&cam);
    f.draw(&beads, Blend::Premul, drop_shader(cam, c.el.pal.at(0.6), c.el.pal.core * 2.0));
    mist(c, f);
}

/// Water torn off the lip and out of the blow: film breaks into threads, threads into drops, drops into haze. Every
/// size class has its own share, few large and many small; one size everywhere reads as snow.
pub fn spray(c: &Ctx, f: &mut Frame) {
    if c.el.look.claws <= 0.5 { return; }
    let (sw, t, l) = (c.sw, c.t, c.sw.len);
    let cam = f.cam;
    let crest = c.el.look.crest * sw.level;
    let front = |t: f32| (sw.head(t) + 0.14 * smooth(0.11, 0.29, t) * crest).min(1.0 + 0.14 * crest);
    let u1 = front(t);
    let hit = t - sw.hit_tau();
    let gone = 1.0 - smooth(0.62, 1.0, t / sw.spec.life);
    // where a piece is, how it moves, how far through its life it is and its place in the range of sizes
    let shed = |i: u32, reach: f32| -> Option<(V3, V3, f32, f32)> {
        let q = |k: u32| h1(i + 20000, k);
        if q(13) > gone { return None; }
        if i.is_multiple_of(4) && hit > 0.0 {
            let x = hit / (0.20 + 0.35 * q(1));
            if x >= 1.0 { return None; }
            let d = (v3(q(2) - 0.5, q(3) - 0.25, q(4) - 0.5).norm() * (0.35 + 0.6 * q(12).powi(3)) + sw.tangent(sw.spec.hit, 1.0) * (0.5 + 0.9 * q(5)) + UP * 0.35).norm();
            let (p, v) = c.fly(sw.hit_point.lerp(cam.eye, 0.06), d * ((0.6 + 14.0 * q(6).powi(3)) * reach.max(0.6)), hit, i);
            return Some((p, v, x, q(7)));
        }
        // torn off at its own moment from where the sheet was then, and on its own from there
        let born = 0.62 * q(3);
        let age = t - born;
        let x = age / (0.14 + 0.34 * q(2));
        // little comes off the first arc, most off the breaking crest
        if !(0.0..1.0).contains(&x) || q(14) > 0.12 + 0.88 * smooth(0.07, 0.21, born) { return None; }
        let c = &Ctx { t: born, ..*c };
        let u1 = front(born);
        let u = u1 * (1.0 - 0.95 * q(1).powf(3.8));
        // clots of spray, not an even fringe
        if u < c.drained() || noise(v3(u * 26.0, born * 2.0, 3.0)) < 0.38 + 0.22 * q(9) { return None; }
        let at = |v: f32| sheet_point(c, u1, u, v);
        let root = at(if u > u1 - 0.16 { 0.25 + 0.75 * q(4) } else { 0.82 + 0.18 * q(4) });
        let fwd = (at(0.9) - sheet_point(c, u1, (u - 0.012).max(0.0), 0.9)).norm();
        let out = (at(1.0) - at(0.7)).norm();
        let v0 = out * (0.3 + 2.4 * q(5).powi(2)) + fwd * (0.8 + 3.2 * q(6)) + v3(q(7) - 0.5, q(8) - 0.3, q(10) - 0.5) * 0.9;
        let v0 = v0 * reach * (1.0 + 2.4 * smooth(0.6, 0.95, u) * (1.0 - c.falls()));
        let (p, v) = c.fly(root, v0, age, i);
        Some((p, v, x, q(11)))
    };
    // haze: broad and soft, drawn out along its way
    let mut m = Mesh::default();
    for i in 0..HAZE {
        let Some((p, v, x, s)) = shed(i * 3 + 90000, 0.35) else { continue };
        let r = l * (0.05 + 0.09 * s * s) * (0.5 + x);
        let (go, across) = on_screen(&cam, v);
        let k = (1.0 - x) * smooth(0.0, 0.15, x) * (1.0 - 0.5 * c.falls());
        m.quad([(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| { let mut v = Vertex::new(p + go * (a * r * 2.0) + across * (b * r), [a, b]); v.c = [i as f32, k, 0.0, 0.0]; v }));
    }
    let haze = c.el.pal.core * 1.15;
    f.draw(&m, Blend::Premul, move |q| {
        let r2 = q.uv[0].powi(2) + q.uv[1].powi(2);
        if r2 >= 1.0 { return [0.0; 4]; }
        let n = noise(q.p * (7.0 / l) + v3(0.0, -t * 2.0, 0.0)) * 0.55 + noise(q.p * (19.0 / l)) * 0.45;
        let a = 0.34 * (1.0 - r2).powi(2) * q.c[1] * smooth(0.40, 0.64, n);
        [haze.x * a, haze.y * a, haze.z * a, a]
    });
    // threads and clots: pieces of film pulled along their own way, thick and thin by turns
    let mut list = vec![];
    for i in 0..THREADS {
        // the blow throws drops; only a few threads come out of it, or it is a burst of needles
        if i % 4 == 0 && i % 16 != 0 || h1(i, 66) < 0.65 * c.falls() { continue; }
        let Some((p, v, x, s)) = shed(i + 50000, 1.0) else { continue };
        let long = (0.05 + 0.20 * s * s) * l * (0.4 + 0.25 * (v.len() / l).min(2.0)) * if i % 4 == 0 { 0.55 } else { 1.0 };
        let bend = v3(h1(i, 61) - 0.5, h1(i, 62) - 0.5, h1(i, 63) - 0.5) * (0.16 * long);
        let w = l * (0.003 + 0.019 * h1(i, 64).powi(4)) * (1.0 - 0.6 * x);
        let ph = h1(i, 65) * 9.0;
        list.push(Stream { pts: (0..11).map(|k| {
            let s = k as f32 / 10.0;
            let lump = 0.30 + 1.3 * smooth(0.25, 0.75, noise(v3(s * 5.0 + ph, 0.0, 0.0)));
            (p + v.norm() * (long * (s - 0.5)) + bend * (4.0 * s * (1.0 - s)), w * (s * (1.0 - s) * 4.0).sqrt() * lump)
        }).collect() });
    }
    let (body, core) = (c.el.pal.at(0.6), c.el.pal.core);
    {
        let mut m = Mesh::default();
        for s in &list {
            let pts: Vec<V3> = s.pts.iter().map(|p| p.0).collect();
            ribbon(&mut m, &cam, &pts, |x| s.pts[(x * 10.0).round() as usize].1, [1.0, 0.0, 0.0, 1.0]);
        }
        let up = cam.up().dot(v3(0.45, 0.8, 0.4)).signum();
        f.draw(&m, Blend::Premul, move |q| {
            let e = q.uv[1];
            let col = (body * 0.55).lerp(core * 1.5, smooth(-0.8, 0.5, 0.4 - e * up));
            let a = 0.92 * smooth(1.0, 0.75, e.abs());
            [col.x * a, col.y * a, col.z * a, a]
        });
    }
    let mut m = Mesh::default();
    for i in 0..DROPS {
        let Some((p, v, x, s)) = shed(i, 1.0) else { continue };
        sphere(&mut m, p, l * (0.0030 + 0.015 * s.powi(7)) * (1.0 - 0.4 * x), v * (0.30 / l), 1.0);
    }
    // a few are flung far beyond the stroke
    for i in 0..FAR {
        let q = |k: u32| h1(i + 43000, k);
        if q(10) > gone { continue; }
        let u = (u1 * (1.0 - 0.8 * q(1).powi(3))).max(0.05);
        let age = t - sw.pass(u);
        if age <= 0.0 { continue; }
        let far = (0.2 + 2.8 * q(2).powi(4)) * (1.0 - (-age * 9.0).exp());
        let d = (sw.dir(u) * 0.8 + sw.tangent(u, 1.0) * (0.6 + q(3)) + UP * (q(4) * 0.9 - 0.15) + v3(q(5) - 0.5, 0.0, q(6) - 0.5) * 0.8).norm();
        let mut p = sw.at(u, 1.0, 0.0) + d * (far * l) - UP * (0.5 * c.el.look.gravity * age * age);
        p.y = p.y.max(0.03);
        sphere(&mut m, p, l * (0.0030 + 0.012 * q(8).powi(6)), d * 1.4, 1.0);
    }
    m.sort_back_to_front(&cam);
    f.draw(&m, Blend::Premul, drop_shader(cam, body, core * 2.0));
}
/// Pieces of each size class.
const HAZE: u32 = 800;
const THREADS: u32 = 1500;
const DROPS: u32 = 13000;
const FAR: u32 = 520;
const AIR: u32 = 110;

/// A direction and the one across it, both in the plane of the picture.
fn on_screen(cam: &Camera, v: V3) -> (V3, V3) {
    let (x, y) = (v.dot(cam.right()), v.dot(cam.up()));
    let go = (cam.right() * x + cam.up() * y) * (1.0 / (x * x + y * y).sqrt().max(1e-3));
    (go, go.cross(cam.forward()))
}

/// The air the water moves: thin haze close to the stroke, dragged round after the blade in the colour of the spray.
/// Wide and in the colour of the body it is only a dirty veil.
pub fn air(c: &Ctx, f: &mut Frame) {
    if c.el.look.claws <= 0.5 { return; }
    let (sw, t, l) = (c.sw, c.t, c.sw.len);
    let cam = f.cam;
    let u1 = sw.head(t).min(1.0);
    let late = 1.0 - smooth(0.38 - 0.10 * c.falls(), 0.85 - 0.2 * c.falls(), t / sw.spec.life);
    let mut m = Mesh::default();
    for i in 0..AIR {
        let q = |k: u32| h1(i + 40000, k);
        let u = u1 * q(1).powf(0.8);
        let age = t - sw.pass(u) + 0.03;
        let run = 1.0 - (-age * 5.0).exp();
        let dir = sw.dir(u);
        let far = q(2).powf(1.7) * (1.15 - 0.55 * c.falls());
        let mut p = sw.at(u, 0.95, 0.0) + v3(dir.x, dir.y * 0.4, dir.z).norm() * (far * run * l) - sw.tangent(u, 1.0) * (0.55 * far * run * l) + UP * ((q(3) - 0.35) * 0.55 * l * (1.0 - 0.3 * far));
        p.y = p.y.max(0.16 * l);
        let r = l * (0.18 + 0.30 * q(5).powi(2)) * (0.5 + 0.8 * run);
        let k = smooth(0.0, 0.10, age) * (1.0 - 0.75 * far) * (0.4 + 0.6 * q(6)) * late * (1.0 - 0.6 * c.falls()) * smooth(0.04, 0.22 + 0.2 * c.falls(), u);
        let near = (1.0 / (1.0 + ((p - sw.hit_point).len() / (0.9 * l)).powi(2))).min(1.0);
        let (go, across) = on_screen(&cam, sw.tangent(u, 1.0));
        m.quad([(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| {
            let mut q = p + go * (a * r * 2.6) + across * (b * r * 0.8);
            if q.y < 0.03 { q = q.lerp(cam.eye, (0.03 - q.y) / (cam.eye.y - q.y).max(0.1)); }
            let mut v = Vertex::new(q, [a, b]); v.c = [k, near, 0.0, 0.0]; v
        }));
    }
    let tone = c.el.pal.at(0.6);
    let (cool, warm) = (tone.lerp(c.el.pal.core, 0.72) * 0.55, tone.lerp(c.el.pal.core, 0.92) * 0.90);
    // the plane the blade turns in, whichever way the stroke goes
    let mid = sw.centre * (1.0 / l);
    let e1 = sw.dir(0.25).norm();
    let axis = e1.cross(sw.dir(0.55)).norm();
    let e2 = axis.cross(e1);
    f.draw(&m, Blend::Premul, move |q| {
        let r2 = q.uv[0].powi(2) + q.uv[1].powi(2);
        if r2 >= 1.0 { return [0.0; 4]; }
        let s = q.p * (1.0 / l);
        let bend = v3(noise(s * 1.6 + v3(0.0, t, 4.0)) - 0.5, noise(s * 1.6 + v3(7.0, 0.0, t)) - 0.5, 0.0);
        // drawn out round the stroke: fine across the run of the air, long along it
        let fld = |s: V3| {
            let o = s - mid;
            let (x, y) = (o.dot(e1), o.dot(e2));
            let r = (x * x + y * y).sqrt();
            let a = x.atan2(y) + r * 0.9;
            let w = v3(a.sin() * 1.3 + bend.x, r * 3.4 + bend.y * 1.8, a.cos() * 1.3 + o.dot(axis) * 1.5);
            noise(w * 1.3) * 0.48 + noise(w * 3.1) * 0.32 + noise(w * 7.5) * 0.20
        };
        let n = fld(s);
        let lit = smooth(-0.07, 0.10, n - fld(s + v3(0.45, 0.8, 0.4) * 0.09));
        let a = (1.0 - r2).powi(2) * q.c[0] * smooth(0.45, 0.66, n) * smooth(0.03, 0.25 * l, q.p.y) * 0.25;
        let col = (cool * 0.75).lerp(cool * 1.7, lit).lerp(warm, sat(q.c[1] * 1.3) * (0.25 + 0.75 * lit));
        [col.x * a, col.y * a, col.z * a, a]
    });
}
