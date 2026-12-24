//! Compose the layers into pictures, and check them for faults a machine can see.
use crate::{element::Element, layers::{around, body, bolt, burst, claws, fire, fluid, mesh::*, pieces, stagefx, Ctx}, math::*, path::{Sweep, TAU_LIFE}, stage::*};

/// The six moments of the sheet, as fractions of the effect's life.
pub const MOMENTS: [f32; 6] = [0.08 / TAU_LIFE, 0.16 / TAU_LIFE, 0.24 / TAU_LIFE, 0.34 / TAU_LIFE, 0.55 / TAU_LIFE, 0.82 / TAU_LIFE];
/// The peak moment, as a fraction of life.
pub const PEAK: f32 = 0.27 / TAU_LIFE;

/// Corrections the self-check may apply.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fix {
    /// Camera distance multiplier.
    pub back: f32,
    /// Emission multiplier.
    pub emission: f32,
    /// Coverage multiplier.
    pub opacity: f32,
    /// Keep the path file's camera override.
    pub original: bool,
}
impl Default for Fix {
    fn default() -> Fix { Fix { back: 1.0, emission: 1.0, opacity: 1.0, original: true } }
}

/// One sweep and element ready to render.
pub struct Scene {
    /// Blade path.
    pub sweep: Sweep,
    /// Element.
    pub element: Element,
    /// Active corrections.
    pub fix: Fix,
}

pub(crate) fn draw(c: &Ctx, f: &mut Frame) {
    let cam = f.cam;
    let pal = &c.el.pal;
    f.bloom = 0.20 + 0.16 * c.el.traits.glow;
    f.bloom_threshold = 0.9;
    if f.actors { stagefx::dim(c, f); }
    stagefx::lights(c, f);
    stagefx::floor(c, f);
    stagefx::haze(c, f);
    claws::air(c, f);
    around::fumes(c, f);
    // matter that hides what is behind goes first, light on top of it
    body::sheet(c, f);
    if c.el.look.claws > 0.5 { fluid::wet(c, f); }
    bolt::veil(c, f);
    fire::body(c, f);
    pieces::wisps(c, f);
    pieces::splash(c, f);
    claws::claws(c, f);
    claws::spray(c, f);
    let mut fc = Facets::default();
    let mut tips = vec![];
    body::facets(c, &cam, &mut fc);
    pieces::shards(c, &cam, &mut fc, &mut tips);
    pieces::panes(c, &cam, &mut fc);
    let dim = 1.0 - 0.28 * smooth(0.85, 0.95, c.t);
    fc.draw(f, c.el.look.iridescence, pal.core, dim * (1.0 - smooth(0.97, 1.09, c.t)) * c.el.look.emission.max(0.8));
    pieces::droplets(c, f);
    // dim elements need their lines inked, or they vanish into the floor
    let ink = sat((0.6 - c.el.traits.glow) * 1.4);
    let mut l = Lines::default();
    body::lines(c, &cam, &mut l);
    bolt::bolts(c, &cam, &mut l);
    bolt::remnants(c, &cam, &mut l);
    body::feeders(c, &cam, burst::cut_angle(c, &cam), &mut l);
    stagefx::edges(c, &cam, &mut l);
    pieces::sparks(c, &cam, burst::cut_angle(c, &cam), &mut l);
    fire::embers(c, &cam, &mut l);
    pieces::motes(c, &cam, &mut l);
    pieces::glints(c, &cam, &tips, &mut l);
    burst::launch(c, f, &mut l);
    burst::star(c, f, &mut l);
    l.draw(f, ink, pal.dark);
    if f.actors { burst::marks(c, f); }
}

impl Scene {
    /// Camera for a picture of `w` by `h` supersampled pixels. Flames and crests stand well off the stroke, so they get more room.
    pub fn camera(&self, w: usize, h: usize) -> Camera {
        let (eye, at) = self.sweep.view(w as f32 / h as f32, self.fix.back * (1.0 + 0.10 * self.element.look.burn.max(self.element.look.bolts) + 0.24 * self.element.look.claws * self.element.look.crest * self.sweep.level), self.fix.original);
        Camera::new(w, h, eye, at)
    }
    /// Path and element with the corrections applied, for a camera.
    pub(crate) fn settled(&self, cam: &Camera) -> (Sweep, Element) {
        let (mut sw, mut el) = (self.sweep.clone(), self.element.clone());
        el.look.emission *= self.fix.emission;
        el.look.opacity *= self.fix.opacity;
        sw.set_eye(cam.eye);
        (sw, el)
    }
    /// Frame at `life` (0..1 of the effect's life) as 8-bit RGB; `effect` false gives the bare stage.
    pub fn shot(&self, life: f32, w: usize, h: usize, ss: usize, effect: bool) -> Vec<u8> {
        let mut f = Frame::new(self.camera(w * ss, h * ss), self.sweep.player, self.sweep.target);
        let t = self.sweep.tau(life * self.sweep.spec.life);
        if effect && t > 0.0 && t < TAU_LIFE { let (sw, el) = self.settled(&f.cam); draw(&Ctx { sw: &sw, el: &el, t }, &mut f); }
        f.finish(w, h)
    }
    /// The six-moment sheet, two columns by three rows of `w` by `h` cells.
    pub fn sheet(&self, w: usize, h: usize, ss: usize) -> Vec<u8> {
        let mut o = vec![0u8; w * 2 * h * 3 * 3];
        for (k, m) in MOMENTS.iter().enumerate() {
            let d = self.shot(*m, w, h, ss, true);
            for y in 0..h {
                let q = ((k / 2 * h + y) * w * 2 + k % 2 * w) * 3;
                o[q..q + w * 3].copy_from_slice(&d[y * w * 3..(y + 1) * w * 3]);
            }
        }
        o
    }
}

/// What the check measured.
#[derive(Clone, Debug, Default)]
pub struct Report {
    /// Share of pixels the effect changes, at the first five moments.
    pub coverage: [f32; 5],
    /// Largest share of the picture border touched by the effect.
    pub cut: f32,
    /// Share of pixels burnt to white at the peak.
    pub white: f32,
    /// Share of the player and of the target hidden at the peak.
    pub hidden: [f32; 2],
    /// Largest rise in total effect brightness after the peak, relative to the peak.
    pub rebound: f32,
    /// Share of pixels still moving near the end.
    pub moving: f32,
    /// Failed checks.
    pub faults: Vec<&'static str>,
}

/// Summed channel difference that counts a pixel as changed.
const SEEN: i32 = 60;
fn changed(a: &[u8], b: &[u8], i: usize) -> i32 { (0..3).map(|k| (a[i * 3 + k] as i32 - b[i * 3 + k] as i32).abs()).sum() }

impl Scene {
    /// Render small pictures and measure them.
    pub fn check(&self) -> Report {
        const W: usize = 320;
        const H: usize = 180;
        let bg = self.shot(0.0, W, H, 1, false);
        let cam = self.camera(W, H);
        let base = Frame::new(cam, self.sweep.player, self.sweep.target);
        let mut r = Report::default();
        let share = |d: &[u8]| (0..W * H).filter(|&i| changed(d, &bg, i) > SEEN).count() as f32 / (W * H) as f32;
        let energy = |d: &[u8]| (0..W * H).map(|i| (0..3).map(|k| (d[i * 3 + k] as f32 - bg[i * 3 + k] as f32).max(0.0)).sum::<f32>()).sum::<f32>();
        let border: Vec<usize> = (0..W * H).filter(|i| { let (x, y) = (i % W, i / W); x < 2 || x >= W - 2 || y < 2 || y >= H - 2 }).collect();
        for (k, m) in MOMENTS.iter().take(5).enumerate() {
            let d = self.shot(*m, W, H, 1, true);
            r.coverage[k] = share(&d);
            // only strong changes count as cut off: stage dimming and faint light may reach the edge
            r.cut = r.cut.max(border.iter().filter(|&&i| changed(&d, &bg, i) > 150).count() as f32 / border.len() as f32);
        }
        let peak = self.shot(PEAK, W, H, 1, true);
        r.white = (0..W * H).filter(|&i| peak[i * 3..i * 3 + 3].iter().all(|&c| c >= 250)).count() as f32 / (W * H) as f32;
        for k in 0..2 {
            let mask = base.actor_mask(k as u8, W, H);
            let n = mask.iter().filter(|&&m| m).count().max(1);
            r.hidden[k] = (0..W * H).filter(|&i| mask[i] && changed(&peak, &bg, i) > 280).count() as f32 / n as f32;
        }
        let after: Vec<f32> = [PEAK, 0.34, 0.45, 0.55, 0.65, 0.75, 0.86].iter().map(|&m| energy(&self.shot(m, W, H, 1, true))).collect();
        let top = after.iter().cloned().fold(1.0, f32::max);
        let mut low = after[1];
        for &e in &after[2..] {
            r.rebound = r.rebound.max((e - low) / top);
            low = low.min(e);
        }
        let (a, b) = (self.shot(0.74, W, H, 1, true), self.shot(0.80, W, H, 1, true));
        r.moving = (0..W * H).filter(|&i| changed(&a, &b, i) > 30).count() as f32 / (W * H) as f32;
        if r.coverage.iter().any(|&c| c < 0.0015) { r.faults.push("empty"); }
        if r.cut > 0.035 { r.faults.push("cut off"); }
        if r.white > 0.03 { r.faults.push("burnt white"); }
        if r.hidden.iter().any(|&h| h > 0.92) { r.faults.push("actor hidden"); }
        if r.rebound > 0.12 { r.faults.push("brightness rebound"); }
        if r.moving < 0.001 { r.faults.push("nothing moving at end"); }
        r
    }
    /// Check, correct by rule and check again, up to three times. Returns the last report and what was changed.
    pub fn correct(&mut self) -> (Report, Vec<String>) {
        let mut notes = vec![];
        let mut r = self.check();
        for _ in 0..3 {
            if r.faults.is_empty() { break; }
            for f in &r.faults {
                match *f {
                    "cut off" => { self.fix.back *= 1.14; notes.push(format!("cut off: camera back x{:.2}", self.fix.back)); }
                    "burnt white" => { self.fix.emission *= 0.75; notes.push(format!("burnt white: emission x{:.2}", self.fix.emission)); }
                    "actor hidden" => { self.fix.opacity *= 0.8; self.fix.emission *= 0.85; notes.push(format!("actor hidden: opacity x{:.2}", self.fix.opacity)); }
                    "empty" => { self.fix.emission *= 1.2; self.fix.back *= 0.9; notes.push("empty: brighter and closer".into()); }
                    other => notes.push(format!("{other}: no automatic rule")),
                }
            }
            r = self.check();
        }
        (r, notes)
    }
}
