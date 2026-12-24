//! The effect alone, with transparency, as a sprite sheet ("flipbook") for a game engine.
//!
//! Every moment is drawn twice, over black and over a dark grey. What differs between the two is what still shows
//! through, so glass, refracting water, smoke and pure light all get their right coverage from one rule.
use crate::{layers::Ctx, math::*, path::{TAU_LIFE, TAU_SWING}, render::{draw, Scene}, stage::*};
use anyhow::{bail, Result};
use rayon::prelude::*;

/// How colour and transparency are stored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Alpha {
    /// Blend with `One, OneMinusSrcAlpha`. Light stays light: the best picture.
    Premultiplied,
    /// Blend with `SrcAlpha, OneMinusSrcAlpha`, what most materials do. Glows cover a little of what is behind them.
    Straight,
}
/// What to make.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    /// Size of one picture, pixels.
    pub cell: [usize; 2],
    /// Columns and rows of the sheet.
    pub grid: [usize; 2],
    /// How transparency is stored.
    pub alpha: Alpha,
    /// Include what lies flat on the floor.
    pub ground: bool,
}
impl Default for Settings {
    fn default() -> Self { Settings { cell: [256, 256], grid: [8, 8], alpha: Alpha::Premultiplied, ground: false } }
}
/// A finished sheet and what an engine has to know to play it.
pub struct Flipbook {
    /// The settings it was made with.
    pub settings: Settings,
    /// RGBA, sRGB colour, 8 bits, rows from the top.
    pub rgba: Vec<u8>,
    /// Pictures per second.
    pub fps: f32,
    /// Size of the picture in metres where the stroke is.
    pub metres: [f32; 2],
    /// Where the player stands, as a share of the picture from its top left corner.
    pub player: [f32; 2],
    /// Where the blade meets the target, likewise.
    pub hit: [f32; 2],
    /// Seconds from the start to the hit.
    pub hit_seconds: f32,
}
impl Flipbook {
    /// Sheet width and height in pixels.
    pub fn size(&self) -> [usize; 2] { std::array::from_fn(|i| self.settings.cell[i] * self.settings.grid[i]) }
    /// Description for the engine side, as JSON.
    pub fn json(&self) -> String {
        let s = &self.settings;
        format!(
            "{{\n  \"columns\": {},\n  \"rows\": {},\n  \"frames\": {},\n  \"fps\": {:.3},\n  \"cell\": [{}, {}],\n  \"metres\": [{:.3}, {:.3}],\n  \"player\": [{:.4}, {:.4}],\n  \"hit\": [{:.4}, {:.4}],\n  \"hit_seconds\": {:.3},\n  \"alpha\": \"{}\"\n}}\n",
            s.grid[0], s.grid[1], s.grid[0] * s.grid[1], self.fps, s.cell[0], s.cell[1], self.metres[0], self.metres[1], self.player[0], self.player[1], self.hit[0], self.hit[1], self.hit_seconds,
            match s.alpha { Alpha::Premultiplied => "premultiplied", Alpha::Straight => "straight" }
        )
    }
}

/// Grey behind the second drawing. Dark, because a few materials answer to bright surroundings.
const GREY: f32 = 0.1;
/// Supersampling per side.
const SS: usize = 2;

/// Colour (linear, light and matter as they add to the picture) and coverage at `life` (0..1).
fn moment(scene: &Scene, cam: Camera, life: f32, ss: usize, ground: bool) -> Vec<(V3, f32)> {
    let (w, h) = (cam.w / ss, cam.h / ss);
    let t = scene.sweep.tau(life * scene.sweep.spec.life);
    if t <= 0.0 || t >= TAU_LIFE { return vec![Default::default(); w * h]; }
    let (sw, el) = scene.settled(&cam);
    let shot = |grey: f32| { let mut f = Frame::empty(cam, grey); f.ground = ground; draw(&Ctx { sw: &sw, el: &el, t }, &mut f); f };
    let (black, grey) = rayon::join(|| shot(0.0), || shot(GREY));
    let (a, b) = (black.plain(w, h), grey.plain(w, h));
    // the glow spreads as far, in metres, as in a 720 line picture
    let levels = (6.0 + (cam.zoom() / ss as f32).log2()).round().clamp(2.0, 9.0) as usize;
    let col = black.develop(w, h, levels);
    (0..w * h).map(|i| { let d = b[i] - a[i]; (col[i], sat(1.0 - (d.x + d.y + d.z) / (3.0 * GREY))) }).collect()
}

/// Share of the cell along each side over which everything fades out, so that no cell shows its border.
const HEM: f32 = 0.04;
/// Share of the effect that may lie outside the picture on each side.
const STRAY: f32 = 0.01;

/// What part of the view a picture shows: how much the small view is enlarged, and where the picture's corner then lies.
#[derive(Clone, Copy, Debug)]
pub struct Framing {
    /// Enlargement.
    pub k: f32,
    /// Left edge, pixels.
    pub x: f32,
    /// Top edge, pixels.
    pub y: f32,
}

// the effect is first looked for in a small, wide view
const W: usize = 512;
const H: usize = 384;
fn small(scene: &Scene) -> Camera { scene.camera(320, 180).window(1.0, -((W - 320) as f32) / 2.0, -((H - 180) as f32) / 2.0, W, H) }

fn valid(s: &Settings) -> Result<()> {
    let ([cw, ch], [nx, ny]) = (s.cell, s.grid);
    if cw < 16 || ch < 16 || nx == 0 || ny == 0 || nx * ny < 2 { bail!("a flipbook needs cells of 16 pixels or more and two pictures or more"); }
    if cw * nx > 16384 || ch * ny > 16384 { bail!("{}x{} pixels is more than a texture may have (16384)", cw * nx, ch * ny); }
    Ok(())
}

/// Find the picture that holds the effect over its whole life.
pub fn frame(scene: &Scene, s: &Settings) -> Result<Framing> {
    valid(s)?;
    let small = small(scene);
    let looks: Vec<_> = (0..24).into_par_iter().map(|k| moment(scene, small, (k as f32 + 0.5) / 24.0, 1, s.ground)).collect();
    let seen: Vec<f32> = (0..W * H).into_par_iter().map(|i| (looks.iter().map(|m| m[i].0.peak().max(m[i].1)).fold(0.0, f32::max) - 0.02).max(0.0)).collect();
    if seen.iter().all(|v| *v <= 0.0) { bail!("the effect is empty"); }
    // a few far drops may leave the picture: framing them would make everything else small
    let span = |sum: Vec<f32>| {
        let all: f32 = sum.iter().sum();
        let ends = |it: &mut dyn Iterator<Item = &f32>| { let mut a = 0.0; it.take_while(|v| { a += **v; a < STRAY * all }).count() as f32 };
        [ends(&mut sum.iter()), sum.len() as f32 - ends(&mut sum.iter().rev())]
    };
    let across = span((0..W).map(|x| (0..H).map(|y| seen[y * W + x]).sum()).collect());
    let down = span((0..H).map(|y| seen[y * W..(y + 1) * W].iter().sum()).collect());
    let room = 1.0 - 2.0 * HEM;
    let (w, h) = (s.cell[0] as f32, s.cell[1] as f32);
    // enlargement that fits the found box into the cell
    let k = (w * room / (across[1] - across[0])).min(h * room / (down[1] - down[0])) * SS as f32;
    let corner = |d: [f32; 2], size: f32| (d[0] + d[1]) * 0.5 * k - size * SS as f32 * 0.5;
    Ok(Framing { k, x: corner(across, w), y: corner(down, h) })
}

fn camera(scene: &Scene, s: &Settings, f: Framing) -> Camera { small(scene).window(f.k, f.x, f.y, s.cell[0] * SS, s.cell[1] * SS) }

/// Picture `n` of the sheet as RGBA.
pub fn cell(scene: &Scene, s: &Settings, framing: Framing, n: usize) -> Vec<u8> {
    let [cw, ch] = s.cell;
    // the last picture is empty, so an effect that is held on its end leaves nothing behind
    let life = (n as f32 + 0.5) / ((s.grid[0] * s.grid[1]) as f32 - 0.5);
    let edge = |x: usize, n: usize| smooth(0.0, HEM, x.min(n - 1 - x) as f32 / n as f32);
    moment(scene, camera(scene, s, framing), life, SS, s.ground).iter().enumerate().flat_map(|(i, (c, a))| {
        let e = edge(i % cw, cw) * edge(i / cw, ch);
        let (c, a) = (*c * e, a * e);
        let (c, a) = match s.alpha {
            Alpha::Premultiplied => (c, a),
            // light needs some coverage to be seen at all
            Alpha::Straight => { let a = a.max(c.peak()); (if a > 0.0 { c / a } else { c }, a) }
        };
        [encode(c.x), encode(c.y), encode(c.z), (sat(a) * 255.0 + 0.5) as u8]
    }).collect()
}

/// The sheet's description with no pictures in it yet.
pub fn blank(scene: &Scene, s: Settings, framing: Framing) -> Flipbook {
    let cam = camera(scene, &s, framing);
    let (w, h) = (cam.w as f32, cam.h as f32);
    let share = |p: V3| { let q = cam.project(p); [q.0 / w, q.1 / h] };
    let m = cam.pixels(cam.project(scene.sweep.centre).2);
    let spec = &scene.sweep.spec;
    Flipbook { settings: s, rgba: vec![], fps: ((s.grid[0] * s.grid[1]) as f32 - 0.5) / spec.life, metres: [w / m, h / m], player: share(scene.sweep.player), hit: share(scene.sweep.hit_point), hit_seconds: scene.sweep.hit_tau() / TAU_SWING * spec.swing }
}

/// Draw the whole effect into one sheet.
pub fn make(scene: &Scene, s: Settings) -> Result<Flipbook> {
    let framing = frame(scene, &s)?;
    let mut book = blank(scene, s, framing);
    let ([cw, ch], [nx, ny]) = (s.cell, s.grid);
    book.rgba = vec![0; cw * nx * ch * ny * 4];
    let cells: Vec<_> = (0..nx * ny).into_par_iter().map(|n| cell(scene, &s, framing, n)).collect();
    for (n, c) in cells.iter().enumerate() {
        for (y, row) in c.chunks(cw * 4).enumerate() {
            let q = ((n / nx * ch + y) * cw * nx + n % nx * cw) * 4;
            book.rgba[q..q + cw * 4].copy_from_slice(row);
        }
    }
    Ok(book)
}
