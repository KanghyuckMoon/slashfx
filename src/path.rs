//! Blade path settings, the sweep surface derived from them, and automatic camera framing.
use crate::math::*;
use anyhow::{bail, Result};
use serde::Deserialize;

/// One blade pose keyframe.
#[derive(Deserialize, Clone, Copy, Debug)]
pub struct Key {
    /// Grip-side end of the blade, metres.
    pub base: [f32; 3],
    /// Tip of the blade, metres.
    pub tip: [f32; 3],
}
/// Optional fixed camera; without it the view is derived from the path bounds.
#[derive(Deserialize, Clone, Copy, Debug)]
pub struct View {
    /// Camera position.
    pub eye: [f32; 3],
    /// Point looked at.
    pub look_at: [f32; 3],
}
/// Contents of a path file.
#[derive(Deserialize, Clone, Debug)]
pub struct PathSpec {
    /// Seconds the blade takes from the first key to the last.
    pub swing: f32,
    /// Seconds until the effect is gone.
    pub life: f32,
    /// Path fraction at which the blade meets the target.
    pub hit: f32,
    /// Player foot position.
    pub player: [f32; 3],
    /// Target foot position.
    pub target: [f32; 3],
    /// Fixed view override.
    pub camera: Option<View>,
    /// Keyframes, evenly spaced along the path.
    pub key: Vec<Key>,
}
/// Reference swing and life: all effect timing is written in this clock ("tau").
pub const TAU_SWING: f32 = 0.34;
/// Reference effect length in tau.
pub const TAU_LIFE: f32 = 1.10;

fn a3(a: [f32; 3]) -> V3 { v3(a[0], a[1], a[2]) }

/// The swept surface of one swing with everything effect layers need to place themselves.
#[derive(Clone, Debug)]
pub struct Sweep {
    /// The settings it came from.
    pub spec: PathSpec,
    /// Mean blade length: the unit of every size in the effect.
    pub len: f32,
    /// Where the blade meets the target.
    pub hit_point: V3,
    /// Player foot.
    pub player: V3,
    /// Target foot.
    pub target: V3,
    /// Mean point of the middle of the blade over the swing.
    pub centre: V3,
    /// 1 for a level sweep, 0 for a steeply rising or falling one.
    pub level: f32,
    /// Distance the tip travels, in blade lengths.
    pub arc: f32,
    /// Sign that makes the sweep normal point up.
    side: f32,
    /// Camera position, once known: lets a stroke seen end-on turn its width towards the screen.
    pub eye: Option<V3>,
    /// Which way (+1 or -1) a foreshortened width turns: one choice for the whole stroke, so it never folds.
    turn_sign: f32,
    /// How much the blade runs close to the floor, 0 (never) to 1 (long and low).
    pub floor_near: f32,
}
impl Sweep {
    /// Validate settings and precompute the frame.
    pub fn new(spec: PathSpec) -> Result<Sweep> {
        if spec.key.len() < 2 { bail!("a path needs at least two [[key]] entries"); }
        if !(spec.swing > 0.0 && spec.life > spec.swing) { bail!("need 0 < swing < life"); }
        if !(0.05..=0.95).contains(&spec.hit) { bail!("hit must be in 0.05..0.95"); }
        let len = spec.key.iter().map(|k| (a3(k.tip) - a3(k.base)).len()).sum::<f32>() / spec.key.len() as f32;
        if len < 0.05 { bail!("blade is too short"); }
        let (player, target) = (a3(spec.player), a3(spec.target));
        let mut s = Sweep { spec, len, hit_point: V3::default(), player, target, centre: V3::default(), side: 1.0, level: 1.0, arc: 1.0, eye: None, turn_sign: 1.0, floor_near: 0.0 };
        let mut n = V3::default();
        let mut c = V3::default();
        for i in 0..32 {
            let u = (i as f32 + 0.5) / 32.0;
            n += s.tangent(u, 0.8).cross(s.dir(u));
            c += s.at(u, 0.6, 0.0) / 32.0;
        }
        s.centre = c;
        // share of the swing in which the outer half of the blade is low, in blade lengths
        let low: f32 = (0..48).map(|i| { let (b, t) = s.blade((i as f32 + 0.5) / 48.0); 1.0 - smooth(0.35, 0.80, t.y.min(b.lerp(t, 0.6).y) / len) }).sum::<f32>() / 48.0;
        s.floor_near = smooth(0.30, 0.65, low);
        let arc: f32 = (0..32).map(|i| (s.blade((i + 1) as f32 / 32.0).1 - s.blade(i as f32 / 32.0).1).len()).sum();
        let rise = (s.blade(1.0).1.y - s.blade(0.0).1.y).abs() / arc.max(1e-3);
        s.level = 1.0 - smooth(0.34, 0.42, rise);
        s.arc = arc / len;
        // a flat or nearly vertical sweep still needs one consistent side: up first, then towards +z
        s.side = if n.y.abs() > 0.15 * n.len() { n.y.signum() } else if n.z < 0.0 { -1.0 } else { 1.0 };
        let (b, t) = s.blade(s.spec.hit);
        let aim = target + v3(0.0, 0.95, 0.0);
        let k = sat((aim - b).dot(t - b) / (t - b).dot(t - b));
        // the burst sits on the near surface of the target, not inside it
        let on = b.lerp(t, k);
        s.hit_point = aim + (on - aim).norm() * 0.32;
        Ok(s)
    }
    /// Base and tip at path fraction `u` (clamped), Catmull-Rom through the keys.
    pub fn blade(&self, u: f32) -> (V3, V3) {
        let n = self.spec.key.len();
        let x = sat(u) * (n - 1) as f32;
        let i = (x.floor() as usize).min(n - 2);
        let s = x - i as f32;
        let eval = |get: &dyn Fn(&Key) -> V3| {
            let p = |k: isize| {
                if k < 0 { get(&self.spec.key[0]) * 2.0 - get(&self.spec.key[1]) }
                else if k as usize >= n { get(&self.spec.key[n - 1]) * 2.0 - get(&self.spec.key[n - 2]) }
                else { get(&self.spec.key[k as usize]) }
            };
            let i = i as isize;
            let (a, b, c, d) = (p(i - 1), p(i), p(i + 1), p(i + 2));
            (b * 2.0 + (c - a) * s + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (s * s) + (b * 3.0 - a - c * 3.0 + d) * (s * s * s)) * 0.5
        };
        (eval(&|k| a3(k.base)), eval(&|k| a3(k.tip)))
    }
    /// Unit direction from base to tip.
    pub fn dir(&self, u: f32) -> V3 { let (b, t) = self.blade(u); (t - b).norm() }
    /// Point at path fraction `u`, `r` blade lengths from base (0) to tip (1), lifted `h` blade lengths off the sweep.
    /// `u` beyond 1 carries on along the last tangent and curls over.
    pub fn at(&self, u: f32, r: f32, h: f32) -> V3 {
        let raw = |u: f32| self.across(u, r).0;
        let mut roll = 0.0;
        let mut p = if u <= 1.0 { let a = self.across(u.max(0.0), r); roll = a.1; a.0 } else {
            let e = raw(1.0);
            let tan = (e - raw(0.98)) / 0.02;
            let x = u - 1.0;
            e + tan * x - UP * (x * x * 3.0 * self.len)
        };
        // lift off the surface, rolled together with the width so the sheet keeps its shape
        if h != 0.0 { p += self.normal(u).rotate(self.tangent(u, 0.9), roll) * (h * self.len); }
        p.y = p.y.max(0.04);
        p
    }
    /// Point `r` blade lengths across the stroke. When the camera would see the blade nearly end-on,
    /// the width turns towards the screen (the tip stays on the true path) so the stroke never becomes a thread.
    fn across(&self, u: f32, r: f32) -> (V3, f32) {
        let (b, t) = self.blade(u);
        let Some(eye) = self.eye else { return (b.lerp(t, r), 0.0) };
        let v = (t - eye).norm();
        let d = (t - b).norm();
        // roll the width about the direction of travel (never shrinking or shearing it), by an angle averaged
        // over a stretch of path so the surface does not fold
        let mut turn = 0.0;
        for i in -4..=4 {
            let at = sat(u + i as f32 * 0.09);
            let (tg, d) = (self.tangent(at, 0.9), self.dir(at));
            let tg_s = (tg - v * tg.dot(v)).norm();
            // apparent width per metre of blade: below about three quarters it is turned up
            let k = 1.0 - smooth(0.30, 0.85, (d - v * d.dot(v)).cross(tg_s).len());
            let side = v.cross(tg_s).norm() * self.turn_sign;
            let flat = (d - tg * d.dot(tg)).norm();
            let angle = flat.cross(side).dot(tg).atan2(flat.dot(side));
            turn += angle * k * 0.75 * (1.0 - smooth(2.1, 2.9, angle.abs())) / 9.0;
        }
        (b.lerp(t, 0.72) + d.rotate(self.tangent(u, 0.9), turn) * ((r - 0.72) * (t - b).len()), turn)
    }
    /// Tell the surface where the camera is, so foreshortened stretches can turn their width to it.
    pub fn set_eye(&mut self, eye: V3) {
        let sum: f32 = (0..24).map(|i| {
            let u = (i as f32 + 0.5) / 24.0;
            let v = (self.blade(u).1 - eye).norm();
            let tg = self.tangent(u, 0.9);
            v.cross((tg - v * tg.dot(v)).norm()).dot(self.dir(u))
        }).sum();
        self.turn_sign = if sum < 0.0 { -1.0 } else { 1.0 };
        self.eye = Some(eye);
    }
    /// Viewing direction (from the aim to the camera) for a path without a fixed camera: a third-person view from
    /// behind the player and above, at the azimuth and height that show the most of the swept surface while the
    /// player does not cover the target.
    fn best_direction(&self, aspect: f32) -> V3 {
        let back = self.player - self.target;
        let base = back.x.atan2(back.z);
        let mut best = (f32::MIN, v3(0.0, 0.5, 1.0).norm());
        for ai in -12..=12 {
            for ei in 0..=6 {
                let off = (ai as f32 * 5.0).to_radians();
                let el = (20.0 + ei as f32 * 4.0f32).to_radians();
                let az = base + off;
                let d = v3(az.sin() * el.cos(), el.sin(), az.cos() * el.cos());
                let r = (-d).cross(UP).norm();
                let u = r.cross(-d);
                let flat = |p: V3| (p.dot(r), p.dot(u));
                let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
                let mut see = |p: (f32, f32)| { lo = (lo.0.min(p.0), lo.1.min(p.1)); hi = (hi.0.max(p.0), hi.1.max(p.1)); };
                for c in [self.player, self.target] { see(flat(c)); see(flat(c + UP * 1.8)); }
                let mut area = 0.0;
                for i in 0..32 {
                    let (a, b) = (i as f32 / 32.0, (i + 1) as f32 / 32.0);
                    let q = [self.at(a, 0.3, 0.0), self.at(a, 1.13, 0.0), self.at(b, 1.13, 0.0), self.at(b, 0.3, 0.0)].map(flat);
                    q.iter().for_each(|&p| see(p));
                    let twice: f32 = (0..4).map(|k| q[k].0 * q[(k + 1) % 4].1 - q[(k + 1) % 4].0 * q[k].1).sum();
                    area += twice.abs() * 0.5 * (0.4 + 0.6 * smooth(0.1, 0.7, a));
                }
                let size = ((hi.0 - lo.0) / aspect).max(hi.1 - lo.1).max(0.1);
                let (p, t) = (flat(self.player + UP * 0.9), flat(self.target + UP * 0.9));
                let apart = ((p.0 - t.0) / 0.9).hypot((p.1 - t.1) / 1.7);
                let actors = 0.35 + 0.65 * smooth(0.25, 0.85, apart);
                let natural = (1.0 - 0.30 * (off / 1.05).powi(2)) * (1.0 - 0.20 * ((el.to_degrees() - 30.0) / 14.0).powi(2));
                let score = area / (size * size) * actors * natural;
                if score > best.0 { best = (score, d); }
            }
        }
        best.1
    }
    /// Unit travel direction of the point at radius `r`.
    pub fn tangent(&self, u: f32, r: f32) -> V3 {
        let u = u.clamp(0.0, 1.0);
        let p = |u: f32| { let (b, t) = self.blade(u); b.lerp(t, r.max(0.3)) };
        (p((u + 0.01).min(1.0)) - p((u - 0.01).max(0.0))).norm()
    }
    /// Unit normal of the sweep surface.
    pub fn normal(&self, u: f32) -> V3 { let u = u.min(1.0); (self.tangent(u, 0.8).cross(self.dir(u)) * self.side).norm() }
    /// Blade progress at real time `t`: eased, fastest in the middle.
    pub fn u_at(&self, t: f32) -> f32 { let x = sat(t / self.spec.swing); let y = x * x * (3.0 - 2.0 * x); mix(x, y, 0.7) }
    /// Effect clock (reference seconds) of real time `t`.
    pub fn tau(&self, t: f32) -> f32 {
        let s = &self.spec;
        if t < s.swing { t / s.swing * TAU_SWING } else { TAU_SWING + (t - s.swing) / (s.life - s.swing) * (TAU_LIFE - TAU_SWING) }
    }
    /// Blade progress at clock `tau`.
    pub fn head(&self, tau: f32) -> f32 { self.u_at(tau / TAU_SWING * self.spec.swing) }
    /// Clock at which the blade passes path fraction `u`.
    pub fn pass(&self, u: f32) -> f32 {
        if u >= 1.0 { return TAU_SWING + (u - 1.0) * 0.6; }
        let (mut a, mut b) = (0.0, TAU_SWING);
        for _ in 0..18 { let m = 0.5 * (a + b); if self.head(m) < u { a = m } else { b = m } }
        a
    }
    /// Clock of the hit.
    pub fn hit_tau(&self) -> f32 { self.pass(self.spec.hit) }
    /// Camera position and aim: the override, or a fit of the whole sweep, both actors and some spray room.
    /// `back` scales the distance (used by self-correction).
    pub fn view(&self, aspect: f32, back: f32, original: bool) -> (V3, V3) {
        if let (Some(c), true) = (self.spec.camera, original) {
            let (e, a) = (a3(c.eye), a3(c.look_at));
            return (a + (e - a) * back, a);
        }
        let d = self.best_direction(aspect);
        let f = -d;
        let r = f.cross(UP).norm();
        let u = r.cross(f);
        let mut pts = vec![];
        for i in 0..=40 {
            let x = i as f32 / 40.0;
            pts.push(self.at(x, 1.3, 0.0));
            pts.push(self.at(x, 0.1, 0.0));
            if x > 0.6 { pts.push(self.at(x, 1.2, 0.35)); }
        }
        for c in [self.player, self.target] {
            pts.push(c);
            pts.push(c + v3(0.0, 1.8, 0.0));
        }
        let h = self.hit_point;
        for o in [r, -r] { pts.push(h + o * (1.0 * self.len)); }
        let ty = (15.0f32).to_radians().tan() * 0.90;
        let tx = ty * aspect;
        let mut aim = self.centre;
        let mut dist = 10.0;
        for _ in 0..4 {
            dist = 0.0f32;
            for &p in &pts {
                let q = p - aim;
                dist = dist.max(q.dot(r).abs() / tx - q.dot(f)).max(q.dot(u).abs() / ty - q.dot(f));
            }
            // recentre on the projected extent
            let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
            for &p in &pts {
                let q = p - aim;
                let z = dist + q.dot(f);
                let (x, y) = (q.dot(r) / z, q.dot(u) / z);
                lo = (lo.0.min(x), lo.1.min(y));
                hi = (hi.0.max(x), hi.1.max(y));
            }
            aim += r * ((lo.0 + hi.0) * 0.5 * dist) + u * ((lo.1 + hi.1) * 0.5 * dist);
        }
        let dist = dist.max(9.0) * back;
        (aim + d * dist, aim)
    }
}
