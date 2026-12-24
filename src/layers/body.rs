//! Main body along the path. One of these dominates; an element may mix them.
use super::{mesh::*, Ctx};
use crate::{math::*, path::TAU_SWING, stage::*};

/// Outer radius of the stroke in blade lengths: just past the tip.
pub const R_OUT: f32 = 1.13;
/// Widest part of the stroke in blade lengths.
pub const WIDTH: f32 = 0.95;

/// Push a colour away from grey: translucent faces wash out otherwise.
pub fn vivid(c: V3, k: f32) -> V3 {
    let l = (c.x + c.y + c.z) / 3.0;
    let q = v3(l, l, l).lerp(c, k);
    v3(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0))
}

/// Faceted solid ribbon: jittered triangles, neighbours about 2:1 in brightness, shattering tail first.
pub fn facets(c: &Ctx, cam: &Camera, fc: &mut Facets) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.facets);
    if amt <= 0.02 { return; }
    let u1 = sw.head(t);
    const NU: usize = 22;
    const NV: usize = 3;
    let node = |i: usize, j: usize| -> (f32, f32) {
        let s = (i * 31 + j * 977) as u32;
        let ju = if i == 0 || i == NU { 0.0 } else { (hash(s) - 0.5) * 1.3 + (j as f32 - 1.5) * 0.55 };
        let jv = if j == 0 { (hash(s ^ 5) - 0.5) * 0.12 } else if j == NV { (hash(s ^ 5) - 0.5) * 0.35 } else { (hash(s ^ 5) - 0.5) * 0.6 };
        (sat((i as f32 + ju) / NU as f32), (j as f32 + jv) / NV as f32)
    };
    for i in 0..NU { for j in 0..NV {
        let q = [node(i, j), node(i + 1, j), node(i + 1, j + 1), node(i, j + 1)];
        let tris = if hash((i * 7 + j * 131) as u32) > 0.5 { [[0, 1, 2], [0, 2, 3]] } else { [[0, 1, 3], [1, 2, 3]] };
        for (k, tr) in tris.iter().enumerate() {
            let seed = (i * 1000 + j * 10 + k) as u32 + 5;
            let uv = tr.map(|x| q[x]);
            let um = (uv[0].0 + uv[1].0 + uv[2].0) / 3.0;
            if uv.iter().map(|x| x.0).fold(1.0, f32::min) >= u1 { continue; }
            let mut p = uv.map(|(u, v)| {
                let u = u.min(u1);
                let head = smooth(0.0, 0.07, u1 - u) * 0.85 + 0.15 * sat((u1 - u) * 40.0);
                let head = mix(head, 1.0, smooth(TAU_SWING, 0.45, t));
                let w = c.profile(u) * WIDTH * head;
                sw.at(u, R_OUT - v * w, 0.06 * (v * 9.0 + u * 23.0).sin() * sat(w))
            });
            let age = t - c.death(um, hash(seed ^ 9));
            if age > 0.0 {
                let shrink = 1.0 - smooth(0.02, 0.26, age);
                if shrink <= 0.01 || (hash(seed ^ 71) < 0.45 && age > 0.03) { continue; }
                let mid = (p[0] + p[1] + p[2]) / 3.0;
                let v0 = (sw.dir(um) * (0.3 + hash(seed ^ 3)) + sw.normal(um) * (hash(seed ^ 4) - 0.35) + sw.tangent(um, 0.9) * 0.5) * (1.3 * c.el.look.spread);
                let off = c.fly(mid, v0, age, seed).0 - mid;
                let axis = v3(hash(seed ^ 6) - 0.5, hash(seed ^ 7) - 0.5, hash(seed ^ 8) - 0.5).norm();
                p = p.map(|x| mid + (x - mid).rotate(axis, age * 9.0) * shrink + off);
            }
            let kind = hash(seed ^ 13);
            // checker tone: neighbours differ about 2:1
            let tone = if (i + j + k) % 2 == 0 { 1.0 + 0.25 * kind } else { 0.45 + 0.2 * kind };
            let shift = if hash(seed ^ 41) < 0.16 { (hash(seed ^ 42) - 0.5) * 0.4 } else { 0.0 };
            let mut col = vivid(c.el.pal.at(um + shift), 1.35) * tone;
            // deep facets in patches, so the bright ones have something to stand on
            if kind < 0.24 { col = c.el.pal.dark.lerp(col, 0.16); }
            // the freshest glass just behind the blade is lighter
            col = col.lerp(c.el.pal.core, (1.0 - smooth(0.0, 0.10, t - sw.pass(um))) * 0.2);
            let alpha = (0.50 + 0.32 * hash(seed ^ 14) + 0.1 * smooth(0.6, 0.9, um) + if kind < 0.24 { 0.30 } else { 0.0 }) * smooth(0.0, 0.08, um) * (1.0 - 0.45 * smooth(0.30, 0.6, t)) * amt * c.el.look.opacity;
            let quiet = if um > 0.26 && um < 0.66 { 0.45 } else { 1.0 };
            fc.add(cam, p, col, alpha.min(0.84), (0.4 + 0.5 * hash(seed ^ 15)) * quiet, seed);
        }
    } }
}

/// A pouring body trails strands behind its tail: they start at this share of the way the tail has run.
const FRAY: f32 = 0.60;
/// Path fraction where a liquid crest leaves the path.
const CURL_AT: f32 = 0.86;

/// Point of the liquid sheet: `v` 0 inner edge to 1 outer edge.
pub fn sheet_point(c: &Ctx, u1: f32, u: f32, v: f32) -> V3 {
    let (sw, t) = (c.sw, c.t);
    let (falls, u0) = (c.falls(), c.drained() * FRAY);
    let q = sat((u - u0) / (u1 - u0).max(1e-3));
    let fromhead = (u1 - u).max(0.0);
    // coming down, the outer edge leads and the inner edge trails, so the front is a point and not a cut end
    let u = u - falls * 0.16 * (1.0 - v).powf(1.4) * q * smooth(0.0, 0.2, u1) * (1.0 - smooth(0.24, 0.36, t));
    let d = c.decay(u);
    // pointed tail, blunt round head
    // a rolling crest keeps its width almost to the end
    let round = (1.0 - (1.0 - sat(fromhead / mix(0.22, 0.08, c.el.look.crest * sw.level))).powi(2)).sqrt();
    let w = smooth(0.0, 0.50, q) * (0.04 + 0.96 * round) * (0.70 + 0.7 * c.profile(u)) * c.slender(u1);
    let g = u * c.grain();
    // viscous matter (turbulent and blunt) bulges into lobes
    let goo = sat(c.el.traits.turbulence) * (1.0 - sat(c.el.traits.sharpness)) * q;
    let pull = smooth(0.68, 1.02, u);
    let (r0, r1) = (0.12, R_OUT + 0.06);
    let mid = mix(r0, r1, 0.66);
    let wob = noise(v3(g * 7.0 - t * 3.0, v * 2.0, 41.0)) - 0.5;
    let mut r = mid + (mix(r0, r1, v) - mid) * w * (1.0 - 0.45 * d);
    r += wob * (0.10 + 0.2 * c.el.look.curl) * (0.3 + v) + d * 0.3 - pull * pull * 0.45;
    r += 0.22 * goo * smooth(0.5, 1.0, v) * (g * 27.0 - t * 7.0).sin().max(-0.3) - 0.10 * goo * (g * 11.0 + t * 5.0).sin() * (1.0 - v);
    let crest = 0.70 + 0.55 * smooth(0.55, 0.90, u) + 0.16 * (g * 17.0 - t * 9.0).sin();
    let mut h = 0.34 * crest * v.powf(1.8) * w * (1.0 - 0.4 * pull);
    h += 0.045 * (g * 34.0 - t * 22.0 + v * 7.0).sin() * v * w + wob * 0.12;
    let mut base = sw.at(if sw.level > 0.5 { u.min(1.0) } else { u }, r, h - d * d * 0.5 * c.el.look.gravity.signum() * sat(c.el.look.gravity.abs()));
    if falls > 0.0 {
        // it sags under its own weight, and its foot goes straight down into the floor under the hit
        let age = (t - sw.pass(u.min(1.0)) - 0.06).max(0.0);
        base.y -= falls * 0.5 * c.el.look.gravity * 1.6 * age * age * sw.len;
        let foot = v3(sw.hit_point.x, 0.0, sw.hit_point.z) + (sw.dir(sw.spec.hit) * ((v - 0.5) * 0.5 * sw.len));
        let k = falls * smooth(sw.spec.hit, 1.15, u) * smooth(0.22, 0.40, t);
        base = base.lerp(v3(foot.x, base.y * (1.0 - 0.8 * k), foot.z), k * 0.85);
        base.y = base.y.max(0.03);
    }
    // the crest rolls over: the head leaves the path, climbs, turns in and down, leaving a hollow under it
    let crest = c.el.look.crest * sw.level;
    let k = sat((u - CURL_AT) / 0.28);
    if k <= 0.0 || crest <= 0.02 { return base; }
    let rm = 0.80;
    // the roll still travels forward a little, so it joins the sheet without folding back
    let ua = CURL_AT + 0.10 * k;
    let anchor = sw.at(ua, rm, h);
    let to = sw.centre - anchor;
    // the roll is turned into the screen plane so the hollow always reads
    let inward = match sw.eye { Some(eye) => { let right = (anchor - eye).cross(UP).norm(); if right.dot(to) < 0.0 { -right } else { right } } None => v3(to.x, 0.0, to.z).norm() };
    let th = k * 4.6;
    let rad = 0.56 * sw.len * crest;
    let lift = smooth(0.0, 0.25, k);
    let out = sw.dir(ua).lerp(UP * th.sin() - inward * th.cos(), lift).norm();
    let roll = anchor + UP * (rad * th.sin() * if th > 3.14 { 1.3 } else { 0.75 }) + inward * (rad * (1.0 - th.cos()));
    let mut p = roll + out * ((r - rm) * sw.len * (1.0 - 0.45 * k));
    p.y = p.y.max(0.04);
    base.lerp(p, smooth(0.0, 0.12, k))
}

/// Mesh of the liquid sheet. uv = (path fraction, inner to outer edge), c = (decay, distance from the head, share of the length, 1).
pub fn sheet_mesh(c: &Ctx) -> Option<Mesh> {
    let (sw, t) = (c.sw, c.t);
    if c.el.look.sheet <= 0.02 { return None; }
    let cr = c.el.look.crest * sw.level;
    let u1 = (sw.head(t) + 0.14 * smooth(0.11, 0.29, t) * cr).min(1.0 + (CURL_AT + 0.28 - 1.0) * cr) + c.runout();
    let u0 = c.drained() * FRAY;
    if u1 < u0 + 0.02 { return None; }
    let (nu, nv) = (((u1 * 220.0) as usize).max(8), 16usize);
    let mut m = Mesh::default();
    for i in 0..=nu { for j in 0..=nv {
        let (u, v) = (u0 + (u1 - u0) * i as f32 / nu as f32, j as f32 / nv as f32);
        let mut vx = Vertex::new(sheet_point(c, u1, u, v), [u, v]);
        vx.c = [c.decay(u), u1 - u, sat((u - u0) / (u1 - u0)), 1.0];
        let du = sheet_point(c, u1, u + 0.004, v) - sheet_point(c, u1, u - 0.004, v);
        let dv = sheet_point(c, u1, u, (v + 0.03).min(1.0)) - sheet_point(c, u1, u, (v - 0.03).max(0.0));
        vx.n = du.cross(dv).norm();
        m.push(vx);
    } }
    for i in 0..nu { for j in 0..nv {
        let a = (i * (nv + 1) + j) as u32;
        let b = a + nv as u32 + 1;
        m.tri(a, b, a + 1);
        m.tri(a + 1, b, b + 1);
    } }
    Some(m)
}

/// Streaks and outline of the sheet at one point, shared by the paint and by the wet light over it.
pub struct Flow {
    /// Sideways wander of the streaks, -0.5..0.5.
    pub warp: f32,
    /// Wandered position across the sheet.
    pub vv: f32,
    /// Broad streaks.
    pub a: f32,
    /// Narrow streaks.
    pub b: f32,
    /// Finest streaks.
    pub hair: f32,
    /// 0 open air, 1 liquid.
    pub cover: f32,
    /// Strength of the bright rim round a tear.
    pub torn: f32,
}
/// [`Flow`] at `uv` with the mesh's (decay, distance from the head, share of the length).
pub fn flow(c: &Ctx, uv: [f32; 2], [d, fromhead, rel]: [f32; 3]) -> Flow {
    let (t, tr, falls, claws) = (c.t, c.el.traits, c.falls(), c.el.look.claws);
    let (u, v, g) = (uv[0], uv[1], uv[0] * c.grain());
    let (soft, turb) = (1.0 - sat(tr.sharpness), sat(tr.turbulence));
    // the heavy front of a wave falls apart first, or it is left hanging as a plate
    let fore = claws * smooth(0.66, 0.92, u);
    let d = sat(d * (1.0 + 0.9 * fore) + claws * (1.0 - c.sw.level) * smooth(0.80, 1.0, u) * smooth(0.62, 0.90, t));
    // the tail of a pouring body frays into strands instead of ending in a clean cut
    let d = d.max(falls * smooth(0.55, 0.05, rel) * smooth(0.36, 0.56, t) * 0.62).max(falls * smooth(0.60, 0.80, t) * 0.46);
    let warp = noise(v3(g * 9.0 - t * 4.0, v * 3.0, 44.0)) - 0.5;
    let vv = v + warp * (0.14 + 0.2 * turb);
    // long streaks: low frequency along the flow, high across it
    let a = noise(v3(g * 7.0 - t * 9.0, vv * 17.0, 41.0));
    let b = noise(v3(g * 13.0 - t * 14.0, vv * 46.0, 52.0));
    let hair = noise(v3(g * 17.0 - t * 15.0, vv * 95.0, 72.0));
    // ragged edges, pointed tail; heavy matter keeps a crisp edge
    let crisp = 1.0 - 0.6 * claws;
    let rag = 0.5 + turb;
    let edge = smooth(0.10, 0.10 + (0.025 + soft * 0.05) * crisp, v - fore * 0.42 * (noise(v3(g * 15.0 - t * 4.0, 4.0, 77.0)) - 0.25).max(0.0) - (noise(v3(g * 26.0 - t * 12.0, 1.0, 1.0)) - 0.5) * 0.08 * rag)
        * smooth(0.0, (0.09 + soft * 0.06) * (1.0 - 0.85 * claws), 1.0 - v - ((noise(v3(g * 38.0 - t * 16.0, 2.0, 5.0)) - 0.3) * 0.22 + (noise(v3(g * 11.0 - t * 5.0, 3.0, 8.0)) - 0.5) * 0.2) * rag);
    let tail = smooth(-0.02, 0.02, rel * mix(2.6, 7.0, falls) - noise(v3(v * 9.0, u * 2.0, 45.0))) * smooth(0.0, 0.008, fromhead - (noise(v3(v * 15.0, 41.0, t * 6.0)) - 0.3) * 0.05);
    // tearing into strands, never a plain fade
    let tear = a * 0.30 + b * 0.52 + noise(v3(g * 8.0 - t * 6.0, vv * 23.0, 98.0)) * 0.18;
    let tear = mix(tear, hair * 0.45 + b * 0.55, 0.7 * fore);
    let hole = if d > 0.0 { smooth(-0.03, 0.02, tear - (0.18 + d * 0.82)) } else { 1.0 };
    let torn = if d > 0.02 { (1.0 - smooth(0.0, 0.07, tear - (0.18 + d * 0.82))) * hole } else { 0.0 };
    // the lip breaks into lace, more and more towards the crest
    let lace = if claws > 0.5 {
        let near = smooth(0.72, 1.06, u);
        let n = noise(v3(g * 11.0 - t * 5.0, v * 9.0, 13.0)) * 0.45 + noise(v3(g * 27.0 - t * 9.0, v * 21.0, 17.0)) * 0.33 + noise(v3(g * 60.0 - t * 12.0, v * 44.0, 19.0)) * 0.22;
        let loss = (0.34 + 0.50 * near) * smooth(0.70 - 0.50 * near, 1.0, v) + 0.62 * smooth(0.16, 0.0, fromhead);
        smooth(-0.015, 0.035, n - 0.16 - loss * 0.75 * (1.0 - 0.6 * falls))
    } else { 1.0 };
    Flow { warp, vv, a, b, hair, cover: edge * tail * hole * lace, torn }
}

/// Streaked liquid sheet: dark inner body, bright outer band, white border line, torn into strands as it dies.
pub fn sheet(c: &Ctx, f: &mut Frame) {
    let (t, amt) = (c.t, c.el.look.sheet);
    let Some(mut m) = sheet_mesh(c) else { return };
    m.sort_back_to_front(&f.cam);
    let pal = &c.el.pal;
    let tr = c.el.traits;
    let (dark, core) = (pal.dark, pal.core);
    let (claws, falls) = (c.el.look.claws, c.falls());
    let glow = sat(tr.glow);
    let dim = sat((0.45 - glow) * 3.0);
    let rim_col = pal.edge;
    let opacity = amt.min(1.0) * c.el.look.opacity;
    let late = 1.0 - smooth(0.82, 1.06, t);
    let grain = c.grain();
    f.draw(&m, Blend::Premul, move |q| {
        let (u, v) = (q.uv[0], q.uv[1]);
        let (d, fromhead, rel) = (q.c[0], q.c[1], q.c[2]);
        let bodyc = pal.at(u);
        let g = u * grain;
        let mid = dark.lerp(bodyc, 0.22);
        let Flow { warp, vv, a, b, hair, cover, torn, .. } = flow(c, q.uv, [d, fromhead, rel]);
        let cn = noise(v3(g * 24.0 - t * 17.0, vv * 9.0, 64.0));
        let line = |x: f32, w: f32| sat(1.0 - (x - 0.5).abs() / w);
        let bright = line(a, 0.07);
        let fine = line(b, 0.09);
        let x = v + warp * 0.10 + 0.035 * (g * 21.0 - t * 12.0).sin();
        let mut col = (dark * 0.7).lerp(mid, smooth(0.14, 0.40, x));
        col = col.lerp(mid.lerp(bodyc, 0.35), smooth(0.45, 0.75, noise(v3(g * 3.0 - t * 5.0, x * 8.0, 91.0))) * 0.8);
        col = col.lerp(bodyc * 0.55, bright * 0.5);
        col = col.lerp(mid.lerp(bodyc, smooth(0.50, 0.78, x + (cn - 0.5) * 0.25)), smooth(0.415, 0.445, x));
        col = col.lerp(mid, smooth(0.50, 0.28, b * 0.6 + a * 0.4) * smooth(0.45, 0.55, x) * (1.0 - smooth(0.74, 0.86, x)));
        col = col.lerp(core, fine * smooth(0.55, 0.85, x) * 0.75 + bright * 0.35 * smooth(0.45, 0.6, x));
        col = col.lerp(core, smooth(0.34, 0.22, hair) * 0.55 * smooth(0.43, 0.47, x));
        col = col.lerp(dark.lerp(mid, 0.5), smooth(0.64, 0.78, hair) * 0.6);
        // inner body keeps its dark value: brightness needs a neighbour to read against
        col = col.lerp(col * 0.55, 1.0 - smooth(0.36, 0.44, x));
        // the dark side keeps its flow lines, or it reads as a flat card
        col = col.lerp(mid.lerp(bodyc, 0.45), (bright * 0.7 + fine * fine * 0.5) * (1.0 - smooth(0.36, 0.44, x)));
        // white border line, pale inner rim, foam at the outer edge
        col = col.lerp(core * 1.1, sat(1.0 - (x - 0.43).abs() / 0.016));
        col = col.lerp(bodyc, sat(1.0 - (v - 0.135).abs() / 0.012));
        col = col.lerp(core, smooth(0.78, 0.92, v + (b - 0.5) * 0.25) * smooth(0.35, 0.65, cn) * 0.7);
        // a navy trough inside the heavy head, under the bright lip, and a pale front edge
        let deep = smooth(0.50, 0.72, u) * sat(1.0 - ((x - 0.30) / 0.17).abs().powi(4)) * (1.0 - bright * 0.6);
        col = col.lerp(dark * 0.9, deep * 0.8 * glow.max(0.3));
        let front = smooth(0.70, 0.80, v + warp * 0.08) * (1.0 - smooth(0.86, 0.90, v + warp * 0.08)) * smooth(0.45, 0.70, u);
        col = col.lerp(bodyc.lerp(core, 0.65), front * 0.65);
        // matter that gives little light would sink into a dark floor: lift its mid tone and rim it, keep the core dark
        if dim > 0.0 {
            let mid_band = smooth(0.46, 0.66, x);
            col = col.lerp(col.lerp(bodyc * 1.25 + rim_col * 0.03, 0.45), dim * mid_band);
            let w = v + warp * 0.06;
            let rim = sat(1.0 - (w - 0.84).abs() / 0.045).max(0.6 * sat(1.0 - (w - 0.15).abs() / 0.022));
            col = col.lerp(rim_col * 1.35, dim * rim);
        }
        // deep water is dark and only the lip is bright: widen the step between them, keep the lines
        let lines = bright.max(fine);
        let deepen = claws * (1.0 - smooth(0.44, 0.74, x + (cn - 0.5) * 0.2)) * (1.0 - 0.8 * lines);
        col = col.lerp(dark * 0.55 + col * 0.35, 0.75 * deepen);
        col = col * (1.0 + claws * 0.30 * smooth(0.70, 0.92, x));
        let mut wet = 0.0;
        if claws > 0.0 {
            // a mass of water is a few broad currents sliding over each other: relief first, then very few lines
            let cur = |v: f32| noise(v3(g * 3.6 - t * 5.0, v * 4.2, 11.0)) * 0.60 + noise(v3(g * 8.0 - t * 9.0, v * 11.0, 23.0)) * 0.40;
            let sway = v + warp * 0.16 + 0.05 * (g * 6.0 - t * 5.0).sin();
            let h = cur(sway);
            // slope across the stroke, lit from the outer side
            let slope = ((cur(sway + 0.03) - h) / 0.03).clamp(-3.0, 3.0);
            let xw = sway + (h - 0.5) * 0.34;
            let teal = bodyc * 0.62;
            let mut w = (dark * 0.40).lerp(dark.lerp(bodyc, 0.12), smooth(0.10, 0.40, xw));
            w = w.lerp(dark.lerp(bodyc, 0.42), smooth(0.40, 0.47, xw));
            w = w.lerp(teal, smooth(0.54, 0.66, xw));
            w = w.lerp(bodyc.lerp(core, 0.22), smooth(0.72, 0.80, xw));
            w = w.lerp(bodyc.lerp(core, 0.60), smooth(0.86, 0.98, xw).max(0.8 * smooth(0.80, 0.93, v)));
            w = w * (1.0 + 0.22 * slope * (1.0 - 0.7 * smooth(0.7, 0.9, v))).clamp(0.40, 1.30);
            // brushed streaks lie only in patches, so smooth water is left between them
            let patch = 0.35 + 0.65 * smooth(0.36, 0.56, noise(v3(g * 3.0 - t * 4.0, sway * 3.5, 37.0)));
            w = w.lerp(w * 0.55 + dark * 0.12, smooth(0.52, 0.66, b) * patch * 0.75);
            w = w.lerp(w * 1.25 + bodyc * 0.18, smooth(0.40, 0.28, b) * patch * 0.8);
            w = w.lerp(core.lerp(bodyc, 0.35), smooth(0.30, 0.20, hair) * patch * smooth(0.42, 0.6, xw) * 0.55);
            // the crease under each current is deep, its shoulder catches the sky
            w = w.lerp(dark * 0.6, smooth(0.9, 2.2, -slope) * 0.55 * (1.0 - smooth(0.78, 0.95, xw)));
            // seams: a handful of lines of very different weight that swell, thin out and break
            for (k, &(at, thick)) in [(0.20f32, 0.005f32), (0.43, 0.008), (0.50, 0.004), (0.63, 0.005), (0.80, 0.008)].iter().enumerate() {
                let kf = k as f32;
                let path = at + 0.10 * (noise(v3(g * 3.1 - t * 3.0, kf * 7.7, 61.0)) - 0.5);
                let swell = smooth(0.30, 0.75, noise(v3(g * 5.0 - t * 6.0, kf * 3.3, 67.0)));
                let d = (sway - path).abs() / (thick * (0.15 + 1.5 * swell));
                w = w.lerp(core.lerp(bodyc, 0.15), smooth(1.0, 0.55, d) * smooth(0.02, 0.25, swell));
            }
            // dry-brush fray only at the thin outer skin
            w = w.lerp(core, smooth(0.70, 0.94, v) * smooth(0.56, 0.32, hair) * 0.85);
            // wet light sits in short broken dashes on the shoulders
            wet = 0.6 * smooth(0.7, 1.6, slope) * smooth(0.62, 0.72, noise(v3(u * 13.0 - t * 9.0, sway * 70.0, 83.0))) * smooth(0.18, 0.4, v);
            // the fine flow lines stay on top of the relief: without them it is glass, alone they are hair
            col = col.lerp(w, 0.68 * claws);
        }
        if claws > 0.5 {
            let near = smooth(0.70, 1.04, u);
            let ridge = |x: f32| 1.0 - (2.0 * x - 1.0).abs();
            let web = ridge(noise(v3(g * 9.0 - t * 5.0, v * 8.0 + warp, 13.5))) * 0.5 + ridge(noise(v3(g * 24.0 - t * 9.0, v * 20.0, 17.5))) * 0.3 + noise(v3(g * 70.0 - t * 12.0, v * 60.0, 19.5)) * 0.2;
            let amount = (1.0 - 0.6 * falls) * (0.30 + 0.5 * near) * smooth(0.55 - 0.35 * near, 0.98, v) + 0.5 * smooth(0.22, 0.0, fromhead);
            col = col.lerp(core * (0.75 + 0.85 * web), 0.92 * smooth(0.86 - 0.60 * amount, 0.98 - 0.45 * amount, web));
        }
        let n = if q.n.dot(q.view) > 0.0 { -q.n } else { q.n };
        let fres = (1.0 + q.view.dot(n)).clamp(0.0, 1.0).powi(3);
        let spec = q.view.reflect(n).dot(v3(0.25, 0.85, 0.45).norm()).max(0.0).powi(30);
        col = col * (0.82 + 0.25 * n.y.abs()) + bodyc * (fres * 0.18) + core * (spec * (0.4 + bright) * (1.0 - 0.85 * claws) * (0.4 + 0.6 * glow));
        // the freshest matter just behind the blade burns brighter
        let hot = (-fromhead.max(0.0) * 9.0).exp() * (1.0 - smooth(0.25, 0.45, t));
        col += bodyc * (hot * (0.35 + bright + fine) * smooth(0.3, 0.8, v) * glow);
        // white-hot leading edge where the blade is
        let lip = (1.0 - smooth(0.0, 0.035, fromhead + (noise(v3(v * 14.0, t * 9.0, 2.0)) - 0.5) * 0.03)) * smooth(0.25, 0.7, v) * (1.0 - smooth(0.20, 0.34, t));
        col = col.lerp(core * 1.6, lip);
        col += core * (torn * 0.6 * (0.3 + 0.7 * glow) + wet * claws * 1.1);
        // one bright place: the front third and the lip; the rest of the stroke sinks and thins out in uneven stretches
        let mut thin = 1.0;
        if claws > 0.5 {
            // a short falling stroke is seen whole and keeps its body
            let lead = mix(smooth(0.62, 0.10, fromhead), 1.0, 0.85 * falls);
            col = col * mix(0.62, 1.12, lead);
            let dens = noise(v3(g * 1.6 - t * 1.5, v * 1.4, 23.0)) * 0.65 + noise(v3(g * 4.5 - t * 3.0, v * 4.0, 29.0)) * 0.35;
            let loose = mix(0.44, 0.05, lead);
            thin = smooth(loose - 0.28, loose + 0.22, dens + 0.12) * mix(0.90, 1.0, lead);
        }
        let al = smooth(0.10, 0.72, 0.97 * cover) * opacity * late * thin;
        let bg = q.scene((a - 0.5) * 28.0, (b - 0.5) * 28.0);
        let rgb = col.lerp(bg + bodyc * 0.1, 0.03 * (1.0 - smooth(0.4, 0.8, v))) * al;
        [rgb.x, rgb.y, rgb.z, al]
    });
}

struct Strand { slope: f32, r: f32, h: f32, amp: f32, freq: f32, ph: f32, w: f32, i: f32, col: usize, white: f32, from: f32, ext: f32, lag: f32 }

/// One hero line, two close companions, one inner second ribbon and thin loose hairs, unevenly spaced.
fn strands() -> Vec<Strand> {
    // (radius, radial slope, core half width in blades, brightness, colour role, white, lift)
    // colour roles: 0 core, 1 edge, 2.. body colours
    let rows: [(f32, f32, f32, f32, usize, f32, f32); 12] = [
        (1.02, 0.02, 0.0110, 1.7, 0, 1.0, 0.05),
        (1.07, 0.035, 0.0032, 1.4, 1, 0.7, 0.06),
        (0.95, -0.02, 0.0036, 1.4, 1, 0.35, 0.045),
        (1.06, -0.22, 0.0024, 0.8, 0, 0.5, 0.09),
        (0.95, 0.30, 0.0022, 0.75, 3, 0.2, 0.01),
        (1.06, 0.62, 0.0016, 0.7, 3, 0.0, 0.10),
        (1.00, -0.55, 0.0016, 0.7, 0, 0.3, 0.075),
        (1.27, -0.10, 0.0014, 0.6, 3, 0.0, 0.125),
        (0.78, 0.50, 0.0060, 1.6, 2, 0.6, 0.025),
        (0.73, 0.45, 0.0022, 0.8, 2, 0.1, 0.06),
        (0.82, 0.55, 0.0018, 0.7, 0, 0.3, 0.03),
        (1.38, -0.30, 0.0012, 0.55, 2, 0.0, 0.06),
    ];
    rows.iter().enumerate().map(|(k, &(r, slope, w, i, col, white, h))| {
        let q = |j: u32| hash(k as u32 * 17 + j + 3);
        let hero = k < 3 || k == 8;
        Strand {
            r, h, slope, col, white, i, w,
            amp: if hero { 0.014 } else { 0.02 + 0.045 * q(2) }, freq: 6.0 + 6.0 * q(3), ph: q(4) * 6.28,
            from: if hero { 0.0 } else if r > 1.2 { 0.24 } else { 0.26 * q(8) },
            ext: if hero { 0.09 } else { 0.02 + 0.15 * q(9) }, lag: q(10),
        }
    }).collect()
}

/// Colour of a line role.
pub fn role(c: &Ctx, k: usize) -> V3 {
    match k { 0 => c.el.pal.core, 1 => c.el.pal.edge, k => c.el.pal.alt(k - 2) }
}

/// Bundle of thin light lines woven around the path, reeled in toward the head and broken into dashes.
pub fn lines(c: &Ctx, cam: &Camera, out: &mut Lines) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.lines * (1.0 - 0.72 * c.el.look.bolts));
    if amt <= 0.02 || t <= 0.0 { return; }
    let len = sw.len;
    let head = sw.head(t);
    const N: usize = 220;
    let brk = smooth(c.el.look.break_start + 0.04, 0.98, t);
    for (id, s) in strands().iter().enumerate() {
        let stagger = if id < 3 || id == 8 { 0.0 } else { 0.11 * hash(id as u32 * 29 + 7) * (1.0 - smooth(0.25, 0.40, t)) };
        let lead = head - stagger + s.ext * smooth(0.55, 1.0, head) * smooth(0.18, 0.40, t);
        // the tail is reeled in toward the head as the line ages
        let tail = s.from + (0.30 + 0.34 * s.lag) * smooth(0.14, 0.50, t) + 0.36 * smooth(0.36, 0.60, t) + 0.20 * smooth(0.55, 1.0, t);
        if lead <= tail + 0.01 { continue; }
        let yields = smooth(c.sw.hit_tau() - 0.02, c.sw.hit_tau() + 0.015, t);
        let slim = if id < 3 { 1.0 - 0.45 * yields } else { 1.0 };
        let pts: Vec<Pt> = (0..=N).map(|k| {
            let x = k as f32 / N as f32;
            let u = mix(tail, lead, x);
            let age = (t - sw.pass(u.min(1.0))).max(0.0);
            let pinch = 0.35 + 0.65 * (u * 7.3 + 0.6).sin().abs();
            // lines cross the hero near the hit and fan apart toward both ends
            let cross = s.slope * (u - 0.62) * 1.1 + s.slope * 5.5 * (u - 0.90).max(0.0).powi(2);
            let jag = (c.el.look.jagged - 0.2).max(0.0) * 0.06 * (noise(v3(u * 38.0, id as f32, t * 9.0)) - 0.5);
            let r = s.r + cross + s.amp * (u * s.freq + s.ph).sin() * pinch + age * 0.03 * (s.lag - 0.3) + jag;
            let h = s.h + s.amp * 0.8 * (u * s.freq * 0.7 + s.ph * 2.0).cos() * pinch + jag;
            let mut p = sw.at(u, r, h);
            // S-bend: the tail flicks up and out
            let back = (0.50 - u).max(0.0) * (0.25 + 0.75 * smooth(0.10, 0.24, t));
            p += (sw.dir(u) * (1.1 * back * back) + UP * (2.9 * back * back)) * ((1.0 + s.slope) * len);
            // drift while breaking up
            let d = smooth(0.42, 1.10, t);
            let n = v3(noise(v3(u * 4.0, id as f32 * 3.1, 0.0)) - 0.5, noise(v3(u * 4.0, id as f32 * 3.1, 5.0)) - 0.3, noise(v3(u * 4.0, id as f32 * 3.1, 9.0)) - 0.5);
            p += n * (d * d * 0.3 * len) + sw.tangent(u, 0.9) * (d * (0.3 + 0.6 * s.lag) * len);
            p.y = p.y.max(0.05);
            let taper = smooth(0.0, 0.34, x).powf(0.8) * smooth(0.0, 0.10 + 0.16 * smooth(0.10, 0.20, t), 1.0 - x).powf(0.8);
            let dn = noise(v3((u - (t - 0.4).max(0.0) * 0.35) * 11.0, id as f32 * 7.7, 2.0));
            let dash = if brk <= 0.001 { 1.0 } else { smooth(brk * 0.80 - 0.10, brk * 0.80 + 0.04, dn) };
            let fresh = (-age * 9.0).exp();
            let die = 1.0 - smooth(0.62, 0.90, t + s.lag * 0.08);
            let flow = 0.82 + 0.55 * noise(v3(u * 11.0 - t * 16.0, id as f32 * 2.3, 4.0)).powi(2);
            let front = (lead - u - 0.20) / 0.17;
            let swell = 0.42 + 0.95 * (-front * front).exp();
            let w = s.w * len * swell * (0.10 + 0.90 * taper) * (0.45 + 0.55 * dash) * (1.0 + 0.25 * fresh) * (1.0 - 0.45 * smooth(0.34, 0.55, t)) * (1.0 - 0.5 * smooth(0.55, 0.85, t)) * slim;
            let calm = 1.0 - smooth(0.38, 0.54, t) * if id == 0 || id == 8 { 0.3 } else { 0.6 };
            let root = 1.0 - (1.0 - smooth(0.04, 0.27, u)) * (1.0 - smooth(0.18, 0.28, t));
            let i = s.i * taper * dash * die * (0.85 + 0.6 * fresh) * flow * calm * root * (1.0 - 0.3 * yields) * amt * c.el.look.emission;
            Pt { p, w: w * (0.25 + 0.75 * root), i }
        }).collect();
        out.add(cam, &pts, role(c, s.col), s.white * (1.0 - 0.6 * yields));
    }
}

/// Long S-shaped lines that enter from the far side, cross at the hit and hook over beyond it.
/// Shaped in the camera plane so the crossing reads from any view; mirrored with the cut.
pub fn feeders(c: &Ctx, cam: &Camera, cut: f32, out: &mut Lines) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.lines * (1.0 - c.el.look.bolts));
    let hit = sw.hit_tau();
    let a = t - (hit - 0.05);
    if amt <= 0.3 || a <= 0.0 || t >= 0.80 { return; }
    let flip = if cut.cos() < 0.0 { -1.0 } else { 1.0 };
    let (r, u) = (cam.right() * (flip * sw.len * 0.62), cam.up() * (sw.len * 0.62));
    let o = sw.hit_point.lerp(cam.eye, 0.07);
    let bez = |p: [(f32, f32); 4], x: f32| { let y = 1.0 - x; let w = [y * y * y, 3.0 * y * y * x, 3.0 * y * x * x, x * x * x]; (0..4).fold((0.0, 0.0), |s, k| (s.0 + p[k].0 * w[k], s.1 + p[k].1 * w[k])) };
    let lead = 0.5 * smooth(-0.012, 0.05, a) + 0.5 * smooth(0.045, 0.21, a);
    let tail = 0.40 * smooth(0.28, 0.47, t) + 0.52 * smooth(0.43, 0.78, t);
    if lead <= tail + 0.01 { return; }
    let brk = 0.6 * smooth(0.52, 0.76, t);
    // (spread at start, spread at end, width, brightness, colour role, white, own length)
    let rows: [(f32, f32, f32, f32, usize, f32, f32); 6] = [
        (0.0, 0.0, 0.0085, 1.6, 4, 1.0, 1.0),
        (0.07, 0.20, 0.0032, 1.4, 0, 0.6, 0.9),
        (-0.22, -0.12, 0.0036, 1.4, 2, 0.2, 0.97),
        (-0.28, 0.36, 0.0017, 1.1, 2, 0.0, 0.66),
        (0.12, -0.26, 0.0016, 1.0, 3, 0.0, 0.78),
        (-0.66, 0.10, 0.0016, 1.0, 2, 0.0, 0.58),
    ];
    for (k, &(s0, s1, w, i, col, white, end)) in rows.iter().enumerate() {
        const N: usize = 160;
        let pts: Vec<Pt> = (0..=N).map(|n| {
            let x = n as f32 / N as f32;
            let end = end - 0.22 * smooth(0.36, 0.62, t);
            let g = mix(tail, lead.min(end).max(tail), x);
            let (px, py) = if g < 0.5 {
                bez([(-4.35, 0.75 + s0 * 1.3), (-2.9, -0.75 + s0), (-1.5, -1.35 + s0 * 0.35), (0.0, 0.0)], g * 2.0)
            } else {
                bez([(0.0, 0.0), (1.05, 0.95 + s1 * 0.25), (2.55, 1.85 + s1), (3.15 + s1 * 0.5, 0.75 + s1 * 1.2)], g * 2.0 - 1.0)
            };
            let taper = smooth(0.0, 0.34, x) * smooth(0.0, 0.3, 1.0 - x).powf(0.8);
            let dash = if brk <= 0.001 { 1.0 } else { smooth(brk * 0.8 - 0.1, brk * 0.8 + 0.04, noise(v3((g - a * 0.2) * 13.0, k as f32 * 4.1, 8.0))) };
            let q = (g - 0.42) / 0.16;
            let width = w * sw.len * (0.45 + 0.8 * (-q * q).exp()) * (0.1 + 0.9 * taper) * (1.0 - 0.6 * smooth(0.30, 0.65, t));
            let calm = 1.0 - smooth(0.38, 0.54, t) * if k < 3 { 0.5 } else { 0.85 };
            let mut p = o + r * px + u * (py - (t - 0.4).max(0.0) * 0.4);
            p.y = p.y.max(0.05);
            Pt { p, w: width, i: i * taper.sqrt() * dash * calm * amt * c.el.look.emission }
        }).collect();
        let color = if col == 4 { c.el.pal.alt(0).lerp(c.el.pal.core, 0.3) } else { role(c, col) };
        out.add(cam, &pts, color, white);
    }
}
