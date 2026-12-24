//! Geometry helpers. Line widths are clamped to pixels and dimmed below the clamp; every stroke tapers at both ends.
use crate::{math::*, stage::*};

/// One point of a light line: position, core half width in metres, brightness.
#[derive(Clone, Copy)]
pub struct Pt {
    /// Position.
    pub p: V3,
    /// Core half width, metres.
    pub w: f32,
    /// Brightness.
    pub i: f32,
}
/// A batch of camera-facing light lines with a hot core and a halo.
#[derive(Default)]
pub struct Lines {
    m: Mesh,
}
impl Lines {
    /// Add a polyline of colour `col`; `white` is how much of a white core it has.
    pub fn add(&mut self, cam: &Camera, pts: &[Pt], col: V3, white: f32) {
        let n = pts.len();
        if n < 2 { return; }
        let base = self.m.v.len() as u32;
        for k in 0..n {
            let mut q = pts[k];
            // never thinner than ~1.2 pixels; a thinner line is drawn dimmer instead of aliasing
            let min = cam.px(q.p) * 0.62;
            if q.w < min { q.i *= (q.w / min).max(0.0).sqrt(); q.w = min; }
            let tan = (pts[(k + 1).min(n - 1)].p - pts[k.saturating_sub(1)].p).norm();
            let side = tan.cross((q.p - cam.eye).norm()).norm() * (q.w * 5.0);
            for s in [-1.0f32, 1.0] {
                let mut v = Vertex::new(q.p + side * s, [s, 0.0]);
                v.c = [col.x * q.i, col.y * q.i, col.z * q.i, white * q.i];
                self.m.push(v);
            }
        }
        for k in 0..n - 1 {
            if pts[k].i <= 0.001 && pts[k + 1].i <= 0.001 { continue; }
            let a = base + 2 * k as u32;
            self.m.tri(a, a + 1, a + 2);
            self.m.tri(a + 1, a + 3, a + 2);
        }
    }
    /// Straight needle from `a` to `b`, thickest at `peak` (0..1).
    #[allow(clippy::too_many_arguments)]
    pub fn needle(&mut self, cam: &Camera, a: V3, b: V3, peak: f32, w: f32, i: f32, col: V3, white: f32) {
        const N: usize = 60;
        // ends that would sink into the floor slide toward the eye: same picture, never clipped
        let lift = |p: V3| if p.y < 0.06 { p.lerp(cam.eye, (0.06 - p.y) / (cam.eye.y - p.y).max(0.1)) } else { p };
        let pts: Vec<Pt> = (0..=N).map(|k| {
            let x = k as f32 / N as f32;
            let e = sat(if x < peak { x / peak } else { (1.0 - x) / (1.0 - peak) });
            Pt { p: lift(a.lerp(b, x)), w: w * (0.06 + 0.94 * e.powf(1.4)), i: i * e.powf(0.45) }
        }).collect();
        self.add(cam, &pts, col, white);
    }
    /// Draw additively. `ink` above 0 also darkens what is behind, so dim elements still read.
    pub fn draw(&self, f: &mut Frame, ink: f32, dark: V3) {
        if ink > 0.02 {
            f.draw(&self.m, Blend::Alpha, |q| {
                let x = q.uv[0].abs() * 5.0;
                let lum = v3(q.c[0], q.c[1], q.c[2]).peak();
                [dark.x, dark.y, dark.z, (-(x * x) / 7.0).exp() * sat(lum) * ink]
            });
        }
        f.draw(&self.m, Blend::Add, |q| {
            let x = q.uv[0].abs() * 5.0;
            let core = (-(x * x) * 0.9).exp();
            let halo = (-(x * x) / 4.0).exp() * 0.16 + (1.0 - x / 5.0).max(0.0).powi(3) * 0.03;
            let w = q.c[3] * core * 2.2;
            let k = core * 1.4 + halo;
            [q.c[0] * k + w, q.c[1] * k + w, q.c[2] * k + w, 1.0]
        });
    }
}
/// Camera-facing tapered ribbon through `pts`. uv = (along, across -1..1).
pub fn ribbon(m: &mut Mesh, cam: &Camera, pts: &[V3], width: impl Fn(f32) -> f32, col: [f32; 4]) {
    let n = pts.len();
    if n < 2 { return; }
    let base = m.v.len() as u32;
    for i in 0..n {
        let s = i as f32 / (n - 1) as f32;
        let tg = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).norm();
        let side = tg.cross(pts[i] - cam.eye).norm();
        let mut w = width(s);
        let mut c = col;
        let min = cam.px(pts[i]) * 0.7;
        if w < min { c[3] *= sat(w / min).sqrt(); w = min; }
        for x in [-1.0f32, 1.0] {
            let mut v = Vertex::new(pts[i] + side * (w * x), [s, x]);
            v.c = c;
            m.push(v);
        }
    }
    for i in 0..n as u32 - 1 {
        let a = base + 2 * i;
        m.tri(a, a + 1, a + 2);
        m.tri(a + 1, a + 3, a + 2);
    }
}
/// Round drop stretched along `stretch`.
pub fn sphere(m: &mut Mesh, c: V3, r: f32, stretch: V3, a: f32) {
    if r <= 0.001 { return; }
    let (ns, nr) = (10usize, 6usize);
    let base = m.v.len() as u32;
    let sl = stretch.len().min(1.5);
    let dir = stretch.norm();
    for i in 0..=nr {
        let th = i as f32 / nr as f32 * std::f32::consts::PI;
        for j in 0..=ns {
            let ph = j as f32 / ns as f32 * std::f32::consts::TAU;
            let n = v3(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin());
            let mut v = Vertex::new(c + n * r + dir * (n.dot(dir) * r * sl), [0.0, 0.0]);
            v.n = n;
            v.c = [1.0, 1.0, 1.0, a];
            m.push(v);
        }
    }
    for i in 0..nr as u32 { for j in 0..ns as u32 {
        let a = base + i * (ns as u32 + 1) + j;
        let b = a + ns as u32 + 1;
        m.tri(a, b, a + 1);
        m.tri(a + 1, b, b + 1);
    } }
}
/// Glassy drop material tinted by `tint` with `hot` highlights.
pub fn drop_shader(cam: Camera, tint: V3, hot: V3) -> impl Fn(&Frag) -> [f32; 4] + Sync {
    move |q| {
        let n = q.n;
        if n.dot(q.view) > 0.0 { return [0.0; 4]; }
        let rim = (1.0 - sat(-n.dot(q.view))).powf(1.6);
        let (sx, sy) = (n.dot(cam.right()), n.dot(cam.up()));
        let bg = q.scene(-sx * 22.0, sy * 22.0);
        let l = (cam.up() * 0.65 - cam.right() * 0.45 - cam.forward() * 0.6).norm();
        let spec = sat((n.dot(l) - 0.90) / 0.06);
        let col = bg * 0.75 + tint * 0.22 + tint.lerp(hot, 0.4) * rim + hot * (spec * 2.2);
        let a = sat(q.c[3]);
        [col.x * a, col.y * a, col.z * a, a]
    }
}

/// Per-triangle data of the faceted material.
#[derive(Clone, Copy)]
struct Tri { h: [f32; 3], col: V3, alpha: f32, edge: f32, grad: [f32; 3], seed: f32 }
/// Translucent glassy triangles with bright rims, sorted and drawn together.
#[derive(Default)]
pub struct Facets {
    m: Mesh,
    d: Vec<Tri>,
}
impl Facets {
    /// Add a triangle. `edge` is the rim line strength.
    pub fn add(&mut self, cam: &Camera, p: [V3; 3], col: V3, alpha: f32, edge: f32, seed: u32) {
        let s = p.map(|q| cam.project(q));
        let area = ((s[1].0 - s[0].0) * (s[2].1 - s[0].1) - (s[1].1 - s[0].1) * (s[2].0 - s[0].0)).abs();
        let k = cam.zoom();
        let len = |a: usize, b: usize| ((s[a].0 - s[b].0).powi(2) + (s[a].1 - s[b].1).powi(2)).sqrt().max(1e-3);
        let h = [area / len(1, 2) / k, area / len(2, 0) / k, area / len(0, 1) / k];
        let id = self.d.len() as f32;
        self.d.push(Tri { h, col, alpha, edge, grad: [hash(seed ^ 11), hash(seed ^ 23), hash(seed ^ 37)], seed: hash(seed ^ 51) });
        let bary = [[1.0, 0.0], [0.0, 1.0], [0.0, 0.0]];
        let b = self.m.v.len() as u32;
        for i in 0..3 {
            let mut v = Vertex::new(p[i], bary[i]);
            v.c = [id, 0.0, 0.0, 0.0];
            self.m.v.push(v);
        }
        self.m.tri(b, b + 1, b + 2);
    }
    /// Elongated bipyramid crystal pointing along `axis`.
    #[allow(clippy::too_many_arguments)]
    pub fn crystal(&mut self, cam: &Camera, c: V3, axis: V3, side: V3, len: f32, wid: f32, col: V3, alt: V3, alpha: f32, rim: f32, seed: u32) {
        let a = axis.norm();
        let s = (side - a * side.dot(a)).norm();
        let n = a.cross(s);
        let back = c - a * (len * 0.38);
        let front = c + a * (len * 0.62);
        let mid = c - a * (len * (0.02 + 0.16 * hash(seed ^ 2)));
        let ring = [mid + s * (wid * (0.5 + 0.3 * hash(seed ^ 3))), mid + n * (wid * 0.34) + a * (len * 0.08), mid - s * (wid * (0.4 + 0.3 * hash(seed ^ 4))) - a * (len * 0.06), mid - n * (wid * 0.3)];
        let light = v3(0.3, 0.85, 0.45).norm();
        for i in 0..4 {
            for (k, tip) in [front, back].iter().enumerate() {
                let p = [*tip, ring[i], ring[(i + 1) % 4]];
                let mid3 = (p[0] + p[1] + p[2]) / 3.0;
                let mut nn = (p[1] - p[0]).cross(p[2] - p[0]).norm();
                if nn.dot(mid3 - mid) < 0.0 { nn = -nn; }
                let view = (mid3 - cam.eye).norm();
                let sd = seed * 16 + (i * 2 + k) as u32;
                let spec = (-nn.dot((view - light).norm())).abs().powi(12);
                // neighbouring faces differ about 2:1 so the solid reads
                let tone = if (i + k) % 2 == 0 { 1.15 } else { 0.55 } * (0.85 + 0.3 * nn.dot(light).abs());
                let base = if hash(sd) < 0.3 { col.lerp(alt, 0.7) } else { col };
                let c2 = base * tone + v3(1.0, 1.0, 1.0) * (spec * 0.45);
                let front_face = nn.dot(view) < 0.0;
                self.add(cam, p, c2, if front_face { alpha } else { alpha * 0.45 }, if front_face { rim } else { 0.15 }, sd);
            }
        }
    }
    /// Draw far to near; `iri` is the rainbow drift, `rim_col` the colour rims lean to.
    pub fn draw(mut self, f: &mut Frame, iri: f32, rim_col: V3, gain: f32) {
        if self.d.is_empty() { return; }
        self.m.sort_back_to_front(&f.cam);
        let d = self.d;
        f.draw(&self.m, Blend::Premul, |q| {
            let t = &d[(q.c[0] + 0.5) as usize];
            let b = [q.uv[0], q.uv[1], 1.0 - q.uv[0] - q.uv[1]];
            let e = (0..3).map(|i| b[i] * t.h[i]).fold(1e9, f32::min).max(0.0);
            let gr = b[0] * t.grad[0] + b[1] * t.grad[1] + b[2] * t.grad[2];
            let mut col = t.col * (0.55 + 0.80 * gr + 0.35 * (1.0 - smooth(0.05, 0.30, b[2])));
            let ph = (gr * 1.6 + t.seed) * 6.283;
            col = col * (v3(1.0, 1.0, 1.0) + v3(ph.cos(), (ph + 2.09).cos(), (ph + 4.19).cos()) * (0.22 * iri));
            let s = (b[0] * 1.3 - b[1] + t.seed * 3.0) * 2.3;
            let streak = smooth(0.93, 0.98, 1.0 - (s.fract() - 0.5).abs() * 0.5) * smooth(0.55, 0.7, noise(q.p * 4.0));
            // a broken refraction line inside the larger facets
            let big = t.h[0].max(t.h[1]).max(t.h[2]).min(90.0);
            let w = b[0] * (0.4 + t.grad[0]) - b[1] * (0.3 + t.grad[1]) + b[2] * (t.grad[2] - 0.5);
            let inner = if t.edge > 0.6 { (1.0 - smooth(0.6, 1.6, w.abs() * big)) * smooth(0.38, 0.52, noise(q.p * 5.0)) * smooth(1.5, 4.0, e) } else { 0.0 };
            col = col.lerp(rim_col, sat(inner * 0.7 + streak * 0.16));
            let line = (1.0 - smooth(0.4, 1.4, e)) * t.edge * (0.35 + 0.65 * (t.seed * 7.31).fract());
            let glow = if t.seed < 0.16 { (-e / 4.0).exp() * t.edge * 0.3 } else { 0.0 };
            let bg = q.scene((t.grad[0] - 0.5) * 44.0, (t.grad[1] - 0.5) * 44.0);
            let a = t.alpha;
            let bent = sat(a * 1.6) * 0.42;
            let pale = t.col.lerp(rim_col, 0.65) * 1.3;
            let rgb = (col * a + bg * ((1.0 - a) * bent) + pale * (line * 0.95 + glow)) * gain;
            [rgb.x, rgb.y, rgb.z, sat(a + (1.0 - a) * bent + line * 0.4)]
        });
    }
}
