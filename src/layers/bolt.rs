//! Lightning: angular channels that jump to a new course every few hundredths of a second, fork, and strike the floor.
use super::{around, mesh::*, pieces::cluster, Ctx};
use crate::{math::*, stage::*};

/// Seconds a channel keeps its course before it strikes again elsewhere.
const HOLD: f32 = 0.034;

/// Broken straight lines through random heights: `x` counts corners. Smooth noise would bend like a cable.
fn kink(x: f32, seed: u32) -> f32 {
    let i = x.floor();
    let h = |k: i32| hash((k + 4096) as u32 ^ seed.wrapping_mul(2654435761)) - 0.5;
    mix(h(i as i32), h(i as i32 + 1), x - i)
}
/// Three sizes of corner, big ones widest.
fn course(x: f32, seed: u32) -> f32 { kink(x, seed) + 0.45 * kink(x * 2.7 + 0.3, seed + 11) + 0.20 * kink(x * 7.1 + 0.7, seed + 23) }

struct Bolt { a: V3, b: V3, wide: f32, seed: u32, w: f32, i: f32, col: V3, white: f32, forks: u32 }

/// A channel from `a` to `b`, thinning towards `b`, with thinner forks leaving its corners forwards.
fn strike(cam: &Camera, out: &mut Lines, b: &Bolt) {
    let d = b.b - b.a;
    let len = d.len();
    if len < 1e-3 || b.i <= 0.01 { return; }
    let dir = d.norm();
    let view = (b.a - cam.eye).norm();
    let s1 = dir.cross(view).norm();
    let s2 = dir.cross(s1);
    let at = |x: f32| {
        // both ends are held where they strike
        let e = (x * 6.0).min(1.0) * ((1.0 - x) * 3.0).min(1.0);
        let mut p = b.a + d * x + (s1 * course(x * 5.0, b.seed) + s2 * (0.6 * course(x * 5.0, b.seed + 5))) * (b.wide * len * e);
        p.y = p.y.max(0.03);
        p
    };
    const N: usize = 44;
    let pts: Vec<Pt> = (0..=N).map(|k| { let x = k as f32 / N as f32; let e = (1.0 - x).powf(0.6); Pt { p: at(x), w: b.w * (0.18 + 0.82 * e), i: b.i * (0.25 + 0.75 * e) } }).collect();
    out.add(cam, &pts, b.col, b.white);
    for k in 0..b.forks {
        let h = |j: u32| hash(b.seed * 37 + k * 7 + j);
        let x = 0.15 + 0.65 * h(1);
        let turn = (0.35 + 0.55 * h(2)) * if h(3) > 0.5 { 1.0 } else { -1.0 };
        let go = (dir + s1 * turn + s2 * ((h(4) - 0.5) * 0.6)).norm();
        let root = at(x);
        strike(cam, out, &Bolt { a: root, b: root + go * (len * (0.22 + 0.33 * h(5))), wide: b.wide * 1.1, seed: b.seed * 3 + k + 71, w: b.w * 0.5, i: b.i * 0.62, col: b.col, white: b.white * 0.5, forks: b.forks.saturating_sub(2) });
    }
}

/// How much of the discharge goes to ground: a falling cut drives it down, a level one keeps it in the sweep.
pub fn grounding(c: &Ctx) -> f32 { 1.0 - 0.85 * c.sw.level }

/// Direction and present length of the thick channels that run out along the floor from the target's foot.
pub fn trunks(c: &Ctx) -> [(V3, f32); 5] {
    let (sw, l) = (c.sw, c.sw.len);
    let throw = sw.tangent(sw.spec.hit, 1.0);
    let run = 1.0 - (-(c.t - sw.hit_tau()).max(0.0) * 30.0).exp();
    let force = 0.4 + 0.6 * grounding(c);
    std::array::from_fn(|i| {
        let q = |j: u32| hash(i as u32 * 23 + j + 8100);
        let an = (i as f32 + 0.7 * q(1)) / 5.0 * 6.283;
        let go = (v3(an.cos(), 0.0, an.sin()) + v3(throw.x, 0.0, throw.z) * 0.2).norm();
        (go, l * (0.75 + 0.95 * q(2)) * run * force)
    })
}

/// Channels along the stroke, their branches, and the discharge at the hit.
pub fn bolts(c: &Ctx, cam: &Camera, out: &mut Lines) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.bolts);
    if amt <= 0.02 || t <= 0.0 { return; }
    let l = sw.len;
    let pal = &c.el.pal;
    let em = amt * c.el.look.emission;
    let tick = (t / HOLD) as u32;
    let since = t / HOLD - tick as f32;
    // each strike flashes and sags before the next
    let beat = |k: u32| (0.55 + 0.75 * hash(tick * 91 + k * 17 + 5)) * (1.0 - 0.35 * since);
    let turns = (0..24).map(|i| (sw.blade((i + 1) as f32 / 24.0).1 - sw.blade(i as f32 / 24.0).1).len()).sum::<f32>() / l;
    let head = sw.head(t);
    let main = |u: f32, k: u32| {
        let s = tick * 13 + k * 101;
        let x = u * turns * 1.7;
        // the channel is pinned to the blade where it is being fed
        let e = smooth(0.0, 0.06, head - u) * 0.85 + 0.15;
        let wide = if k == 0 { 0.13 } else { 0.24 };
        let mut p = sw.at(u, 1.02 - 0.05 * k as f32 + course(x, s) * wide * e, 0.04 + course(x, s + 7) * wide * 0.8 * e);
        p.y = p.y.max(0.04);
        p
    };
    // how alive the channel is `age` after the blade passed
    let live = |u: f32| { let age = t - sw.pass(u); smooth(0.0, 0.01, age) * (1.0 - smooth(0.10, 0.46, age + 0.10 * (noise(v3(u * turns * 1.6, 5.0, 2.0)) - 0.5))) };
    for k in 0..4u32 {
        const N: usize = 260;
        let (w, i, white) = [(0.0100, 2.0, 1.0), (0.0050, 1.5, 0.5), (0.0034, 1.2, 0.2), (0.0028, 1.0, 0.1)][k as usize];
        let col = if k == 0 { pal.core } else { pal.alt(k as usize) };
        let pts: Vec<Pt> = (0..=N).map(|n| {
            let u = head * n as f32 / N as f32;
            let a = live(u) * smooth(0.0, 0.10, u);
            // thinner channels come and go in stretches
            let gap = if k == 0 { 1.0 } else { smooth(0.42, 0.55, noise(v3(u * turns * 1.3, tick as f32 * 3.7, k as f32 * 9.0))) };
            Pt { p: main(u, k), w: w * l * (0.35 + 0.65 * a) * (0.45 + 1.1 * noise(v3(u * turns * 2.2, tick as f32 * 5.1, k as f32 * 3.0))) * (0.7 + 0.6 * smooth(0.4, 0.0, head - u)), i: i * a * gap * beat(k) * em }
        }).collect();
        out.add(cam, &pts, col, white);
    }
    for i in 0..22u32 {
        let s = tick * 57 + i;
        if hash(s * 3 + 1) < 0.35 { continue; }
        let u = sat(cluster(c, i + 60) + (hash(s) - 0.5) * 0.14);
        let a = live(u);
        if a <= 0.05 || u > head { continue; }
        let root = main(u, 0);
        let q = |j: u32| hash(s * 11 + j);
        // branches lean the way the stroke goes and away from its centre, some reach for the floor
        let go = sw.tangent(u, 1.0) * (0.2 + 0.7 * q(1)) + sw.dir(u) * (0.9 * q(2) + 0.1) + v3(q(3) - 0.5, q(4) - 0.55, q(5) - 0.5) * 0.9;
        let len = l * (0.30 + 1.05 * q(6) * q(6));
        let mut end = root + go.norm() * len;
        if q(7) < 0.3 && root.y < 0.9 * l { end = v3(end.x, 0.02, end.z); }
        strike(cam, out, &Bolt { a: root, b: end, wide: 0.30, seed: s + 900, w: 0.0062 * l, i: 1.5 * a * beat(i + 9) * em, col: pal.alt(i as usize), white: 0.45, forks: 3 });
    }
    let a = t - sw.hit_tau();
    if !(0.0..0.55).contains(&a) { return; }
    let force = (1.0 - smooth(0.06, 0.40, a)) * (0.6 + 0.4 * (-a * 14.0).exp());
    let o = sw.hit_point.lerp(cam.eye, 0.06);
    let throw = sw.tangent(sw.spec.hit, 1.0);
    // trunks: a few thick channels go to ground and run out along the floor; everything else is their twigs
    let foot = v3(sw.target.x, 0.04, sw.target.z);
    let down = grounding(c);
    let ebb = down.sqrt() * (1.0 - smooth(0.10, 0.44, a)) * (0.65 + 0.35 * (-a * 10.0).exp());
    for i in 0..5u32 {
        // the course holds for the whole discharge and only its corners jump
        let q = |j: u32| hash(i * 23 + j + 8100);
        let s = (tick + i) / 2 * 59 + i * 7 + 8000;
        let (go, long) = trunks(c)[i as usize];
        let start = foot + go * (0.22 * l);
        strike(cam, out, &Bolt { a: start, b: foot + go * (0.22 * l + long), wide: 0.17, seed: s, w: l * (0.0075 + 0.0085 * q(3)) * (0.35 + 0.65 * ebb), i: 2.3 * ebb * beat(i + 90) * em, col: if i < 2 { pal.core } else { pal.alt(i as usize) }, white: 0.8, forks: 5 });
        if i < 2 && down > 0.5 { strike(cam, out, &Bolt { a: o, b: start, wide: 0.20, seed: s + 5, w: l * 0.0135 * (0.35 + 0.65 * ebb), i: 2.2 * ebb * beat(i + 95) * em, col: pal.core, white: 1.0, forks: 1 }); }
    }
    let many = (2.0 + mix(12.0, 9.0, down) * force) as u32;
    for i in 0..many {
        let s = tick * 71 + i + 4000;
        let q = |j: u32| hash(s * 13 + j);
        let to = if i % 3 == 0 {
            // down to the floor around the target
            let an = q(1) * 6.283;
            v3(sw.target.x + an.cos() * l * (0.5 + 0.8 * q(2)), 0.02, sw.target.z + an.sin() * l * (0.5 + 0.8 * q(2)))
        } else {
            o + (cam.right() * (q(1) - 0.5) + cam.up() * (q(3) - 0.42) + throw * 0.45).norm() * (l * (0.45 + 1.0 * q(2)) * (0.5 + 0.5 * force))
        };
        strike(cam, out, &Bolt { a: o, b: to, wide: 0.26, seed: s, w: l * mix(0.0105, 0.0035 + 0.0085 * q(9).powi(3), down) * (0.5 + 0.5 * force), i: 1.9 * force * beat(i + 40) * em, col: if i % 2 == 0 { pal.core } else { pal.alt(i as usize) }, white: 0.7, forks: 4 });
    }
    // current goes on crawling over what was hit
    for i in 0..5u32 {
        let s = tick * 83 + i + 7000;
        let q = |j: u32| hash(s * 17 + j);
        if q(0) < 0.25 { continue; }
        let on = |x: f32, y: f32| { let r = cam.right() * ((x - 0.5) * 0.80); let p = v3(sw.target.x, 0.1 + 1.6 * y, sw.target.z) + r; p + (cam.eye - p).norm() * 0.42 };
        let fade = 1.0 - smooth(0.30, 0.55, a);
        strike(cam, out, &Bolt { a: on(q(1), q(2)), b: on(q(3), q(4)), wide: 0.34, seed: s, w: 0.0042 * l, i: 1.5 * fade * beat(i + 70) * em, col: pal.alt(i as usize), white: 0.4, forks: 2 });
    }
}

/// The charged face the blade leaves behind the channel: a cooling sheet of violet air with jagged currents running
/// through it, wide at the head and eaten away in shreds towards the tail.
pub fn veil(c: &Ctx, f: &mut Frame) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.bolts);
    if amt <= 0.02 || t <= 0.01 { return; }
    // the discharge flickers on the dust it has thrown up, and burns the ground where it runs out
    let (edge, core) = (c.el.pal.edge, c.el.pal.core);
    let falls = around::falling(c);
    let flick = 0.5 + 0.8 * hash((t / HOLD) as u32 * 91 + 5);
    around::ground(c, f, 0.75 * amt, amt, move |heat| edge.lerp(core, heat * heat) * (2.2 * heat * amt));
    around::air(c, f, &around::Air { thick: (0.85 - 0.25 * falls) * amt, tint: v3(0.62, 0.78, 1.25), light: edge.lerp(core, 0.15) * (1.5 * flick * amt) });
    let head = sw.head(t);
    let (nu, nv) = (((head * 200.0) as usize).max(6), 10usize);
    let slim = c.slender(head);
    let mut m = Mesh::default();
    for i in 0..=nu { for j in 0..=nv {
        let (u, v) = (head * i as f32 / nu as f32, j as f32 / nv as f32);
        let w = 0.98 * slim * (0.35 + 0.65 * c.profile(u)) * smooth(0.0, 0.25, u / head.max(1e-3)) * (0.06 + 0.94 * smooth(0.0, 0.17, head - u).powf(0.7));
        let mut vx = Vertex::new(sw.at(u, 1.05 - v * w, 0.03 + 0.05 * v), [u, v]);
        // where the sheet narrows to nothing its currents would be crushed into dots, so it fades out before that
        vx.c = [t - sw.pass(u), head - u, smooth(0.05, 0.22, u / head.max(1e-3)), 1.0];
        m.push(vx);
    } }
    for i in 0..nu { for j in 0..nv {
        let a = (i * (nv + 1) + j) as u32;
        let b = a + nv as u32 + 1;
        m.tri(a, b, a + 1);
        m.tri(a + 1, b, b + 1);
    } }
    m.sort_back_to_front(&f.cam);
    let pal = c.el.pal.clone();
    let em = c.el.look.emission;
    let tick = (t / HOLD) as u32;
    let arc = sw.arc;
    f.draw(&m, Blend::Premul, move |q| {
        let (u, v, age) = (q.uv[0], q.uv[1], q.c[0].max(0.0));
        let s = u * arc;
        // cools from the lip inwards and with age; shreds run along the stroke
        let shred = noise(v3(s * 0.8 - t * 3.0, v * 8.0, 13.0)) * 0.50 + noise(v3(s * 1.9 - t * 5.0, v * 24.0, 29.0)) * 0.32 + noise(v3(s * 5.0 - t * 7.0, v * 40.0, 3.0)) * 0.18;
        let left = 1.0 - smooth(0.02, 0.42, age) * 0.95;
        let body = smooth(0.0, 0.11, shred - (1.0 - left) * 0.80 - mix(0.46, 0.34, falls) * smooth(0.08, 0.95, v) - 0.10 * (1.0 - falls)) * smooth(1.0, 0.75, v);
        let heat = (1.0 - v).powi(2) * left;
        // currents: a handful of angular lines, each on its own course, re-struck with the channels
        let mut cur = 0.0f32;
        for r in 0..6u32 {
            let seed = (tick + r) / 2 * 31 + r * 7 + 300;
            let at = 0.08 + r as f32 * 0.15 + 0.16 * course(s * 1.9 + r as f32 * 3.3, seed);
            let on = smooth(0.45, 0.60, noise(v3(s * 0.8, seed as f32 * 1.7, r as f32)));
            let d = (v - at).abs();
            cur = cur.max(on * ((1.0 - d / 0.013).max(0.0) + 0.22 * (1.0 - d / 0.06).max(0.0).powi(2)) * (1.0 - 0.09 * r as f32));
        }
        // body colour at the lip, cooling to the edge colour inside, and dark between the shreds
        let hue = super::body::vivid(pal.at(0.5).lerp(pal.edge * 0.75 + pal.dark, smooth(0.05, 0.55, v)), 1.5);
        let tail = q.c[2];
        let k = body * tail * amt * em;
        let col = hue * (0.02 + 0.42 * heat + 0.55 * smooth(0.45, 0.75, shred).powi(2) * left) + pal.core * (0.55 * heat * heat * heat);
        let col = col * k + hue.lerp(pal.core, 0.55) * (cur * 1.5 * left * tail * amt * em * smooth(0.02, 0.2, body + 0.1));
        // the air behind is dimmed a little, so the violet holds its colour
        [col.x, col.y, col.z, 0.85 * k.min(1.0) * left.sqrt()]
    });
}

/// After the stroke the air still holds charge: short arcs snap along the old course, fewer and thinner each time.
pub fn remnants(c: &Ctx, cam: &Camera, out: &mut Lines) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.bolts);
    if amt <= 0.02 || t < 0.40 { return; }
    let l = sw.len;
    let left = 1.0 - smooth(0.50, 1.06, t);
    let tick = (t / HOLD) as u32;
    let beat = 1.0 - 0.45 * (t / HOLD - tick as f32);
    for i in 0..34u32 {
        // each spot has its own rhythm and gives out at its own time
        let s = (tick + i) / 2 * 67 + i * 5 + 9000;
        let q = |j: u32| hash(s * 19 + j);
        if q(0) > 0.30 + 0.45 * left || hash(i * 131 + 7) > left + 0.18 { continue; }
        let u = sat(cluster(c, i + 160) + (hash(i * 77) - 0.5) * 0.10);
        if t - sw.pass(u) < 0.22 { continue; }
        let span = (0.35 + 0.9 * q(1) * q(1)) / sw.arc;
        let off = |j: u32| 1.0 + (q(j) - 0.6) * 0.5;
        let (a, b) = (sw.at(u, off(2), 0.05), sw.at((u + span).min(1.0), off(3), 0.05 + 0.25 * (q(4) - 0.4)));
        strike(cam, out, &Bolt { a, b, wide: 0.24, seed: s, w: 0.0060 * l * (0.5 + 0.5 * left), i: 1.7 * (0.35 + 0.65 * left) * beat * amt * c.el.look.emission, col: c.el.pal.alt(i as usize), white: 0.55, forks: 2 });
    }
}
