//! Shared effect layers. Each one reads its amount from the element's `Look` and places itself on the sweep.
/// Dragged air and burnt ground round the stroke.
pub mod around;
/// Main bodies: faceted solid, streaked sheet, line bundle.
pub mod body;
/// Lightning channels, forks and discharge.
pub mod bolt;
pub mod claws;
/// The burst at the hit and what it leaves on the target.
pub mod burst;
/// Burning gas: temperature-driven body, licks, embers, smoke.
pub mod fire;
/// Camera-facing ribbons, light lines, drops and crystals.
pub mod mesh;
/// Wet light on heavy liquid.
pub mod fluid;
/// Pieces thrown off the stroke.
pub mod pieces;
/// Floor response, stage light, inner haze and edge lines.
pub mod stagefx;

use crate::{element::Element, math::*, path::Sweep};

/// What a layer is drawn with at one instant.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    /// Blade path.
    pub sw: &'a Sweep,
    /// Element.
    pub el: &'a Element,
    /// Effect clock in reference seconds.
    pub t: f32,
}
impl Ctx<'_> {
    /// Clock at which the body at path fraction `u` breaks: a directed wave tail to head with staggered ends.
    pub fn death(&self, u: f32, h: f32) -> f32 { let l = &self.el.look; l.break_start + l.break_span * u + 0.07 * h + 0.30 * self.falls() }
    /// 0 whole, 1 gone.
    pub fn decay(&self, u: f32) -> f32 { sat((self.t - self.death(u, 0.0)) / 0.40) }
    /// Position and velocity of a loose piece: thrown at `v0` blade lengths per second, damped, weighted, curled.
    pub fn fly(&self, p0: V3, v0: V3, age: f32, seed: u32) -> (V3, V3) {
        let l = &self.el.look;
        let len = self.sw.len;
        let k = l.drag.max(0.2);
        let e = (-k * age).exp();
        let s = (1.0 - e) / k;
        let mut p = p0 + (v0 * s - UP * (l.gravity * (age - s) / k)) * len;
        let v = (v0 * e - UP * (l.gravity * (1.0 - e) / k)) * len;
        let ph = hash(seed ^ 991) * 6.283;
        let side = v3((age * 9.0 + ph).sin(), 0.0, (age * 9.0 + ph).cos());
        p += side * (l.curl * age.min(0.6) * 0.22 * len);
        p.y = p.y.max(0.03);
        (p, v)
    }
    /// Most width a stroke may show after the blade has travelled to `u1`: a cut is always a few times longer than wide.
    pub fn slender(&self, u1: f32) -> f32 { let x = self.sw.arc * u1.clamp(0.0, 1.0) / 3.3; x / (1.0 + x.powi(4)).powf(0.25) }
    /// Pattern scale along the path: detail is sized by distance travelled, not by share of the path.
    pub fn grain(&self) -> f32 { (self.sw.arc / 8.0).clamp(0.3, 1.0) }
    /// How far heavy matter runs on past the end of a downward cut, as path fraction.
    pub fn runout(&self) -> f32 { 0.20 * self.el.look.claws * (1.0 - self.sw.level) * smooth(0.0, 0.5, -self.sw.tangent(1.0, 1.0).y) * smooth(0.24, 0.36, self.t) }
    /// How much this is heavy liquid coming down: it pours into the floor instead of hanging in the air.
    /// All or nothing: a slanting cut that only half pours would show a ghost of the landing.
    pub fn falls(&self) -> f32 { self.el.look.claws * smooth(0.35, 0.70, (1.0 - self.sw.level) * smooth(0.0, 0.5, -self.sw.tangent(1.0, 1.0).y)) }
    /// Path fraction the tail has run down to: heavy matter follows the blade down and empties out at the bottom.
    pub fn drained(&self) -> f32 { let x = ((self.t - 0.20) / 0.68).max(0.0); self.falls() * 1.15 * x.powf(1.5) }
    /// Clock at which the tail has run past path fraction `u`: the inverse of [`Ctx::drained`].
    pub fn drain_time(&self, u: f32) -> f32 { if self.falls() < 0.05 { f32::MAX } else { 0.20 + 0.68 * (u / (1.15 * self.falls())).powf(1.0 / 1.5) } }
    /// Width of the stroke as a share of its widest, at path fraction `u`: pointed tail, neck, heavy head.
    pub fn profile(&self, u: f32) -> f32 {
        smooth(0.0, 0.22, u) * (0.6 + 0.4 * smooth(0.5, 0.85, u)) * (1.0 - 0.30 * (-((u - 0.45) / 0.14).powi(2)).exp())
    }
}
