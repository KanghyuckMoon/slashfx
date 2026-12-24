//! Fixed preview stage: camera, dark grid floor, two capsules, triangle rasteriser, bloom and tone curve.
use crate::math::*;
use rayon::prelude::*;
/// Perspective pinhole camera with a 30 degree vertical field of view.
#[derive(Clone, Copy)]
pub struct Camera {
    /// Eye position.
    pub eye: V3, r: V3, u: V3, f: V3,
    /// Pixels per metre at one metre from the eye, and the pixel the view axis goes through.
    scale: f32, cx: f32, cy: f32,
    /// Picture width in pixels.
    pub w: usize,
    /// Picture height in pixels.
    pub h: usize }
/// Pixels per metre at one metre in a 720 line picture: line widths and refraction are written for that size.
const SCALE_720: f32 = 360.0 * 3.732_051;
impl Camera {
    /// Camera at `eye` looking at `at`.
    pub fn new(w: usize, h: usize, eye: V3, at: V3) -> Camera {
        let f = (at - eye).norm(); let r = f.cross(UP).norm(); let u = r.cross(f);
        Camera { eye, r, u, f, scale: h as f32 * 0.5 / (15.0f32.to_radians()).tan(), cx: w as f32 * 0.5, cy: h as f32 * 0.5, w, h }
    }
    /// The same view through another picture: `w` by `h` pixels whose top left corner lies at (x, y) of this one, after
    /// this one has been enlarged `k` times. The window may reach past the edges.
    pub fn window(&self, k: f32, x: f32, y: f32, w: usize, h: usize) -> Camera {
        Camera { scale: self.scale * k, cx: self.cx * k - x, cy: self.cy * k - y, w, h, ..*self }
    }
    /// Size of this picture's detail relative to a 720 line picture.
    pub fn zoom(&self) -> f32 { self.scale / SCALE_720 }
    /// Pixels that one metre covers at view depth `z`.
    pub fn pixels(&self, z: f32) -> f32 { self.scale / z }
    /// Pixel x, pixel y, view depth in metres.
    pub fn project(&self, p: V3) -> (f32, f32, f32) {
        let d = p - self.eye; let z = d.dot(self.f); let s = self.pixels(z);
        (self.cx + d.dot(self.r) * s, self.cy - d.dot(self.u) * s, z)
    }
    /// Unit view ray through pixel (px, py).
    pub fn ray(&self, px: f32, py: f32) -> V3 {
        let s = 1.0 / self.scale;
        (self.f + self.r * ((px - self.cx) * s) + self.u * ((self.cy - py) * s)).norm()
    }
    /// World size of one pixel of a 720 line picture at `p`.
    pub fn px(&self, p: V3) -> f32 { (p - self.eye).dot(self.f).max(0.1) / SCALE_720 }
    /// Camera right axis.
    pub fn right(&self) -> V3 { self.r }
    /// Camera up axis.
    pub fn up(&self) -> V3 { self.u }
    /// Viewing direction.
    pub fn forward(&self) -> V3 { self.f }
}
/// Mesh vertex.
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    /// Position.
    pub p: V3,
    /// Normal.
    pub n: V3,
    /// Shader coordinates.
    pub uv: [f32; 2],
    /// Shader colour or parameters.
    pub c: [f32; 4] }
impl Vertex {
    /// White vertex with an up normal.
    pub fn new(p: V3, uv: [f32; 2]) -> Self { Vertex { p, n: v3(0.0, 1.0, 0.0), uv, c: [1.0; 4] } } }
/// Indexed triangle list.
#[derive(Clone, Default)]
pub struct Mesh {
    /// Vertices.
    pub v: Vec<Vertex>,
    /// Triangles.
    pub i: Vec<[u32; 3]> }
impl Mesh {
    /// Append a vertex, returning its index.
    pub fn push(&mut self, v: Vertex) -> u32 { self.v.push(v); self.v.len() as u32 - 1 }
    /// Append a triangle.
    pub fn tri(&mut self, a: u32, b: u32, c: u32) { self.i.push([a, b, c]); }
    /// Four corners in ring order.
    pub fn quad(&mut self, q: [Vertex; 4]) { let b = self.v.len() as u32; self.v.extend(q); self.i.push([b, b + 1, b + 2]); self.i.push([b, b + 2, b + 3]); }
    /// Sort triangles far to near (needed for overlapping `Blend::Alpha`).
    pub fn sort_back_to_front(&mut self, cam: &Camera) {
        let z: Vec<f32> = self.v.par_iter().map(|v| cam.project(v.p).2).collect();
        let mut keyed: Vec<(f32, [u32; 3])> = self.i.par_iter().map(|t| (t.iter().map(|&i| z[i as usize]).sum(), *t)).collect();
        keyed.par_sort_by(|a, b| b.0.total_cmp(&a.0));
        self.i = keyed.into_iter().map(|k| k.1).collect();
    }
}
/// Interpolated pixel handed to a shader.
pub struct Frag<'a> {
    /// World position.
    pub p: V3,
    /// Normal.
    pub n: V3,
    /// Shader coordinates.
    pub uv: [f32; 2],
    /// Vertex colour.
    pub c: [f32; 4],
    /// Unit direction from the camera to the pixel.
    pub view: V3,
    /// Metres between this surface and the opaque scene behind it (for soft edges).
    pub behind: f32,
    /// Pixel x.
    pub px: f32,
    /// Pixel y.
    pub py: f32,
    /// True for front faces.
    pub front: bool, scene: &'a Frame }
impl Frag<'_> {
    /// Linear colour behind the effect as it was when this draw started, offset in 1280x720-screen pixels (refraction).
    pub fn scene(&self, dx: f32, dy: f32) -> V3 { let s = self.scene.cam.zoom(); let x = (self.px + dx * s).clamp(0.0, self.scene.w as f32 - 1.0) as usize; let y = (self.py + dy * s).clamp(0.0, self.scene.h as f32 - 1.0) as usize; self.scene.grab[y * self.scene.w + x] }
}
/// How a shader result combines with the picture.
#[derive(Clone, Copy, PartialEq)]
pub enum Blend {
    /// Shader rgb is added; alpha ignored.
    Add,
    /// out = rgb * a + dst * (1 - a).
    Alpha,
    /// out = rgb + dst * (1 - a).
    Premul,
}
/// Point light cast by the effect on the stage.
pub struct Light {
    /// Position.
    pub p: V3,
    /// Linear colour and power.
    pub color: V3,
    /// Range in metres.
    pub radius: f32 }
#[derive(Clone, Copy)]
struct Surf { p: V3, n: V3, alb: V3, kind: u8 }
/// Picture being rendered: stage first, effect on top.
pub struct Frame {
    /// Camera used.
    pub cam: Camera, w: usize, h: usize, col: Vec<V3>, z: Vec<f32>, surf: Vec<Surf>, pub(crate) grab: Vec<V3>,
    /// Bloom amount and the linear value above which light spreads.
    pub bloom: f32,
    /// Linear value above which light spreads.
    pub bloom_threshold: f32,
    /// False for a flipbook: no stage, so nothing is darkened and nothing is marked.
    pub(crate) actors: bool,
    /// Draw what lies flat on the floor: light pools, swirls, burnt ground.
    pub(crate) ground: bool }
// Ray against capsule after Inigo Quilez (MIT licence): https://iquilezles.org/articles/intersectors/
fn capsule(o: V3, d: V3, a: V3, b: V3, r: f32) -> Option<f32> {
    let ba = b - a; let oa = o - a; let (baba, bard, baoa, rdoa, oaoa) = (ba.dot(ba), ba.dot(d), ba.dot(oa), d.dot(oa), oa.dot(oa));
    let qa = baba - bard * bard; let qb = baba * rdoa - baoa * bard; let qc = baba * oaoa - baoa * baoa - r * r * baba; let h = qb * qb - qa * qc;
    if h < 0.0 { return None; }
    let t = (-qb - h.sqrt()) / qa; let y = baoa + t * bard;
    if y > 0.0 && y < baba { return (t > 0.0).then_some(t); }
    let oc = if y <= 0.0 { oa } else { o - b }; let b2 = d.dot(oc); let c = oc.dot(oc) - r * r; let h = b2 * b2 - c;
    if h > 0.0 { let t = -b2 - h.sqrt(); (t > 0.0).then_some(t) } else { None }
}
const R: f32 = 0.42;
fn caps(player: V3, target: V3) -> [(V3, V3, V3); 2] { [
    (player + v3(0.0, R, 0.0), player + v3(0.10, 1.35, -0.06), v3(0.20, 0.20, 0.21)),
    (target + v3(0.0, R, 0.0), target + v3(0.0, 1.35, 0.0), v3(0.62, 0.61, 0.59))] }
fn cap_n(p: V3, a: V3, b: V3) -> V3 { let ba = b - a; let t = sat((p - a).dot(ba) / ba.dot(ba)); (p - a - ba * t).norm() }
impl Frame {
    /// Render the bare stage with the player and target capsules.
    pub fn new(cam: Camera, player: V3, target: V3) -> Frame {
        let (w, h) = (cam.w, cam.h); let sun = v3(0.45, 0.8, 0.4).norm(); let cs = caps(player, target);
        let px: Vec<(V3, f32, Surf)> = (0..w * h).into_par_iter().map(|i| {
            let d = cam.ray((i % w) as f32 + 0.5, (i / w) as f32 + 0.5); let o = cam.eye;
            let mut best = (1e9f32, 9usize);
            for (k, c) in cs.iter().enumerate() { if let Some(t) = capsule(o, d, c.0, c.1, R) { if t < best.0 { best = (t, k); } } }
            let tf = if d.y < 0.0 { -o.y / d.y } else { 1e9 };
            let (t, kind) = if tf < best.0 { (tf, 2) } else { (best.0, best.1) };
            let p = o + d * t.min(400.0); let z = t * d.dot(cam.f);
            let lit = |p: V3, n: V3| if n.dot(sun) <= 0.0 || cs.iter().any(|c| capsule(p + n * 0.01, sun, c.0, c.1, R).is_some()) { 0.0 } else { n.dot(sun) };
            let (n, alb) = if kind == 2 {
                let g = |v: f32, s: f32| { let q = (v / s - (v / s).round()).abs() * s; q };
                let line = (1.0 - smooth(0.004, 0.018, g(p.x, 3.0).min(g(p.z, 3.0)))) * 0.045;
                let (cx, cz) = (g(p.x + 1.5, 3.0), g(p.z + 1.5, 3.0));
                let cross = if (cx < 0.012 && cz < 0.10) || (cz < 0.012 && cx < 0.10) { 0.09 } else { 0.0 };
                (v3(0.0, 1.0, 0.0), v3(0.040, 0.046, 0.058) + v3(0.8, 0.9, 1.0) * (line + cross))
            } else { (cap_n(p, cs[kind].0, cs[kind].1), cs[kind].2) };
            // soft contact shade under the capsules
            let ao = if kind == 2 { cs.iter().map(|c| { let q = p - c.0; let r2 = q.x * q.x + q.z * q.z; 1.0 - 0.65 * (-r2 / 0.32).exp() }).product::<f32>() } else { 0.6 + 0.4 * n.y.max(0.0) };
            let key = lit(p, n); let sky = v3(0.55, 0.62, 0.75) * (0.55 + 0.45 * n.y);
            let mut c = alb * (v3(1.0, 0.97, 0.92) * (key * 0.95) + sky * (0.5 * ao));
            if kind != 2 { let rim = (1.0 + d.dot(n)).max(0.0).powi(3); c += v3(0.6, 0.65, 0.75) * (rim * 0.12); let hv = (sun - d).norm(); c += v3(1.0, 1.0, 1.0) * (n.dot(hv).max(0.0).powi(40) * 0.10 * (key > 0.0) as u8 as f32); }
            let fog = 1.0 - (-((z - 9.0).max(0.0) / 14.0)).exp(); c = c.lerp(v3(0.010, 0.012, 0.017), sat(fog));
            (c, z, Surf { p, n, alb, kind: kind as u8 })
        }).collect();
        let col: Vec<V3> = px.iter().map(|x| x.0).collect();
        Frame { cam, w, h, grab: col.clone(), col, z: px.iter().map(|x| x.1).collect(), surf: px.iter().map(|x| x.2).collect(), bloom: 0.35, bloom_threshold: 1.0, actors: true, ground: true }
    }
    /// Nothing but an even `grey` over an invisible floor. Two of these with different greys tell how much of what is
    /// behind the effect still shows through it (see [`crate::flipbook`]).
    pub fn empty(cam: Camera, grey: f32) -> Frame {
        let (w, h) = (cam.w, cam.h);
        let z = (0..w * h).map(|i| { let d = cam.ray((i % w) as f32 + 0.5, (i / w) as f32 + 0.5); if d.y < 0.0 { -cam.eye.y / d.y * d.dot(cam.f) } else { 1e9 } }).collect();
        let col = vec![v3(grey, grey, grey); w * h];
        Frame { cam, w, h, grab: col.clone(), col, z, surf: vec![], bloom: 0.35, bloom_threshold: 1.0, actors: false, ground: true }
    }
    /// Light the floor and capsules with point lights of the effect. Call before drawing.
    pub fn light_stage(&mut self, lights: &[Light]) {
        if !self.actors { return; }
        let s = &self.surf;
        self.col.par_iter_mut().enumerate().for_each(|(i, c)| { let q = s[i]; for l in lights { let d = l.p - q.p; let r = d.len(); let nl = if q.kind == 2 { d.y.max(0.0) / r.max(1e-3) } else { (q.n.dot(d) / r.max(1e-3) * 0.8 + 0.2).max(0.0) }; let a = sat(1.0 - (r / l.radius).powi(4)).powi(2) / (r * r + 0.15); *c += q.alb * l.color * (nl * a); } });
    }
    /// Draw a mesh. Depth is tested against the opaque stage only; draws and triangles blend in submission order.
    /// The shader returns linear rgb and alpha; rgb above 1 is fine and feeds the bloom.
    pub fn draw<S: Fn(&Frag) -> [f32; 4] + Sync>(&mut self, m: &Mesh, blend: Blend, shader: S) {
        self.grab_now();
        self.raster(m, blend, &shader)
    }
    /// Remember the picture so far for refraction.
    fn grab_now(&mut self) {
        self.grab.copy_from_slice(&self.col);
    }
    fn raster(&mut self, m: &Mesh, blend: Blend, shader: &(dyn Fn(&Frag) -> [f32; 4] + Sync)) {
        let cam = self.cam; let (w, h) = (self.w, self.h);
        let pr: Vec<(f32, f32, f32)> = m.v.par_iter().map(|v| cam.project(v.p)).collect();
        const BAND: usize = 24; let bands = h.div_ceil(BAND);
        let mut bins: Vec<Vec<u32>> = vec![vec![]; bands];
        for (k, t) in m.i.iter().enumerate() { let y = t.map(|i| pr[i as usize].1); if t.iter().any(|&i| pr[i as usize].2 < 0.1 || !pr[i as usize].0.is_finite()) { continue; }
            let lo = y.iter().cloned().fold(f32::MAX, f32::min); let hi = y.iter().cloned().fold(f32::MIN, f32::max); if hi < 0.0 || lo >= h as f32 { continue; }
            for b in (lo.max(0.0) as usize / BAND)..=((hi as usize).min(h - 1) / BAND) { bins[b].push(k as u32); } }
        let mut col = std::mem::take(&mut self.col); let zb = &self.z;
        let me = &*self;
        col.par_chunks_mut(BAND * w).zip(zb.par_chunks(BAND * w)).enumerate().for_each(|(b, (col, zb))| {
            let y0 = b * BAND; let y1 = (y0 + BAND).min(h);
            for &k in &bins[b] {
                let t = m.i[k as usize]; let (a, bb, c) = (pr[t[0] as usize], pr[t[1] as usize], pr[t[2] as usize]);
                let area = (bb.0 - a.0) * (c.1 - a.1) - (bb.1 - a.1) * (c.0 - a.0); if area.abs() < 1e-6 { continue; }
                let (va, vb, vc) = (&m.v[t[0] as usize], &m.v[t[1] as usize], &m.v[t[2] as usize]);
                let xl = a.0.min(bb.0).min(c.0).max(0.0) as usize; let xh = (a.0.max(bb.0).max(c.0).max(-1.0).ceil().max(0.0) as usize).min(w);
                let yl = (a.1.min(bb.1).min(c.1).max(0.0) as usize).max(y0); let yh = (a.1.max(bb.1).max(c.1).max(0.0).ceil() as usize).min(y1);
                // top-left rule so shared edges are drawn exactly once
                let inc = |p: (f32, f32, f32), q: (f32, f32, f32)| { let (dx, dy) = if area > 0.0 { (q.0 - p.0, q.1 - p.1) } else { (p.0 - q.0, p.1 - q.1) }; dy < 0.0 || (dy == 0.0 && dx > 0.0) };
                let (i0, i1, i2) = (inc(bb, c), inc(c, a), inc(a, bb));
                for y in yl..yh { for x in xl..xh {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let e = |p: (f32, f32, f32), q: (f32, f32, f32)| ((q.0 - p.0) * (py - p.1) - (q.1 - p.1) * (px - p.0)) / area;
                    let (w0, w1, w2) = (e(bb, c), e(c, a), e(a, bb));
                    if !((w0 > 0.0 || (w0 == 0.0 && i0)) && (w1 > 0.0 || (w1 == 0.0 && i1)) && (w2 > 0.0 || (w2 == 0.0 && i2))) { continue; }
                    let (q0, q1, q2) = (w0 / a.2, w1 / bb.2, w2 / c.2); let z = 1.0 / (q0 + q1 + q2); let k = (y - y0) * w + x;
                    if z >= zb[k] { continue; }
                    let (q0, q1, q2) = (q0 * z, q1 * z, q2 * z); let p = va.p * q0 + vb.p * q1 + vc.p * q2;
                    let f = Frag { p, n: (va.n * q0 + vb.n * q1 + vc.n * q2).norm(), uv: std::array::from_fn(|i| va.uv[i] * q0 + vb.uv[i] * q1 + vc.uv[i] * q2), c: std::array::from_fn(|i| va.c[i] * q0 + vb.c[i] * q1 + vc.c[i] * q2), view: (p - cam.eye).norm(), behind: zb[k] - z, px, py, front: area > 0.0, scene: me };
                    let s = shader(&f); let rgb = v3(s[0], s[1], s[2]); if !(rgb.x + rgb.y + rgb.z + s[3]).is_finite() { continue; } let al = sat(s[3]);
                    col[k] = match blend { Blend::Add => col[k] + rgb, Blend::Alpha => rgb * al + col[k] * (1.0 - al), Blend::Premul => rgb + col[k] * (1.0 - al) };
                } }
            }
        });
        self.col = col;
    }
    /// View depth of the opaque stage, metres.
    pub(crate) fn depth(&self) -> &[f32] { &self.z }
    /// Linear colour of the picture so far at pixel (x, y), clamped to the picture.
    pub(crate) fn behind(&self, x: f32, y: f32) -> V3 { let q = |v: f32, n: usize| v.clamp(0.0, n as f32 - 1.0) as usize; self.col[q(y, self.h) * self.w + q(x, self.w)] }
    /// Put a picture-sized layer of (colour, coverage) over the picture.
    pub(crate) fn over(&mut self, layer: &[Option<(V3, f32)>]) { for (c, l) in self.col.iter_mut().zip(layer) { if let Some((q, a)) = l { *c = c.lerp(*q, *a); } } }
    /// Which downsampled pixels show actor `k` (0 player, 1 target) of the bare stage.
    pub fn actor_mask(&self, k: u8, ow: usize, oh: usize) -> Vec<bool> { let s = self.w / ow; (0..ow * oh).map(|i| self.surf[(i / ow) * s * self.w + (i % ow) * s].kind == k).collect() }
    /// Linear picture before bloom and tone curve, averaged down to `ow` by `oh`.
    pub(crate) fn plain(&self, ow: usize, oh: usize) -> Vec<V3> {
        let ss = self.w / ow;
        (0..ow * oh).into_par_iter().map(|i| { let (x, y) = (i % ow * ss, i / ow * ss); let mut s = V3::default(); for b in 0..ss { for a in 0..ss { s += self.col[(y + b) * self.w + x + a]; } } s / (ss * ss) as f32 }).collect()
    }
    /// Bloom, tone curve and downsample to `ow` by `oh`. Returns 8-bit sRGB.
    pub fn finish(self, ow: usize, oh: usize) -> Vec<u8> { self.develop(ow, oh, 6).iter().flat_map(|c| [c.x, c.y, c.z].map(encode)).collect() }
    /// Bloom over `levels` halvings and tone curve; linear colour within 0..1.
    pub(crate) fn develop(self, ow: usize, oh: usize, levels: usize) -> Vec<V3> {
        let ss = self.w / ow; let n = (ss * ss) as f32;
        let mut img: Vec<V3> = (0..ow * oh).into_par_iter().map(|i| { let (x, y) = (i % ow, i / ow); let mut s = V3::default(); for a in 0..ss { for b in 0..ss { let c = self.col[(y * ss + a) * self.w + x * ss + b]; let m = c.x.max(c.y).max(c.z).max(0.0); s += c / (1.0 + m * 0.25); } } let s = s / n; let m = s.x.max(s.y).max(s.z); s / (1.0 - m * 0.25).max(0.02) }).collect();
        let th = self.bloom_threshold;
        let mut lvl: Vec<(usize, usize, Vec<V3>)> = vec![]; let (mut w, mut h) = (ow, oh);
        let mut cur: Vec<V3> = img.iter().map(|c| { let m = c.x.max(c.y).max(c.z); let k = ((m - th).max(0.0) / m.max(1e-4)).min(1.0); let c = *c * k; let m2 = m * k; c / (1.0 + m2 / 12.0) }).collect();
        for _ in 0..levels { let (nw, nh) = (w.div_ceil(2), h.div_ceil(2)); let src = &cur; let nx: Vec<V3> = (0..nw * nh).into_par_iter().map(|i| { let (x, y) = ((i % nw) as i32 * 2, (i / nw) as i32 * 2); let mut s = V3::default(); for (dy, wy) in [(-1, 1.0), (0, 3.0), (1, 3.0), (2, 1.0)] { for (dx, wx) in [(-1, 1.0), (0, 3.0), (1, 3.0), (2, 1.0)] { let (a, b) = ((x + dx).clamp(0, w as i32 - 1) as usize, (y + dy).clamp(0, h as i32 - 1) as usize); s += src[b * w + a] * (wx * wy / 64.0); } } s }).collect(); lvl.push((nw, nh, nx.clone())); cur = nx; w = nw; h = nh; }
        // progressive upsample keeps the glow round
        let up = |s: &(usize, usize, Vec<V3>), w: usize, h: usize| -> Vec<V3> { (0..w * h).into_par_iter().map(|i| { let (x, y) = (((i % w) as f32 + 0.5) * s.0 as f32 / w as f32 - 0.5, ((i / w) as f32 + 0.5) * s.1 as f32 / h as f32 - 0.5); let (fx, fy) = (x - x.floor(), y - y.floor()); let g = |a: i32, b: i32| s.2[b.clamp(0, s.1 as i32 - 1) as usize * s.0 + a.clamp(0, s.0 as i32 - 1) as usize]; let (a, b) = (x.floor() as i32, y.floor() as i32); g(a, b).lerp(g(a + 1, b), fx).lerp(g(a, b + 1).lerp(g(a + 1, b + 1), fx), fy) }).collect() };
        let mut acc = lvl.pop().unwrap();
        while let Some(mut l) = lvl.pop() { let u = up(&acc, l.0, l.1); for (a, b) in l.2.iter_mut().zip(u) { *a = *a + b * 0.85; } acc = l; }
        let g = up(&acc, ow, oh); let k = self.bloom;
        for (c, b) in img.iter_mut().zip(g) { *c += b * k; }
        img.par_iter().map(|c| tone(*c)).collect()
    }
}
/// Filmic shoulder that keeps hue until the core burns to white.
fn tone(c: V3) -> V3 {
    let m = c.x.max(c.y).max(c.z).max(1e-6); let k = if m < 0.6 { m } else { 0.6 + 0.4 * (1.0 - (-(m - 0.6) / 0.9).exp()) };
    let c1 = c * (k / m); let w = sat((m - 1.2) / 7.0).powf(0.7); let c2 = c1.lerp(v3(k, k, k), w);
    v3(sat(c2.x), sat(c2.y), sat(c2.z))
}
/// Linear 0..1 to 8-bit sRGB.
pub(crate) fn encode(v: f32) -> u8 { let v = sat(v); let s = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }; (s * 255.0 + 0.5) as u8 }
