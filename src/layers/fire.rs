//! Burning gas: a hot crescent whose trailing side tears into rising tongues, detached licks, embers and smoke.
//! Every pixel is a temperature first; the colour comes from one ramp, so the hot side is always the bright side.
use super::{around, around::falling, mesh::*, pieces::cluster, Ctx};
use crate::{math::*, path::TAU_SWING, stage::*};

/// Colour stops of the temperature ramp, cold to hot.
#[derive(Clone)]
struct Ramp { stops: Vec<V3>, dark: V3, gain: f32 }
impl Ramp {
    fn new(c: &Ctx) -> Ramp {
        let mut stops = c.el.pal.body.clone();
        // whatever order the file lists them in, the darkest colour is the coolest
        let lum = |v: &V3| v.x * 0.3 + v.y * 0.6 + v.z * 0.1;
        stops.sort_by(|a, b| lum(a).total_cmp(&lum(b)));
        stops.push(c.el.pal.core);
        Ramp { stops, dark: c.el.pal.dark, gain: c.el.look.emission }
    }
    /// Emitted light at temperature `x` (0 out, 1 white-hot). Only the hottest end goes past display white:
    /// a bright orange would be tone-mapped to pink.
    fn at(&self, x: f32) -> V3 {
        let x = sat(x);
        let n = self.stops.len();
        // hue runs a little ahead of brightness, so bright gas is yellow before it is white, never pink
        let y = x.powf(0.8) * n as f32;
        let i = (y.floor() as usize).min(n - 1);
        let a = if i == 0 { self.dark } else { self.stops[i - 1] };
        a.lerp(self.stops[i], y - i as f32) * ((0.30 + 0.85 * x + 1.9 * x.powi(5)) * self.gain)
    }
}

/// Three octaves of noise, 0..1 with most values near the middle.
fn fbm(p: V3) -> f32 { noise(p) * 0.55 + noise(p * 2.07 + v3(3.1, 7.7, 1.3)) * 0.29 + noise(p * 4.3 + v3(9.2, 1.1, 5.4)) * 0.16 }

/// Length of the stroke's outer edge in blade lengths, so noise has the same grain on every path.
fn arc(c: &Ctx) -> f32 { (0..32).map(|i| (c.sw.blade((i + 1) as f32 / 32.0).1 - c.sw.blade(i as f32 / 32.0).1).len()).sum::<f32>() / c.sw.len }

/// Share of the surface that lies on the stroke; the rest is tongues standing off its outer edge.
const ON: f32 = 0.55;

/// Direction in which flame leaves the stroke at `u`: outward, dragged back along the travel, and up.
fn leave(c: &Ctx, u: f32, age: f32) -> V3 {
    let k = smooth(0.0, 0.35, age);
    (c.sw.dir(u) * mix(0.75, 0.35, k) - c.sw.tangent(u, 1.0) * mix(0.85, 0.35, k) + UP * mix(0.25, 1.1, k)).norm()
}

/// How much flame of heat `x` hides of what is behind it. Too little and it is a pink veil over a bright floor; as much at
/// the cool rim as in the middle and the rim is a dark outline at night, like charred paper.
fn cover(x: f32) -> f32 { 0.50 + 0.42 * smooth(0.0, 0.40, x) }

/// The burning body: `shell` 0 is the main surface, others sit beside it with other noise.
fn body_shell(c: &Ctx, f: &mut Frame, shell: u32, arc: f32) {
    let falls = falling(c);
    let (sw, t) = (c.sw, c.t);
    let amt = c.el.look.burn;
    let u1 = sw.head(t);
    if u1 < 0.02 { return; }
    let (nu, nv) = (((u1 * 160.0) as usize).max(8), 18usize);
    let side = [0.0, 0.11, -0.08][shell as usize % 3];
    let ph = shell as f32 * 13.7;
    let mut m = Mesh::default();
    for i in 0..=nu {
        let u = u1 * i as f32 / nu as f32;
        let age = (t - sw.pass(u)).max(0.0);
        let out = leave(c, u, age);
        let point = smooth(0.0, 0.16, u1 - u).sqrt();
        let w = c.profile(u) * mix(0.12, 1.0, point);
        // tongues need a moment to stand up
        let tall = (0.30 + 0.55 * smooth(0.0, 0.25, age)) * (0.35 + 0.65 * w) * (0.85 + 0.15 * shell as f32) * mix(0.25, 1.0, point) * smooth(0.0, 0.22, u);
        let rise = UP * (0.40 * age * age.min(0.6) * -c.el.look.gravity.min(0.0) * sw.len);
        for j in 0..=nv {
            let s = j as f32 / nv as f32;
            let x = sat(s / ON);
            let r = mix(1.10 - 0.80 * w, 1.10, x);
            // the edge itself wanders more as the gas ages, so no clean curve is left to see
            let loose = 0.05 + 0.20 * smooth(0.05, 0.40, age);
            let r = r + ((noise(v3(u * arc * 2.6 + ph, t * 2.0, 3.0)) - 0.5) + (noise(v3(u * arc * 6.0, t * 3.0, ph)) - 0.5) * 0.35) * loose * x;
            let mut p = sw.at(u, r, side * (0.3 + 0.7 * s)) + rise * (0.4 + 0.6 * s);
            let y = sat((s - ON) / (1.0 - ON));
            p += out * (tall * sw.len * y);
            p.y = p.y.max(0.03);
            let mut v = Vertex::new(p, [u, s]);
            v.c = [age, u1 - u, tall, w];
            m.push(v);
        }
    }
    for i in 0..nu { for j in 0..nv {
        let a = (i * (nv + 1) + j) as u32;
        let b = a + nv as u32 + 1;
        m.tri(a, b, a + 1);
        m.tri(a + 1, b, b + 1);
    } }
    m.sort_back_to_front(&f.cam);
    let ramp = Ramp::new(c);
    let look = c.el.look;
    let turb = sat(c.el.traits.turbulence);
    f.draw(&m, Blend::Premul, move |q| {
        let (u, s) = (q.uv[0], q.uv[1]);
        let (age, behind, tall, w) = (q.c[0], q.c[1], q.c[2], q.c[3]);
        let a = u * arc;
        let y = (s - ON) / (1.0 - ON);
        // slow large swirl bends everything finer than it
        let wx = noise(v3(a * 2.3 + ph, s * 2.6 - t * 3.0, t * 1.6)) - 0.5;
        let wy = noise(v3(a * 2.3 + 31.0, s * 2.6 - t * 3.0, t * 1.6 + ph)) - 0.5;
        // on the stroke the gas is drawn out along the travel; off it, along the tongue
        let streak = fbm(v3(a * 1.5 + wx * 0.9 + age * 2.0, s * 9.0 + wy * 1.6, ph + t * 1.4));
        let climb = s * (1.0 + tall) * 2.7 - t * 6.0;
        let tongue = fbm(v3(a * 6.0 + wx * (1.0 + 1.4 * turb) + y.max(0.0) * 0.9, climb + wy * 0.9, ph * 2.0 + t * 0.8));
        let k = smooth(-0.55, 0.25, y).max(smooth(0.05, 0.30, age));
        // while it dies the fine grain goes first and a few large tongues remain
        let big = noise(v3(a * 4.6 + wx * 1.6, climb * 0.45 + wy * 0.6, ph + t * 0.6));
        let n = mix(mix(streak, tongue, k), big, 0.55 * smooth(0.15, 0.45, age));
        // thin bright sheets of flame folded into the body, with dark gaps between them
        let fold = noise(v3(a * 7.0 + wx * 5.0, mix(s * 15.0, climb * 2.2, k) + wy * 5.0, ph + t * 2.0));
        let thread = 1.0 - ((fold - 0.5).abs() * 5.0).min(1.0);
        let rough = noise(v3(a * 3.0, ph, t * 3.0));
        // heat: hottest just inside the cutting edge and just behind the blade, cooling with age
        let edge = if s < ON { (-((ON - s) / (0.07 + 0.11 * w)).powi(2)).exp() * 0.50 + 0.46 * smooth(0.0, ON, s) } else { 1.0 - sat(y).powf(0.75) };
        let fresh = (-age * 5.0).exp();
        let cool = smooth(0.10, look.break_start + look.break_span * 0.8, age);
        // three layers of value: a thin white line where the blade has just passed, a mid-tone body, a dark trailing side
        let young = (-age * 7.0).exp();
        let blade = (-((s - ON * 0.93 - (rough - 0.5) * 0.05) / (0.016 + 0.030 * w * rough)).powi(2)).exp() * young;
        let shade = (0.10 + 0.16 * young) * (1.0 - smooth(0.25 * ON, 0.88 * ON, s));
        let mut x = edge * (0.58 + 0.20 * fresh) - shade + blade * 0.75 + (n - 0.5) * (1.75 - 0.35 * cool) + (thread - 0.35) * 0.28 * (1.0 - cool) - cool * 0.80;
        // one bright place: behind the front third the gas sinks to deep orange and opens into gaps
        let tail = smooth(0.10, 0.62, behind) * (1.0 - 0.85 * falls);
        x -= tail * (0.02 + 0.36 * smooth(0.45, 0.65, noise(v3(a * 2.2, s * 3.0, ph + 5.0))) + 0.50 * blade);
        // every border of the surface burns out raggedly before it is reached; the leading end is crisp while the
        // blade drives it and frays once the swing is over
        let rag = noise(v3(s * 9.0 + ph, a * 1.2, t * 2.5));
        let done = smooth(0.0, 0.12, t - TAU_SWING);
        x -= (1.0 - smooth(0.0, 0.10 + 0.16 * rag, u)) * 0.8 + (1.0 - smooth(0.0, 0.03 + (0.05 + 0.26 * rag) * done, behind)) * mix(0.25, 1.0, done);
        x -= smooth(0.16, 0.0, s) * 0.8 + smooth(0.55, 0.95, y) * 0.9;
        // the crease where tongues fold off the stroke is eaten into as well
        x -= (-((s - ON) / 0.10).powi(2)).exp() * smooth(0.08, 0.30, age) * (1.0 - 0.7 * cool) * (0.28 + 0.50 * smooth(0.35, 0.65, noise(v3(a * 5.0, ph, t * 3.0))));
        if x <= 0.0 { return [0.0; 4]; }
        // dying flame turns to a thin red veil with soft borders; a hard border on a small remnant reads as a paper chip
        let a = smooth(0.0, 0.16 + 0.55 * cool, x) * (1.0 - 0.35 * cool) * amt * look.opacity;
        let col = ramp.at(x * (0.95 - 0.25 * cool));
        [col.x * a, col.y * a, col.z * a, a * cover(x) * (1.0 - 0.30 * cool)]
    });
}

/// One detached flame: a camera-facing teardrop whose noise climbs and eats it away.
struct Lick { p: V3, dir: V3, len: f32, wid: f32, x: f32, heat: f32, seed: u32 }

fn draw_licks(c: &Ctx, f: &mut Frame, licks: &[Lick]) {
    if licks.is_empty() { return; }
    let cam = f.cam;
    let mut m = Mesh::default();
    for l in licks {
        let view = (l.p - cam.eye).norm();
        let along = (l.dir - view * l.dir.dot(view) * 0.8).norm();
        let side = along.cross(view).norm();
        let v = |a: f32, b: f32| { let mut p = l.p + side * (a * l.wid) + along * (b * l.len); p.y = p.y.max(0.02); let mut v = Vertex::new(p, [a, b]); v.c = [l.x, l.heat, hash(l.seed) * 90.0, l.len / l.wid]; v };
        m.quad([v(-1.0, 0.0), v(1.0, 0.0), v(1.0, 1.0), v(-1.0, 1.0)]);
    }
    m.sort_back_to_front(&cam);
    let ramp = Ramp::new(c);
    let t = c.t;
    let amt = c.el.look.burn * c.el.look.opacity;
    f.draw(&m, Blend::Premul, move |q| {
        let (a, b) = (q.uv[0], q.uv[1]);
        let (life, heat, id, asp) = (q.c[0], q.c[1], q.c[2], q.c[3]);
        let warp = noise(v3(a * 1.4 + id, b * asp * 0.8 - t * 4.0, id)) - 0.5;
        let warp2 = noise(v3(a * 3.0 - id, b * asp * 1.7 - t * 7.0, id)) - 0.5;
        let ax = a + (warp * 1.5 + warp2 * 0.5) * b;
        // round foot, pointed top
        let half = 0.62 * (0.25 + 0.75 * smooth(0.0, 0.35, b)) * (1.0 - b).max(0.0).powf(0.8) + 0.02;
        let shape = 1.0 - (ax / half).powi(2);
        let n = fbm(v3(ax * 2.4 + id * 3.0, b * asp * 1.6 - t * 7.0, id + t));
        let x = shape.max(-1.0) * 0.55 * (1.0 - 0.45 * b) + (n - 0.5) * (1.9 - 0.7 * life) + 0.20 - 0.80 * life;
        if x <= 0.0 || shape < -0.8 { return [0.0; 4]; }
        let al = smooth(0.0, 0.14 + 0.45 * life, x) * (1.0 - smooth(0.45, 1.0, life)) * smooth(-0.8, 0.1, shape) * smooth(0.0, 0.30, b + (n - 0.5) * 0.5) * amt;
        let col = ramp.at(x * heat);
        [col.x * al, col.y * al, col.z * al, al * cover(x)]
    });
}

/// Flames that have left the stroke, the fireball at the hit and small fires left on the floor.
fn licks(c: &Ctx, f: &mut Frame) {
    let (sw, t, l) = (c.sw, c.t, c.sw.len);
    let up = -c.el.look.gravity.min(0.0) / 1.3;
    let mut v = vec![];
    for i in 0..170u32 {
        let u = sat(cluster(c, i + 40) + (h1(i, 1) - 0.5) * 0.18);
        let born = sw.pass(u) + 0.03 + 0.30 * h1(i, 2);
        let life = 0.22 + 0.34 * h1(i, 3);
        let x = (t - born) / life;
        if !(0.0..1.0).contains(&x) { continue; }
        let age = t - born;
        let out = leave(c, u, 0.25);
        let v0 = sw.tangent(u, 1.0) * (0.5 + 0.7 * h1(i, 4)) + out * ((0.7 + 0.8 * h1(i, 5)) * if i < 70 { 1.0 } else { 0.6 + 2.6 * h1(i, 11).powi(2) });
        let (p, _) = c.fly(sw.at(u, 1.05 - 0.45 * h1(i, 6), 0.1 * (h1(i, 7) - 0.5)), v0, age, i);
        let size = l * if i < 70 { 0.10 + 0.26 * h1(i, 8).powi(2) } else { 0.025 + 0.09 * h1(i, 8).powi(3) } * (0.6 + 0.6 * smooth(0.0, 0.4, x));
        v.push(Lick { p, dir: (UP * (0.9 * up + 0.2) + out * 0.4 - sw.tangent(u, 1.0) * 0.5 * (1.0 - x) + v3(h1(i, 9) - 0.5, 0.0, h1(i, 10) - 0.5) * 0.5).norm(), len: size * 2.2, wid: size * 0.8, x, heat: 1.0 - 0.35 * x, seed: i });
    }
    let a = t - sw.hit_tau();
    if a > 0.0 {
        for i in 0..34u32 {
            let life = 0.16 + 0.30 * h1(i, 21);
            let x = a / life;
            if x >= 1.0 { continue; }
            // a fan thrown on along the cut, with a few pieces going anywhere
            let along = if i % 4 == 0 { 0.2 } else { 1.7 };
            let d = (v3(h1(i, 22) - 0.5, h1(i, 23) * 0.9 - 0.25, h1(i, 24) - 0.5) * 1.7 + sw.tangent(sw.spec.hit, 1.0) * along).norm();
            let go = (1.0 - (-a * 12.0).exp()) * (0.30 + 0.65 * h1(i, 25));
            let size = l * (0.05 + 0.20 * h1(i, 26).powi(3)) * if along > 1.0 { 1.25 } else { 0.7 } * (0.5 + 0.8 * smooth(0.0, 0.3, x));
            v.push(Lick { p: sw.hit_point.lerp(f.cam.eye, 0.09) + d * (go * l) + UP * (a * a * 1.2 * up * l), dir: (d + UP * (0.3 + 2.0 * x)).norm(), len: size * 1.9, wid: size * 0.85, x, heat: 1.05 - 0.4 * x, seed: i + 300 });
        }
        // the blow drags a few long tongues out of the target along the cut: one leads, the others fork off it
        let go = sw.tangent(sw.spec.hit, 1.0);
        let across = go.cross(f.cam.forward()).norm();
        for (i, (len, wid, lean, off)) in [(1.35f32, 0.15f32, 0.04f32, 0.10f32), (1.15, 0.14, 0.24, 0.12), (1.10, 0.15, -0.16, 0.10), (0.80, 0.17, 0.62, 0.05), (0.70, 0.15, -0.60, 0.05)].into_iter().enumerate() {
            let x = a / (0.17 + 0.03 * i as f32);
            if x >= 1.0 { continue; }
            let grow = 0.60 + 0.40 * smooth(0.0, 0.06, a) + 0.25 * x;
            let d = (go + across * lean + UP * (0.25 * x)).norm();
            v.push(Lick { p: sw.hit_point.lerp(f.cam.eye, 0.10) + d * ((off - 0.12 + 0.9 * x * x) * l), dir: d, len: len * grow * l, wid: wid * (0.8 + 0.5 * x) * l, x: 0.05 + 0.75 * x, heat: 1.25 - 0.55 * x, seed: i as u32 + 1500 });
        }
        // the blast reaches the floor and runs out over it as a broken ring of low flame, harder the steeper the cut
        let down = 0.35 + 0.65 * sat(-sw.tangent(sw.spec.hit, 1.0).y * 1.6);
        for i in 0..40u32 {
            let born = 0.02 + 0.03 * h1(i, 41);
            let x = (a - born) / (0.22 + 0.22 * h1(i, 42));
            if !(0.0..1.0).contains(&x) || h1(i, 47) > down + 0.15 { continue; }
            let an = i as f32 * 2.39996 + h1(i, 43);
            let d = v3(an.cos(), 0.0, an.sin());
            let r = 0.30 + (1.0 - (-(a - born) * 11.0).exp()) * (0.35 + 0.40 * h1(i, 44)) * down;
            let size = l * (0.05 + 0.13 * h1(i, 45).powi(2)) * (0.4 + 0.6 * down) * smooth(0.0, 0.10, x);
            if size > 0.0 { v.push(Lick { p: v3(sw.target.x, 0.02, sw.target.z) + d * (r * l), dir: (d * (1.6 * (1.0 - x)) + UP * (0.5 + x)).norm(), len: size * 2.0, wid: size, x: x * 0.85, heat: 1.0 - 0.3 * x, seed: i + 1100 }); }
        }
        // what the blade lit goes on burning at the foot of the target and under a low stroke
        for i in 0..16u32 {
            let born = 0.04 + 0.10 * h1(i, 31);
            let x = (a - born) / (0.35 + 0.35 * h1(i, 32));
            if !(0.0..1.0).contains(&x) { continue; }
            let q = sw.at(sat(cluster(c, i + 90)), 1.0, 0.0);
            let p = if i % 2 == 1 && q.y < 0.45 * l { v3(q.x, 0.02, q.z) } else { let an = h1(i, 33) * 6.283; v3(sw.target.x + an.cos() * 0.5, 0.02, sw.target.z + an.sin() * 0.5) };
            let size = l * (0.09 + 0.13 * h1(i, 34)) * smooth(0.0, 0.15, x);
            if size > 0.0 { v.push(Lick { p, dir: UP, len: size * 2.4, wid: size, x: x * 0.8, heat: 0.95, seed: i + 700 }); }
        }
    }
    draw_licks(c, f, &v);
}

/// The blast of the hit as one connected mass: a white-hot heart, flames streaming out of it along the cut and up,
/// and, for a cut that comes down, a skirt running out over the floor. Pieces only tear off its rim.
fn blast(c: &Ctx, f: &mut Frame, arc: f32) {
    let (sw, l) = (c.sw, c.sw.len);
    let a = c.t - sw.hit_tau();
    if !(0.0..0.62).contains(&a) { return; }
    let cam = f.cam;
    let tg = sw.tangent(sw.spec.hit, 1.0);
    let grow = 1.0 - (-(a + 0.012) * 16.0).exp();
    let cool = smooth(0.05, 0.50, a);
    let amt = c.el.look.burn * c.el.look.opacity;
    let ramp = Ramp::new(c);
    // a short stroke gets a smaller blast, or its arc would be buried under it
    let room = mix(0.88, 1.0, smooth(3.0, 7.0, arc));
    // one field for both sheets: `p` in blade lengths from the heart, `lean` the way it is thrown
    let field = move |p: (f32, f32), lean: (f32, f32), reach: f32, seed: f32| -> f32 {
        let r = (p.0 * p.0 + p.1 * p.1).sqrt().max(1e-4);
        let (dx, dy) = (p.0 / r, p.1 / r);
        let to = dx * lean.0 + dy * lean.1;
        // rays of uneven length, drawn out along the throw
        let ray = noise(v3(dx * 2.3 + seed, dy * 2.3, a * 2.5)) * 0.65 + noise(v3(dx * 5.5, dy * 5.5 + seed, a * 4.0)) * 0.35;
        let far = reach * grow * (0.35 + 0.75 * ray) * (0.66 + 1.05 * to.max(0.0).powf(1.5) - 0.16 * (-to).max(0.0));
        // the gas streams outward: detail is long along the ray, fine across it
        let (wx, wy) = (noise(v3(p.0 * 4.0, p.1 * 4.0 - a * 5.0, seed)) - 0.5, noise(v3(p.0 * 4.0 + 9.0, p.1 * 4.0 - a * 5.0, seed)) - 0.5);
        let n = fbm(v3((dx * 0.8 + p.0 * 1.6 + wx * 0.9) * 3.0, (dy * 0.8 + p.1 * 1.6 + wy * 0.9) * 3.0, r * 2.6 - a * 9.0 + seed));
        let body = 1.0 - r / far.max(0.02);
        body.max(-1.5) * 0.85 + (n - 0.5) * (0.95 + 0.6 * cool) + 0.18 - 1.05 * cool
    };
    let shade = move |x: f32, rim: f32| -> [f32; 4] {
        if x <= 0.0 { return [0.0; 4]; }
        let al = smooth(0.0, 0.18 + 0.15 * cool, x) * amt * rim;
        let col = ramp.at(x * (1.08 - 0.35 * cool));
        [col.x * al, col.y * al, col.z * al, al * cover(x)]
    };
    let down = sat(-tg.y * 1.5);
    if down > 0.05 {
        let mid = v3(sw.target.x, 0.025, sw.target.z);
        let size = 1.25 * l;
        let mut m = Mesh::default();
        let v = |x: f32, z: f32| Vertex::new(mid + v3(x * size, 0.0, z * size), [x * 1.25, z * 1.25]);
        m.quad([v(-1.0, -1.0), v(1.0, -1.0), v(1.0, 1.0), v(-1.0, 1.0)]);
        let flat = v3(tg.x, 0.0, tg.z);
        let shade = shade.clone();
        f.draw(&m, Blend::Premul, move |q| {
            let r = (q.uv[0] * q.uv[0] + q.uv[1] * q.uv[1]).sqrt();
            shade(field((q.uv[0], q.uv[1]), (flat.x, flat.z), 1.25 * down * mix(1.0, room, 0.5), 17.0), smooth(1.24, 0.90, r))
        });
    }
    let (right, up) = (cam.right(), cam.up());
    let lean = { let d = tg * 1.0 + UP * (0.35 + 1.2 * a); let (x, y) = (d.dot(right), d.dot(up)); let n = (x * x + y * y).sqrt().max(0.3); (x / n, y / n) };
    let mid = sw.hit_point.lerp(cam.eye, 0.09) + UP * (0.25 * a * l) + tg * (0.16 * grow * l);
    let size = 1.5;
    let mut m = Mesh::default();
    let v = |x: f32, y: f32| { let mut p = mid + right * (x * size * l) + up * (y * size * l); if p.y < 0.03 { p = p.lerp(cam.eye, (0.03 - p.y) / (cam.eye.y - p.y).max(0.1)); } Vertex::new(p, [0.0, 0.0]) };
    m.quad([v(-1.0, -1.0), v(1.0, -1.0), v(1.0, 1.0), v(-1.0, 1.0)]);
    f.draw(&m, Blend::Premul, move |q| {
        // measured from the pixel ray, so sliding the lower corners off the floor bends nothing
        let ray = (q.p - cam.eye).norm();
        let z = (mid - cam.eye).dot(cam.forward()) / ray.dot(cam.forward());
        let d = cam.eye + ray * z - mid;
        let p = (d.dot(right) / l, d.dot(up) / l);
        let r = (p.0 * p.0 + p.1 * p.1).sqrt();
        shade(field(p, lean, 1.22 * room, 3.0), smooth(1.45, 1.15, r))
    });
}

/// Smoke left where the flame has burnt out: thin, slow, lit from below while fire is near.
/// The puffs only say where there is smoke; its shape comes from one field in space, so they join into a single trail.
fn smoke(c: &Ctx, f: &mut Frame) {
    let (sw, t, l) = (c.sw, c.t, c.sw.len);
    let cam = f.cam;
    let mut m = Mesh::default();
    const N: u32 = 40;
    for i in 0..N {
        let u = sat((i as f32 + h1(i, 51)) / N as f32);
        let born = sw.pass(u) + 0.07 + 0.10 * h1(i, 52);
        let x = (t - born) / (0.55 + 0.30 * h1(i, 53));
        if !(0.0..1.0).contains(&x) { continue; }
        let p = sw.at(u, 0.95 - 0.35 * h1(i, 54), 0.0) + UP * ((0.12 + 0.55 * x) * l) + sw.tangent(u, 1.0) * (0.2 * x * l);
        // drawn out along the stroke as seen from here, in very uneven sizes
        let view = (p - cam.eye).norm();
        let go = sw.tangent(u, 1.0);
        let along = go - view * go.dot(view);
        let long = 1.0 + 0.8 * along.len();
        let along = if along.len() > 0.2 { along.norm() } else { cam.right() };
        let s = l * (0.17 + 0.26 * h1(i, 55).powi(2)) * (0.7 + 0.9 * x);
        let (r, q) = (along * (s * long), along.cross(view).norm() * s);
        let k = smooth(0.0, 0.30, x) * (1.0 - smooth(0.35, 1.0, x));
        let v = |a: f32, b: f32| { let mut v = Vertex::new(p + r * a + q * b, [a, b]); v.c = [k, x, 0.0, 0.0]; v };
        m.quad([v(-1.0, -1.0), v(1.0, -1.0), v(1.0, 1.0), v(-1.0, 1.0)]);
    }
    let warm = c.el.pal.body[c.el.pal.body.len() / 2];
    // soot takes a trace of the flame's own hue
    let grey = v3(0.100, 0.100, 0.100).lerp(warm * (0.10 / (warm.x + warm.y + warm.z).max(0.05) * 3.0), 0.22);
    let thick = (0.55 + 0.4 * sat(c.el.traits.turbulence - c.el.traits.glow + 0.2)) * c.el.look.burn;
    // the field curls as it climbs
    let field = move |p: V3| {
        let p = p * (1.0 / l);
        let bend = v3(noise(p * 2.2 + v3(0.0, -t, 4.0)) - 0.5, 0.0, noise(p * 2.2 + v3(7.0, -t, 0.0)) - 0.5);
        fbm(p * 3.4 + bend * 1.6 - UP * (t * 1.9))
    };
    f.draw(&m, Blend::Premul, move |q| {
        let r2 = q.uv[0] * q.uv[0] + q.uv[1] * q.uv[1];
        if r2 >= 1.0 { return [0.0; 4]; }
        let n = field(q.p);
        let d = smooth(0.34, 0.80, n + 0.16) * (1.0 - r2).powi(2) * q.c[0] * thick * 1.5;
        // thinner above means a lit crown, thicker above means a shaded hollow
        let lit = smooth(-0.10, 0.12, n - field(q.p + UP * (0.09 * l)));
        let near = (1.0 - q.c[1]).powi(2);
        let col = grey * (0.28 + 0.85 * lit) + warm * (0.30 * near * (1.0 - 0.7 * lit));
        let d = d.min(0.9);
        [col.x * d, col.y * d, col.z * d, d]
    });
}

/// Warm light of the flames on the floor under the stroke: it flickers and follows where gas is still hot.
fn glow(c: &Ctx, f: &mut Frame) {
    let (sw, t, l) = (c.sw, c.t, c.sw.len);
    let ramp = Ramp::new(c);
    let col = ramp.stops[ramp.stops.len() / 2];
    let mut v = vec![];
    for i in 0..9u32 {
        let u = (i as f32 + 0.5) / 9.0;
        let age = t - sw.pass(u);
        if age <= 0.0 { continue; }
        let k = smooth(0.0, 0.05, age) * (1.0 - smooth(0.15, 0.60, age)) * (0.75 + 0.5 * noise(v3(t * 22.0, i as f32 * 5.0, 0.0)));
        if k > 0.01 { v.push(Light { p: sw.at(u, 0.9, 0.0) + UP * (0.25 * l), color: col * (1.5 * k * c.el.look.burn * c.el.look.emission), radius: 2.2 * l }); }
    }
    f.light_stage(&v);
    if !f.ground { return; }
    // the floor is dark and would swallow that light: lay down what it returns, tightest under low flames
    let a = t - sw.hit_tau();
    let mut spots: Vec<(V3, f32)> = (0..14).filter_map(|i| {
        let u = (i as f32 + 0.5) / 14.0;
        let age = t - sw.pass(u);
        let k = smooth(0.0, 0.05, age) * (1.0 - smooth(0.12, 0.55, age)) * (0.7 + 0.6 * noise(v3(t * 18.0, i as f32 * 5.0, 3.0)));
        (k > 0.01).then(|| (sw.at(u, 0.95, 0.0), k * 0.30))
    }).collect();
    if a > 0.0 { spots.push((v3(sw.target.x, 0.55 * l, sw.target.z), 2.2 * (-a * 5.5).exp())); }
    if spots.is_empty() { return; }
    let mid = spots.iter().fold(V3::default(), |s, q| s + q.0) * (1.0 / spots.len() as f32);
    let col = ramp.stops[ramp.stops.len() / 2].lerp(ramp.stops[0], 0.60) * (0.125 * c.el.look.burn * c.el.look.emission);
    let mut m = Mesh::default();
    let v = |x: f32, z: f32| Vertex::new(v3(mid.x + x * 2.4 * l, 0.008, mid.z + z * 2.4 * l), [x, z]);
    m.quad([v(-1.0, -1.0), v(1.0, -1.0), v(1.0, 1.0), v(-1.0, 1.0)]);
    f.draw(&m, Blend::Add, move |q| {
        let far = smooth(1.0, 0.40, (q.uv[0] * q.uv[0] + q.uv[1] * q.uv[1]).sqrt());
        let e: f32 = spots.iter().map(|(p, k)| { let d = *p - q.p; let h = p.y.max(0.15); k * h * l / (d.dot(d) + 0.10 * l * l).powf(1.5) * l }).sum();
        // light on a rough floor: never quite even
        let v = col * (e * far * (0.85 + 0.3 * noise(v3(q.p.x * 3.0, 0.0, q.p.z * 3.0))));
        [v.x, v.y, v.z, 0.0]
    });
}

/// Everything that burns, back to front: light on the stage, smoke, the body shells, loose licks.
pub fn body(c: &Ctx, f: &mut Frame) {
    if c.el.look.burn <= 0.02 { return; }
    let arc = arc(c);
    glow(c, f);
    let ramp = Ramp::new(c);
    let warm = ramp.stops[1];
    around::ground(c, f, 1.0, 0.0, move |coal| ramp.at(0.55 * coal) * (1.6 * coal));
    smoke(c, f);
    around::air(c, f, &around::Air { thick: 1.0, tint: v3(1.0, 1.0, 1.0), light: v3(warm.x, warm.y * 0.8, warm.z * 0.15) * 0.55 });
    for shell in [2, 1, 0] { body_shell(c, f, shell, arc); }
    blast(c, f, arc);
    licks(c, f);
}

/// What the blade leaves on the target: a charred, crooked gash whose bed glows and dies in patches.
/// It covers the surface instead of adding to it, so the glow keeps the flame's hue on a bright target.
pub fn scorch(c: &Ctx, f: &mut Frame, shell: &Mesh, plane: V3) {
    let a = c.t - c.sw.hit_tau();
    let amt = c.el.look.burn.max(c.el.look.bolts);
    if amt <= 0.02 || a < 0.0 { return; }
    let (eye, hit) = (f.cam.eye, c.sw.hit_point);
    let cut = plane.cross((hit - eye).norm()).norm();
    let ramp = Ramp::new(c);
    let heat = 1.35 * (-a * 2.6).exp() + 0.7 * (-a * 9.0).exp();
    // the char only shows once the bed has cooled from white
    let char = smooth(0.02, 0.22, a);
    let fade = 1.0 - smooth(0.70, 0.90, a);
    f.draw(shell, Blend::Premul, move |q| {
        if q.n.dot(q.view) >= 0.0 { return [0.0; 4]; }
        let bend = (noise(q.p * 4.5) - 0.5) * 0.11 + (noise(q.p * 13.0) - 0.5) * 0.045;
        let d = ((q.p - eye).dot(plane) + bend).abs();
        // widest where the blade bit, running out to nothing at both ends
        let run = (q.p - hit).dot(cut) / 0.62;
        let wide = (1.0 - run * run).max(0.015).powf(0.8) * (0.55 + 1.2 * noise(q.p * 6.0 + v3(5.0, 0.0, 0.0)));
        let grain = fbm(q.p * 16.0);
        let soot = smooth(1.0, 0.15, d / (0.135 * wide) + (grain - 0.5) * 1.1);
        let bed = smooth(1.0, 0.0, d / (0.056 * wide) + (grain - 0.5) * 1.3);
        // coals: the bed cools unevenly, and air moving over it makes it breathe
        let x = bed * (heat * (0.55 + 0.9 * noise(q.p * 10.0 + v3(0.0, a * 2.0, 0.0))));
        let col = ramp.at(x) * smooth(0.02, 0.22, x);
        let k = mix(bed, soot, char) * 0.92 * amt * fade;
        [col.x * k, col.y * k, col.z * k, k]
    });
}

/// Embers: small hot specks that swirl up and cool from white to red, a few of them large.
pub fn embers(c: &Ctx, cam: &Camera, out: &mut Lines) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.burn);
    if amt <= 0.02 { return; }
    let l = sw.len;
    let ramp = Ramp::new(c);
    let hit = sw.hit_tau();
    let falls = falling(c);
    // the instant of the hit: a white heart no longer than the blast itself, and sparks that the flames thrown along the
    // cut (see `licks`) carry with them. One long straight white line reads as a laser that has nothing to do with fire
    let a = t - hit;
    if (0.0..0.20).contains(&a) {
        let go = sw.tangent(sw.spec.hit, 1.0);
        let o = sw.hit_point.lerp(cam.eye, 0.10);
        let k = 1.0 - smooth(0.02, 0.10, a);
        out.needle(cam, o - go * (0.55 * l), o + go * (1.10 * l), 0.36, 0.034 * l * (0.4 + 0.6 * k), 2.2 * amt * k * k, ramp.at(0.85), 0.8);
        for i in 0..(70.0 * amt) as u32 {
            let q = |k: u32| h1(i + 9000, k);
            let life = 0.07 + 0.13 * q(1);
            let x = a / life;
            if x >= 1.0 { continue; }
            let d = (go + v3(q(3) - 0.5, q(4) * 0.9 - 0.20, q(5) - 0.5) * (0.35 + 1.1 * q(8))).norm();
            let (p, v) = c.fly(o, d * (3.0 + 15.0 * q(6)), a, i + 40);
            let half = v * ((0.005 + 0.009 * q(7)) * (1.0 - 0.6 * x));
            out.needle(cam, p - half, p + half, 0.75, l * (0.003 + 0.010 * q(2).powi(4)) * (1.0 - 0.6 * x), 1.8 * (1.0 - smooth(0.5, 1.0, x)), ramp.at(0.95 - 0.55 * x), 0.3 * (1.0 - x));
        }
    }
    for i in 0..(750.0 * amt) as u32 {
        let q = |k: u32| h1(i + 5000, k);
        let burst = i % 3 == 0;
        let u = sat(cluster(c, i + 1200) + (q(1) - 0.5) * 0.16);
        let born = if burst { hit + 0.02 * q(2) } else { sw.pass(u) + 0.35 * q(2) * q(2) };
        let age = t - born;
        // loose sparks over the arc of a falling cut pull the eye off the hit: they wait until it has landed
        if !burst && q(13) < 0.7 * falls * smooth(hit + 0.25, hit, t) { continue; }
        let life = (0.30 + 0.60 * q(3)).min(1.09 - born);
        if age <= 0.0 || age >= life { continue; }
        let (p0, v0) = if burst {
            let d = v3(q(4) - 0.5, q(5) - 0.25, q(6) - 0.5).norm();
            (sw.hit_point.lerp(cam.eye, 0.04), d * (0.8 + 3.2 * q(7) * q(7)) + sw.tangent(sw.spec.hit, 1.0) * (1.6 * q(8)))
        } else {
            (sw.at(u, 1.1 - 0.5 * q(5), 0.05), sw.tangent(u, 1.0) * (0.5 + 1.6 * q(6)) + sw.dir(u) * (3.0 * q(7).powi(2) - 0.2) + UP * (0.7 * q(8)))
        };
        let (p, v) = c.fly(p0, v0 * (1.2 * c.el.look.spread), age, i);
        let x = age / life;
        let flick = 0.55 + 0.45 * (t * 60.0 * (0.5 + q(9)) + q(10) * 6.28).sin();
        let size = l * (0.0022 + 0.0085 * q(11).powi(5)) * (1.0 - 0.5 * x);
        let size = size * if i % 17 == 0 { 1.7 } else { 1.0 };
        let half = v * (0.010 + 0.014 * q(12)) + v.norm() * (size * 4.0);
        let heat = 1.0 - 0.75 * x;
        out.needle(cam, p - half, p + half, 0.6, size, 1.7 * (1.0 - smooth(0.75, 1.0, x)) * flick, ramp.at(heat), 0.25 * heat * heat);
    }
}
