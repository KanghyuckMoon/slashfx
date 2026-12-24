//! Small vector maths and noise shared by the stage and the effect layers.
use std::ops::*;
/// Three floats: a point, a direction or a linear colour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    /// First component (red).
    pub x: f32,
    /// Second component (up, green).
    pub y: f32,
    /// Third component (blue).
    pub z: f32,
}
/// Shorthand constructor.
pub const fn v3(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }
/// World up.
pub const UP: V3 = v3(0.0, 1.0, 0.0);
impl Add for V3 { type Output = V3; fn add(self, o: V3) -> V3 { v3(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for V3 { type Output = V3; fn sub(self, o: V3) -> V3 { v3(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Mul for V3 { type Output = V3; fn mul(self, o: V3) -> V3 { v3(self.x * o.x, self.y * o.y, self.z * o.z) } }
impl Mul<f32> for V3 { type Output = V3; fn mul(self, s: f32) -> V3 { v3(self.x * s, self.y * s, self.z * s) } }
impl Div<f32> for V3 { type Output = V3; fn div(self, s: f32) -> V3 { self * (1.0 / s) } }
impl Neg for V3 { type Output = V3; fn neg(self) -> V3 { self * -1.0 } }
impl AddAssign for V3 { fn add_assign(&mut self, o: V3) { *self = *self + o } }
impl V3 {
    /// Dot product.
    pub fn dot(self, o: V3) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    /// Cross product.
    pub fn cross(self, o: V3) -> V3 { v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x) }
    /// Length.
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    /// Unit vector (world up when too short to normalise).
    pub fn norm(self) -> V3 { let l = self.len(); if l > 1e-9 { self / l } else { UP } }
    /// Linear blend towards `o`.
    pub fn lerp(self, o: V3, t: f32) -> V3 { self * (1.0 - t) + o * t }
    /// Rodrigues rotation about unit `axis` by `a` radians.
    pub fn rotate(self, axis: V3, a: f32) -> V3 { let (s, c) = a.sin_cos(); self * c + axis.cross(self) * s + axis * (axis.dot(self) * (1.0 - c)) }
    /// Mirror reflection of direction `self` about unit normal `n`.
    pub fn reflect(self, n: V3) -> V3 { self - n * (2.0 * self.dot(n)) }
    /// Largest component.
    pub fn peak(self) -> f32 { self.x.max(self.y).max(self.z) }
}
/// Linear blend of two numbers.
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
/// Clamp to 0..1.
pub fn sat(x: f32) -> f32 { x.clamp(0.0, 1.0) }
/// Smooth step from `a` to `b`.
pub fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = sat((x - a) / (b - a)); t * t * (3.0 - 2.0 * t) }
/// Hash to [0,1).
pub fn hash(n: u32) -> f32 { let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995; x ^= x >> 15; x = x.wrapping_mul(0x85eb_ca6b); x ^= x >> 13; x = x.wrapping_mul(0xc2b2_ae35); x ^= x >> 16; (x >> 8) as f32 / 16_777_216.0 }
/// Two-key hash to [0,1).
pub fn h1(i: u32, k: u32) -> f32 { hash(i.wrapping_mul(7919).wrapping_add(k.wrapping_mul(104_729)).wrapping_add(17)) }
/// Hash of an integer lattice point.
pub fn hash3(x: i32, y: i32, z: i32) -> f32 { hash((x as u32).wrapping_mul(73_856_093) ^ (y as u32).wrapping_mul(19_349_663) ^ (z as u32).wrapping_mul(83_492_791)) }
/// Value noise in [0,1].
pub fn noise(p: V3) -> f32 {
    let (ix, iy, iz) = (p.x.floor(), p.y.floor(), p.z.floor());
    let (fx, fy, fz) = (p.x - ix, p.y - iy, p.z - iz);
    let s = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (ux, uy, uz) = (s(fx), s(fy), s(fz));
    let (i, j, k) = (ix as i32, iy as i32, iz as i32);
    let h = |a, b, c| hash3(i + a, j + b, k + c);
    let x0 = mix(mix(h(0, 0, 0), h(1, 0, 0), ux), mix(h(0, 1, 0), h(1, 1, 0), ux), uy);
    let x1 = mix(mix(h(0, 0, 1), h(1, 0, 1), ux), mix(h(0, 1, 1), h(1, 1, 1), ux), uy);
    mix(x0, x1, uz)
}
