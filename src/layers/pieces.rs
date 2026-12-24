//! Things thrown off the stroke. Few large pieces, clustered and uneven, never evenly spaced.
use super::{body::{sheet_point, R_OUT, WIDTH}, mesh::*, Ctx};
use crate::{math::*, stage::*};

/// Cluster centres along the path, weighted towards what follows the hit.
pub(super) fn cluster(c: &Ctx, i: u32) -> f32 {
    let h = c.sw.spec.hit;
    let after = |x: f32| h + (1.0 - h) * x;
    // share: heavy head, lighter middle, one small group near the tail
    let k = hash(i * 131 + 3);
    let at = if k < 0.46 { after(0.72) } else if k < 0.66 { after(0.18) } else if k < 0.84 { h * 0.55 } else if k < 0.93 { h * 0.22 } else { after(1.0) };
    sat(at + (hash(i * 71 + 9) - 0.5) * 0.11)
}

/// Faceted shards: a few big ones per cluster, then small chips.
pub fn shards(c: &Ctx, cam: &Camera, fc: &mut Facets, tips: &mut Vec<(V3, f32, f32, u32)>) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.shards);
    if amt <= 0.02 { return; }
    let l = sw.len;
    let u1 = sw.head(t);
    let count = (105.0 * amt) as u32;
    for k in 0..count {
        let s = k * 101 + 7;
        let h = |i: u32| hash(s ^ (i * 7919));
        let big = k < count / 3;
        let u = cluster(c, k);
        if u > u1 { continue; }
        let v = h(4) * if big { 1.0 } else { 1.7 } - if big { 0.05 } else { 0.4 };
        let len = l * if big { 0.30 + 0.80 * h(3).powi(2) } else { 0.04 + 0.09 * h(3) * h(3) };
        let wid = len * (0.30 + 0.14 * h(5));
        let born = sw.pass(u);
        let age = t - born;
        let td = c.death(u, h(9)) + if big { 0.10 } else { -0.04 };
        let brk = (t - td).max(0.0);
        let grow = smooth(0.0, 0.07, age + 0.01);
        let shrink = 1.0 - smooth(0.08, if big { 0.40 } else { 0.30 }, brk);
        if shrink <= 0.01 { continue; }
        let r = R_OUT - v * c.profile(u).max(0.3) * WIDTH;
        let (rd, tg) = (sw.dir(u), sw.tangent(u, r));
        let v0 = (rd * ((h(10) - 0.35) * 0.9) + sw.normal(u) * ((h(11) - 0.3) * 0.7) + tg * 0.5) * (c.el.look.spread * 0.8);
        let p0 = sw.at(u, r, 0.06 + 0.1 * h(8));
        // hang in place while the stroke is whole, then fall away
        let hung = p0 + v0 * ((1.0 - (-age.max(0.0) * 3.0).exp()) * 0.35 * l);
        let pos = if brk > 0.0 { c.fly(hung, v0 * 1.6, brk, s).0 } else { hung };
        let spin = age.max(0.0) * (h(14) - 0.5) * 0.8 + brk * 7.0;
        let yaw = (h(6) - 0.5) * if big { 0.8 } else { 2.4 };
        let axis = (tg * yaw.cos() - rd * yaw.sin() + sw.normal(u) * ((h(7) - 0.5) * 0.5)).norm().rotate(v3(0.2, 1.0, 0.1).norm(), spin * 0.6);
        let side = rd.rotate(axis, (h(16) - 0.5) * 1.0 + spin);
        let col = super::body::vivid(c.el.pal.at(u + (h(17) - 0.5) * 0.12), 1.3) * (0.65 + 0.55 * h(18));
        let alt = c.el.pal.alt(k as usize);
        let a = (if big { 0.66 } else { 0.72 }) * c.el.look.opacity;
        fc.crystal(cam, pos, axis, side, len * grow * shrink, wid * grow * shrink, col, alt, a, if big { 0.9 } else { 0.55 }, s);
        if big && k % 3 == 0 { tips.push((pos + axis * (len * 0.6 * shrink), u, born, k)); }
    }
}

/// A few large thin panes fanned around the head of a solid stroke, mostly see-through.
pub fn panes(c: &Ctx, cam: &Camera, fc: &mut Facets) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.shards);
    if amt <= 0.02 { return; }
    let (l, h) = (sw.len, sw.spec.hit);
    let u1 = sw.head(t);
    for k in 0..11u32 {
        let q = |i: u32| hash(k * 331 + i * 17 + 5);
        let u = h + (1.0 - h) * (0.30 + 0.70 * (k as f32 + q(0)) / 11.0);
        if u > u1 { continue; }
        let brk = (t - c.death(u, q(1)) - 0.06).max(0.0);
        let k2 = smooth(0.0, 0.09, t - sw.pass(u) + 0.015) * (1.0 - smooth(0.10, 0.42, brk));
        if k2 <= 0.01 { continue; }
        let r = R_OUT - (0.05 + 0.45 * q(2)) * c.profile(u) * WIDTH;
        let (rd, tg) = (sw.dir(u), sw.tangent(u, r));
        let lean = (q(3) - 0.35) * 1.3;
        let axis = (tg * lean.cos() + rd * lean.sin()).norm();
        let p = sw.at(u, r, 0.08) + rd * (0.04 * l);
        let pos = if brk > 0.0 { c.fly(p, (rd * (0.4 + q(4)) + tg * 0.5) * c.el.look.spread, brk, k + 40).0 } else { p };
        let len = l * (0.50 + 0.55 * q(5) * q(5)) * k2;
        let side = (rd - axis * rd.dot(axis)).norm().rotate(axis, (q(6) - 0.5) * 0.8 + brk * 6.0);
        let col = super::body::vivid(c.el.pal.at(u + (q(7) - 0.5) * 0.2), 1.4) * (0.7 + 0.7 * q(8));
        fc.crystal(cam, pos, axis, side, len, len * (0.24 + 0.14 * q(9)), col, c.el.pal.alt(k as usize + 3), 0.30 * c.el.look.opacity, 1.0, k * 53 + 11);
    }
}

/// Four-point twinkles on shard tips and on the blade head.
pub fn glints(c: &Ctx, cam: &Camera, tips: &[(V3, f32, f32, u32)], out: &mut Lines) {
    let (t, amt) = (c.t, c.el.look.glints);
    if amt <= 0.02 || t > 1.05 { return; }
    let l = c.sw.len;
    let mut tips = tips.to_vec();
    let u1 = c.sw.head(t);
    if t > 0.03 && t < 0.3 { tips.push((c.sw.at(u1, R_OUT, 0.0), u1, t - 0.1, 33)); }
    for &(p, u, born, k) in &tips {
        let h = |i: u32| hash(k * 613 + i * 41 + 3);
        let age = t - born - 0.22 * h(2);
        let dur = 0.25 + 0.3 * h(3);
        if age < 0.0 || age > dur { continue; }
        let x = age / dur;
        let pulse = (1.0 - x) * smooth(0.0, 0.15, x);
        let size = l * (0.05 + 0.09 * h(5)) * (0.5 + pulse) * amt;
        let col = c.el.pal.core.lerp(c.el.pal.at(u), 0.25) * 1.6;
        for (d, len) in [(cam.right(), 1.0f32), (cam.up(), 0.75)] {
            out.needle(cam, p - d * (size * len), p + d * (size * len), 0.5, size * 0.055, (pulse * 1.8).min(1.0), col, 0.8);
        }
    }
}

/// Loose strands and torn splash membranes rooted along the outer lip.
pub fn splash(c: &Ctx, f: &mut Frame) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.splash);
    if amt <= 0.02 { return; }
    let cam = f.cam;
    let l = sw.len;
    let u1 = (sw.head(t) + 0.04 + 0.11 * smooth(0.13, 0.30, t) * c.el.look.crest * sw.level).min(1.13);
    let pal = &c.el.pal;
    let sharp = sat(c.el.traits.sharpness);
    let soft = 1.0 - sharp;
    // pointed strands peeling off the back of the ring
    let mut m = Mesh::default();
    for i in 0..26u32 {
        let root = cluster(c, i + 500) * 0.95 + 0.03;
        let age = t - sw.pass(root);
        let d = c.decay(root).max(smooth(-0.14, 0.03, t - c.drain_time(root)));
        if age <= 0.0 || d >= 0.8 { continue; }
        let grow = 1.0 - (-age * 14.0).exp();
        let span = 0.10 + 0.20 * h1(i, 121);
        let r = R_OUT - 0.15 + 0.3 * h1(i, 122) * h1(i, 122);
        let rise = (0.08 + 0.55 * h1(i, 123).powi(2)) * grow;
        let pts: Vec<V3> = (0..=24).map(|j| {
            let s = j as f32 / 24.0;
            let u = (root - span * s * grow).max(0.0).min(u1);
            let wig = (s * 8.0 - t * 12.0 + i as f32).sin() * 0.04 * s * (0.5 + c.el.look.curl);
            sw.at(u, r + s * (h1(i, 124) * 0.5 - 0.1) + d * 0.3, rise * s * s.sqrt() + wig + 0.05 - d * d * 0.6 * c.el.look.gravity.signum())
        }).collect();
        let k = h1(i, 126);
        let col = if k < 0.3 { pal.dark.lerp(pal.at(root), 0.3) } else if k < 0.75 { pal.at(root) * 0.7 } else { pal.core };
        ribbon(&mut m, &cam, &pts, |s| l * smooth(0.10, 0.34, root) * (1.0 - s).powf(0.8) * smooth(0.0, 0.25, s) * (0.004 + 0.048 * h1(i, 125).powi(3)) * (1.0 - d), [col.x, col.y, col.z, 0.92 * amt]);
    }
    // the hit throws jets out of the target: thick at the front, drawn out behind, most of them along the cut
    let a = t - sw.hit_tau();
    if (0.0..0.5).contains(&a) && c.el.look.claws < 0.5 {
        let throw = sw.tangent(sw.spec.hit, 1.0);
        for i in 0..34u32 {
            let q = |k: u32| h1(i + 3000, k);
            let life = 0.20 + 0.28 * q(1);
            if a >= life { continue; }
            let d = (v3(q(2) - 0.5, q(3) * 0.9 - 0.2, q(4) - 0.5).norm() * 0.9 + throw * (0.2 + 0.9 * q(5)) + UP * 0.35).norm();
            let v0 = d * ((2.4 + 5.0 * q(6) * q(6)) * c.el.look.spread * 1.3);
            let from = sw.hit_point.lerp(cam.eye, 0.05) + d * (0.12 * l);
            let long = 0.07 + 0.12 * q(7);
            let pts: Vec<V3> = (0..=18).map(|j| c.fly(from, v0, (a - long * j as f32 / 18.0).max(0.0), i + 5200).0).collect();
            let fat = l * (0.006 + 0.034 * q(8).powi(3)) * (1.0 - smooth(0.5, 1.0, a / life));
            let col = if i % 4 == 0 { pal.core } else { pal.dark.lerp(pal.at(0.6), 0.35 + 0.65 * q(9)) };
            ribbon(&mut m, &cam, &pts, |s| fat * smooth(0.0, 0.12, s).sqrt() * (1.0 - s).powf(0.7), [col.x, col.y, col.z, 0.85 * amt]);
        }
    }
    let core = pal.core;
    f.draw(&m, Blend::Alpha, move |q| {
        let x = q.uv[1];
        let streak = noise(v3(q.uv[0] * 5.0 - t * 5.0, x * 4.5, q.c[1] * 60.0));
        let col = v3(q.c[0], q.c[1], q.c[2]);
        let col = (col * (0.45 + 0.75 * smooth(0.30, 0.60, streak))).lerp(core, (smooth(0.55, 0.95, x + (q.uv[0] - 0.5) * 0.4) * 0.8).max(sat(1.0 - (streak - 0.5).abs() / 0.06) * 0.6));
        [col.x, col.y, col.z, smooth(1.0, 0.7, x.abs()) * q.c[3]]
    });
    // membranes: a foot on the lip, standing out and hooking over along the swing
    let mut mm = Mesh::default();
    let mut beads = Mesh::default();
    let h = sw.spec.hit;
    let mut list: Vec<(f32, f32, f32, f32)> = vec![(h * 0.45, 0.055, 0.34, 2.6), (h * 0.72, 0.045, 0.48, 2.4), (h + (1.0 - h) * 0.22, 0.042, 0.80, 1.4), (h + (1.0 - h) * 0.55, 0.032, 0.42, 2.2), (h + (1.0 - h) * 0.72, 0.044, 0.86, 1.3), (h + (1.0 - h) * 0.93, 0.024, 0.36, 1.2)];
    // round streams take over from films
    if c.el.look.claws > 0.5 { list.clear(); }
    // a rolled crest carries its own claws
    else if c.el.look.crest * sw.level > 0.5 { list.extend([(0.93, 0.04, 0.70, 1.8), (1.015, 0.045, 0.82, 1.5), (1.085, 0.036, 0.62, 1.2)]); }
    for (i, &(u, wu, height, nf)) in list.iter().enumerate() {
        let i = i as u32;
        let age = t - sw.pass(u) + 0.01;
        if age <= 0.0 { continue; }
        let grow = 1.0 - (-age * 30.0).exp();
        let d = sat((age - 0.14 - 0.16 * h1(i, 81)) / 0.34);
        if d >= 1.0 { continue; }
        let drift = sw.tangent(u, 1.0) * (age * 0.18 * l) + sw.dir(u) * (age * 0.25 * l) - UP * ((age * age * 0.8 + d * 0.25) * l * c.el.look.gravity * 0.4);
        let point = |a: f32, b: f32| {
            let uu = (u + a * wu).min(u1 - 0.004).max(0.0);
            let root = sheet_point(c, u1, uu, 0.86);
            // stand out from the stroke as seen by the camera, then hook over
            let od = root - sw.centre;
            let (sx, sy) = (od.dot(cam.right()), od.dot(cam.up()));
            let n = (sx * sx + sy * sy).sqrt().max(1e-3);
            let out = cam.right() * (sx / n) + cam.up() * (sy / n);
            let upv = (out * 0.7 + sw.tangent(uu, 1.0) * 0.45 + cam.up() * 0.55).norm();
            let fwd = sw.tangent(uu, 1.0);
            let hh = height * l * grow * (1.0 - 0.15 * smooth(0.28, 0.42, t));
            let wob = (b * 7.0 - t * 15.0 + a * 3.0 + i as f32).sin() * 0.05 * b;
            let th = b * 1.7;
            root + drift * sat(b * 1.6) - upv * (0.03 * l) + (upv * th.sin() + fwd * (1.0 - th.cos() + wob)) * (hh * 0.9) + fwd * (a * b * 0.18 * hh)
        };
        let (na, nb) = (26usize, 20usize);
        let base = mm.v.len() as u32;
        let col = pal.at(u);
        for ia in 0..=na { for ib in 0..=nb {
            let (a, b) = (ia as f32 / na as f32 * 2.0 - 1.0, ib as f32 / nb as f32);
            let mut v = Vertex::new(point(a, b), [a, b]);
            v.c = [d, i as f32, nf, u];
            mm.v.push(v);
        } }
        for ia in 0..na as u32 { for ib in 0..nb as u32 {
            let p = base + ia * (nb as u32 + 1) + ib;
            let q = p + nb as u32 + 1;
            mm.tri(p, q, p + 1);
            mm.tri(p + 1, q, q + 1);
        } }
        let _ = col;
        for j in 0..10u32 {
            let k = i * 64 + j;
            let a = h1(k, 91) * 1.8 - 0.9;
            let tip = point(a, 1.0);
            let dir = tip - point(a, 0.8);
            let p = tip + dir * (h1(k, 96) * 1.4 + d * 2.0) + v3(h1(k, 92) - 0.5, h1(k, 93) - 0.35, h1(k, 94) - 0.5) * ((0.12 + d * 0.3) * l);
            sphere(&mut beads, p, l * (0.006 + 0.022 * h1(k, 95).powi(3)) * grow * (1.0 - smooth(0.7, 1.0, d)), dir * (0.4 / l), 1.0);
        }
    }
    let pal2 = pal.clone();
    f.draw(&mm, Blend::Premul, move |q| {
        let (a, b) = (q.uv[0], q.uv[1]);
        let (d, id, nf) = (q.c[0], q.c[1].round() as u32, q.c[2]);
        let warp = noise(v3(a * 3.0 + id as f32 * 7.0, b * 4.0 - t * 6.0, 2.0)) - 0.5;
        let warp2 = noise(v3(a * 9.0 + id as f32, b * 11.0 - t * 11.0, 4.0)) - 0.5;
        // distance-like field: the membrane foot plus narrow fingers with round knobs
        let x = a * nf * 0.5 + warp * (0.25 + 0.25 * soft) + warp2 * 0.05 - b * b * 0.35;
        let env = 1.0 - smooth(0.75, 1.0, a.abs());
        let mut inside = (0.16 + 0.20 * noise(v3(a * 5.0, id as f32, t * 3.0)) - b) * env * env - (1.0 - env) * (b + 0.03);
        let cx0 = x.floor();
        for o in -1..=1 {
            let cx = cx0 + o as f32;
            let key = (id * 97).wrapping_add((cx as i32 + 50) as u32);
            let len = (0.45 + 0.55 * h1(key, 1)) * env;
            let dx = x - cx - 0.5 - (h1(key, 2) - 0.5) * 0.35;
            let half = 0.15 + 0.34 * sat(1.0 - b / len.max(0.05)).powi(2);
            let finger = ((half - dx.abs()) * 0.5).min(len - b);
            // soft matter ends in round knobs, sharp matter in points
            let knob = 0.05 * (0.3 + soft) - ((dx * 0.42).powi(2) + (b - len).powi(2)).sqrt();
            inside = inside.max(finger).max(knob * env);
        }
        if inside <= 0.0 { return [0.0; 4]; }
        let hole = noise(v3(a * 7.0 + id as f32 * 3.0, b * 8.0 - t * 7.0, 9.0)) - 0.78 + 0.15 * smooth(0.25, 0.05, b) - d * 0.5;
        if hole > 0.0 && b > 0.12 { return [0.0; 4]; }
        if d > 0.0 && (inside < d * 0.07 || noise(v3(a * 13.0 + warp * 5.0, b * 1.8 + warp2, id as f32)) < d * 1.05) { return [0.0; 4]; }
        let rim = sat(1.0 - (inside - d * 0.07) / 0.035);
        let n = noise(v3(a * 5.0 + warp * 2.0, b * 2.2 - t * 6.0, id as f32));
        let n2 = noise(v3(a * 9.0 + warp * 3.0, b * 2.5 - t * 9.0, id as f32 + 5.0));
        let body = pal2.at(q.c[3]);
        let deep = pal2.dark.lerp(body, 0.22);
        let pale = body.lerp(pal2.core, 0.6);
        let mut col = deep.lerp(body * 0.65, smooth(0.30, 0.55, n)).lerp(pale, smooth(0.62, 0.72, n));
        col = col.lerp(deep, sat(1.0 - (inside - 0.06).abs() / 0.03) * 0.75);
        col = col.lerp(pal2.core * 1.3, sat(1.0 - (n2 - 0.5).abs() / 0.05) * 0.7);
        col = col.lerp(pale, rim);
        let al = sat(0.88 + 0.12 * rim) * smooth(0.0, 0.10, b) * amt;
        [col.x * al, col.y * al, col.z * al, al]
    });
    beads.sort_back_to_front(&f.cam);
    f.draw(&beads, Blend::Premul, drop_shader(cam, pal.at(0.6), pal.core * 2.0));
}

/// Round drops (or bubbles when gravity is negative): thrown off the edge, from the body as it breaks, and from the hit.
pub fn droplets(c: &Ctx, f: &mut Frame) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.droplets);
    if amt <= 0.02 { return; }
    let l = sw.len;
    let mut m = Mesh::default();
    let sp = c.el.look.spread * 1.3;
    let fat = 1.0 + (1.0 - sat(c.el.traits.sharpness)) * sat(-c.el.look.gravity) * 0.9;
    for i in 0..(230.0 * amt) as u32 {
        let u = sat(cluster(c, i + 900) + (h1(i, 20) - 0.5) * 0.06);
        let age = t - sw.pass(u) - 0.04 * h1(i, 21);
        let life = 0.45 + 0.55 * h1(i, 22);
        if age <= 0.0 || age > life { continue; }
        let r = R_OUT - 0.3 + 0.45 * h1(i, 23);
        let p0 = sw.at(u, r, 0.05 + 0.3 * h1(i, 24) * smooth(0.55, 0.9, u));
        let v0 = (sw.tangent(u, r) * (0.5 + 1.5 * h1(i, 25)) + sw.dir(u) * (h1(i, 26) * 1.4 - 0.2) + UP * (h1(i, 27) * 1.6 - 0.1)) * sp;
        let (p, v) = c.fly(p0, v0, age, i);
        let big = h1(i, 28).powi(4);
        sphere(&mut m, p, fat * l * (0.007 + 0.036 * (1.0 - 0.45 * c.el.look.claws) * big * big) * (1.0 - smooth(0.6, 1.0, age / life)) * smooth(0.0, 0.04, age), v * (0.06 / l), 1.0);
    }
    for i in 0..(300.0 * amt) as u32 {
        let u = h1(i, 40);
        // where a falling body empties out, drops come off its tail as it passes
        let born = c.death(u, h1(i, 41) * 4.0).min(c.drain_time(u) + 0.05 * h1(i, 49));
        let age = t - born;
        let life = (1.14 - born).min(0.3 + 0.3 * h1(i, 42));
        if age <= 0.0 || age > life { continue; }
        let r = R_OUT - 0.75 * h1(i, 43);
        let p0 = sw.at(u, r, h1(i, 44) * 0.25);
        // heavy liquid breaks into a mist with a few big drops that stretch as they fly
        let hv = c.el.look.claws;
        let v0 = (sw.tangent(u, r) * (0.3 + h1(i, 45)) + sw.dir(u) * (h1(i, 46) * 0.6) + UP * (h1(i, 47) * 0.6 - 0.1)) * sp;
        let (p, v) = c.fly(p0, v0, age, i + 7000);
        sphere(&mut m, p, fat * l * mix(0.009 + 0.03 * h1(i, 48).powi(3), 0.004 + 0.024 * h1(i, 48).powi(7), hv) * (1.0 - smooth(0.55, 1.0, age / life)) * smooth(0.0, 0.05, age), v * (mix(0.09, 0.20, hv) / l), 1.0);
    }
    let age = t - sw.hit_tau();
    if age > 0.0 && age < 0.8 {
        for i in 0..(110.0 * amt) as u32 {
            let life = 0.3 + 0.5 * h1(i, 60);
            if age > life { continue; }
            let dir = v3(h1(i, 61) - 0.5, h1(i, 62) - 0.35, h1(i, 63) - 0.5).norm();
            let v0 = (dir * (0.7 + 3.4 * h1(i, 64).powi(2)) + sw.tangent(sw.spec.hit, 1.0) * (1.4 * h1(i, 65) - 0.25)) * sp;
            let (p, v) = c.fly(sw.hit_point + dir * (0.22 * l), v0, age, i + 9000);
            sphere(&mut m, p, l * (0.01 + 0.044 * h1(i, 66).powi(4)) * (1.0 - smooth(0.55, 1.0, age / life)) * (0.45 + 0.55 * smooth(0.05, 0.10, age)), v * (0.07 / l), 1.0);
        }
    }
    m.sort_back_to_front(&f.cam);
    let cam = f.cam;
    f.draw(&m, Blend::Premul, drop_shader(cam, c.el.pal.at(0.6), c.el.pal.core * 2.2));
}

/// Fast needle sparks thrown mostly along the cut, and a few late slivers.
pub fn sparks(c: &Ctx, cam: &Camera, cut: f32, out: &mut Lines) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.sparks);
    let a = t - sw.hit_tau();
    if amt <= 0.02 || a < 0.0 { return; }
    let l = sw.len;
    let (r, u) = (cam.right(), cam.up());
    let origin = sw.hit_point.lerp(cam.eye, 0.04);
    for k in 0..(48.0 * amt) as u32 {
        let q = |j: u32| hash(k * 13 + j + 900);
        let life = if k % 3 == 0 { 0.30 + 0.30 * q(0) } else { 0.14 + 0.18 * q(0) };
        if a > life { continue; }
        let base = if q(1) < 0.45 { cut } else if q(1) < 0.72 { cut + std::f32::consts::PI } else { q(5) * 6.283 };
        let d = base + (q(2) - 0.5) * 0.63;
        let dir = r * d.cos() + u * d.sin() + cam.forward() * (q(3) - 0.5);
        let speed = 2.5 + 4.0 * q(4) * q(4);
        let pos = |a: f32| origin + (dir * (speed * (1.0 - (-a * 4.0).exp()) * 0.4) - UP * (0.7 * c.el.look.gravity * a * a)) * l;
        let fade = (1.0 - smooth(0.66, 0.80, t)) * (1.0 - smooth(life * 0.45, life, a)) * (1.0 - 0.5 * smooth(0.18, 0.34, a));
        let col = if k % 4 == 0 { c.el.pal.core } else { c.el.pal.alt(k as usize) };
        let back = (a - 0.07 - 0.07 * q(6) - 0.5 * (a - 0.15).max(0.0)).max(0.0);
        out.needle(cam, pos(back), pos(a), 0.55, l * (0.0028 + 0.0035 * q(7)), 1.8 * fade * c.el.look.emission, col, if k % 4 == 0 { 0.8 } else { 0.1 });
    }
    let cd = r * cut.cos() + u * cut.sin();
    let side = u * cut.cos() - r * cut.sin();
    for k in 0..(6.0 * amt) as u32 {
        let q = |j: u32| hash(k * 19 + j + 1700);
        let born = 0.45 + 0.12 * q(0);
        let x = (t - born) / (0.14 + 0.18 * q(1));
        if !(0.0..1.0).contains(&x) { continue; }
        let p = origin + (cd * (0.5 + q(2) * 1.4 + (t - born)) + side * ((q(3) - 0.5) * 0.8)) * l;
        let s = (x * 3.14159).sin().max(0.0).sqrt() * (0.11 + 0.22 * q(7) * q(7)) * l;
        out.needle(cam, p - cd * s, p + cd * s, 0.65, l * 0.0026, 1.2 * (1.0 - 0.7 * x), c.el.pal.alt(k as usize), 0.3);
    }
}

/// The breakup of a line body: its light comes apart into short dashes that drift on along the stroke, tail first.
pub fn motes(c: &Ctx, cam: &Camera, out: &mut Lines) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.lines * (1.0 - 0.8 * c.el.look.bolts));
    if amt <= 0.02 || t < 0.36 { return; }
    let l = sw.len;
    for k in 0..(90.0 * amt) as u32 {
        let q = |j: u32| hash(k * 29 + j + 2600);
        let u = sat(0.05 + 0.95 * q(0));
        let born = 0.36 + 0.24 * u + 0.08 * q(1);
        let age = t - born;
        let life = (1.08 - born) * (0.65 + 0.35 * q(2));
        if age <= 0.0 || age > life { continue; }
        let r = 1.05 - 0.4 * q(3) * q(3);
        let tg = sw.tangent(u, r);
        let v0 = tg * (0.5 + 0.8 * q(4)) + sw.dir(u) * ((q(5) - 0.3) * 0.6) + UP * ((q(6) - 0.4) * 0.5);
        let (p, v) = c.fly(sw.at(u, r, 0.05 * q(7)), v0 * c.el.look.spread, age, k + 300);
        let x = age / life;
        let half = v.norm() * (l * (0.035 + 0.16 * q(8).powi(3)) * (1.0 - 0.6 * x));
        let i = 1.7 * smooth(0.0, 0.12, x) * (1.0 - smooth(0.55, 1.0, x)) * c.el.look.emission;
        let col = if k % 5 == 0 { c.el.pal.core } else { c.el.pal.alt(k as usize) };
        out.needle(cam, p - half, p + half, 0.65, l * (0.003 + 0.004 * q(9)), i, col, if k % 5 == 0 { 0.8 } else { 0.15 });
    }
}

/// Soft smoke tongues that leave the stroke and drift (up when weightless).
pub fn wisps(c: &Ctx, f: &mut Frame) {
    let (sw, t, amt) = (c.sw, c.t, c.el.look.wisps);
    if amt <= 0.02 { return; }
    let cam = f.cam;
    let l = sw.len;
    let u1 = sw.head(t);
    let rise = if c.el.look.gravity > 0.5 { -0.3 } else { 0.5 - 0.3 * c.el.look.gravity };
    let mut m = Mesh::default();
    for i in 0..34u32 {
        let u = sat(cluster(c, i + 300) + (h1(i, 301) - 0.5) * 0.12);
        if u > u1 { continue; }
        let age = t - sw.pass(u);
        let life = 0.35 + 0.45 * h1(i, 302);
        if age <= 0.02 || age > life { continue; }
        let x = age / life;
        let p0 = sw.at(u, R_OUT - 0.55 * h1(i, 303), 0.04);
        let len = (0.25 + 0.55 * h1(i, 304)) * l;
        let pts: Vec<V3> = (0..=20).map(|j| {
            let s = j as f32 / 20.0;
            let ph = s * 6.0 + i as f32 + t * 6.0;
            p0 + UP * ((rise * (s * 0.9 + age * 1.4)) * len) + sw.dir(u) * ((0.16 * ph.sin() * s + 0.3 * age) * len) - sw.tangent(u, 1.0) * ((s * 0.7 - age * 0.5 + 0.12 * ph.cos() * s) * len)
        }).collect();
        let col = if i % 3 == 0 { c.el.pal.edge } else { c.el.pal.dark.lerp(c.el.pal.at(u), 0.35) };
        let a = amt * 0.75 * smooth(0.0, 0.15, x) * (1.0 - smooth(0.45, 1.0, x));
        ribbon(&mut m, &cam, &pts, |s| l * (0.02 + 0.08 * h1(i, 305)) * (std::f32::consts::PI * (s * 0.9 + 0.05)).sin() * (1.0 - s * 0.6), [col.x, col.y, col.z, a]);
    }
    f.draw(&m, Blend::Alpha, move |q| {
        let n = noise(v3(q.uv[0] * 6.0 - t * 7.0, q.uv[1] * 2.5, q.c[0] * 9.0));
        [q.c[0], q.c[1], q.c[2], q.c[3] * smooth(1.0, 0.1, q.uv[1].abs()) * smooth(0.2, 0.55, n)]
    });
}
