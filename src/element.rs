//! Element settings: a few traits and colours, from which every layer amount is derived by rule.
use crate::math::*;
use anyhow::{bail, Result};
use serde::Deserialize;
use std::collections::BTreeMap;

/// High-level traits of a material, each 0..1 except `weight` (-1..1).
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Traits {
    /// Rigid matter: facets, shards, chips, hard glints.
    pub solidity: f32,
    /// Flowing matter: streaked sheet, splashes, droplets, floor swirl.
    pub fluidity: f32,
    /// Pure energy: line bundles, star needles, sparks, dimmed stage.
    pub energy: f32,
    /// Gravity on loose pieces: positive falls, negative rises.
    pub weight: f32,
    /// Pointed and jagged versus soft and round.
    pub sharpness: f32,
    /// Light it gives off; low values read as dark ink.
    pub glow: f32,
    /// Curl, ragged edges and smoke wisps.
    pub turbulence: f32,
}
/// Colours as "#rrggbb".
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Colours {
    /// One or more body colours, spread along the path from tail to head.
    pub body: Vec<String>,
    /// Shadow side of the body.
    pub dark: Option<String>,
    /// Edge lines and secondary light.
    pub edge: Option<String>,
    /// Hottest colour: cores, foam, flashes.
    pub core: Option<String>,
    /// Light and swirl on the floor.
    pub floor: Option<String>,
}
/// Contents of an element file.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ElementSpec {
    /// Display name.
    pub name: String,
    /// The traits.
    pub traits: Traits,
    /// The colours.
    pub colours: Colours,
    /// Optional overrides of derived values by name (see `Look::names`).
    #[serde(default)]
    pub layers: BTreeMap<String, f32>,
}

macro_rules! look {
    ($($(#[$d:meta])* $n:ident),* $(,)?) => {
        /// Every derived layer amount and style number.
        #[derive(Clone, Copy, Debug)]
        pub struct Look { $($(#[$d])* pub $n: f32),* }
        impl Look {
            /// Names that may appear under `[layers]`.
            pub fn names() -> &'static [&'static str] { &[$(stringify!($n)),*] }
            /// All values, in the order of [`Look::names`].
            pub fn values(&self) -> Vec<f32> { vec![$(self.$n),*] }
            fn set(&mut self, name: &str, v: f32) -> bool { match name { $(stringify!($n) => self.$n = v,)* _ => return false } true }
        }
    };
}
look!(
    /// Faceted solid body.
    facets,
    /// Streaked liquid sheet body.
    sheet,
    /// Line bundle body.
    lines,
    /// Burning gas body with licks, embers and smoke.
    burn,
    /// Forking lightning channels in place of smooth lines.
    bolts,
    /// Lines riding the outer edge.
    edges,
    /// Thrown solid pieces.
    shards,
    /// Torn splash membranes and strands.
    splash,
    /// Round heavy streams hooking off the crest, in place of membranes.
    claws,
    /// Round drops or bubbles.
    droplets,
    /// Fast needle sparks.
    sparks,
    /// Rising or trailing smoke wisps.
    wisps,
    /// Four-point twinkles.
    glints,
    /// Soft inner light along the path.
    haze,
    /// Needle star at the hit.
    star,
    /// Core flash at the hit.
    flash,
    /// Shock ring on the floor.
    ring,
    /// Swirl on the floor.
    swirl,
    /// Soft light pool on the floor.
    pool,
    /// Stage darkening behind the effect.
    dim,
    /// Rim light on the player.
    aura,
    /// Head of the sheet rolling over.
    crest,
    /// Brightness multiplier.
    emission,
    /// Coverage multiplier.
    opacity,
    /// Gravity in blade lengths per second squared.
    gravity,
    /// Velocity damping of loose pieces.
    drag,
    /// Speed of loose pieces.
    spread,
    /// Sideways curl of loose pieces and lines.
    curl,
    /// Line jaggedness.
    jagged,
    /// Clock at which breakup starts.
    break_start,
    /// Breakup wave duration tail to head.
    break_span,
    /// Rainbow drift inside solid facets.
    iridescence,
);

impl Look {
    /// The rules that turn traits into layers.
    pub fn derive(t: &Traits, hues: usize) -> Look {
        let (s, f, e, g, w) = (sat(t.solidity), sat(t.fluidity), sat(t.energy), sat(t.glow), t.weight.clamp(-1.0, 1.0));
        let (sh, tu) = (sat(t.sharpness), sat(t.turbulence));
        // one dominant stroke with few companions: the strongest matter owns the body, the others step back
        let facets = smooth(0.35, 0.75, s);
        // matter that glows, churns and rises is on fire: it is seen by its own light, not as a surface
        let burn = smooth(0.40, 0.50, g * tu) * smooth(0.05, 0.25, -w) * (1.0 - facets);
        let calm = 1.0 - burn;
        let sheet = smooth(0.3, 0.7, f) * (1.0 - 0.8 * facets) * calm;
        let lines = smooth(0.4, 0.8, e) * (1.0 - 0.85 * facets.max(sheet));
        // light that is both pointed and restless is a discharge: it jumps and forks instead of flowing
        let bolts = smooth(0.35, 0.65, sh * tu) * smooth(0.5, 0.9, lines);
        let claws = sheet * smooth(0.4, 0.9, f) * smooth(0.2, 0.7, w) * (1.0 - smooth(0.6, 0.85, tu));
        let weak = 1.0 - smooth(0.0, 0.5, facets.max(sheet).max(lines).max(burn));
        // dim turbulent matter is smoke: it has no drops
        let smoke = smooth(0.55, 0.75, tu * (1.0 - g));
        Look {
            facets,
            sheet: sheet.max(weak * 0.8),
            lines,
            burn,
            bolts,
            edges: sh * (facets + 0.35 * e * (1.0 - lines)) * calm,
            shards: facets,
            splash: sheet * smooth(0.4, 0.9, f),
            // heavy matter that is not churning holds together in round streams; the rest tears into films
            claws,
            droplets: smooth(0.4, 1.0, f) * (1.0 - smoke) * calm,
            sparks: smooth(0.3, 0.9, e) * calm,
            wisps: (1.0 - bolts) * smooth(0.5, 0.95, tu) * (1.0 - s) * (0.35 + 0.65 * smoke) * calm,
            glints: facets * g,
            haze: g * (1.0 - 0.6 * sheet) * (1.0 - lines) * (1.0 - 0.75 * burn),
            star: sat(e + 0.6 * s - 0.7 * f) * calm * (1.0 - 0.60 * bolts) * (1.0 - burn),
            flash: (0.35 + 0.65 * g) * (1.0 - 0.6 * f) + 0.35 * claws,
            ring: (0.25 + 0.75 * e) * calm,
            swirl: smooth(0.4, 0.9, f) * calm,
            pool: g,
            // energy reads only against dark; so does anything that barely glows but is mostly air
            dim: (lines * 0.8).max((1.0 - g) * tu * 0.6).max(burn * 0.45),
            aura: lines,
            crest: smooth(0.6, 1.0, f) * (0.4 + 0.6 * sat(w + 0.3)),
            emission: 0.55 + 0.45 * g,
            opacity: 1.0,
            gravity: w * 2.6,
            drag: 2.2 + 1.4 * f - 0.8 * s,
            spread: 0.6 + 0.3 * e + 0.2 * s + 0.2 * tu,
            curl: tu,
            jagged: sh * tu,
            break_start: 0.34 + 0.04 * f,
            break_span: 0.40 - 0.12 * e,
            iridescence: if hues >= 4 { 1.0 } else { 0.25 },
        }
    }
}

/// Linear palette with every role filled.
#[derive(Clone, Debug)]
pub struct Palette {
    /// Body colours along the path.
    pub body: Vec<V3>,
    /// Shadow colour.
    pub dark: V3,
    /// Edge colour.
    pub edge: V3,
    /// Hot colour.
    pub core: V3,
    /// Floor colour.
    pub floor: V3,
}
impl Palette {
    /// Body colour at path fraction `u`: position sets hue.
    pub fn at(&self, u: f32) -> V3 {
        let n = self.body.len();
        if n == 1 { return self.body[0]; }
        let x = sat(u) * (n - 1) as f32;
        let i = (x.floor() as usize).min(n - 2);
        self.body[i].lerp(self.body[i + 1], smooth(0.25, 0.75, x - i as f32))
    }
    /// A companion colour: body colour `k` steps along the list.
    pub fn alt(&self, k: usize) -> V3 { self.body[k % self.body.len()] }
}
/// "#rrggbb" to linear light.
pub fn hex(s: &str) -> Result<V3> {
    let h = s.trim_start_matches('#');
    if h.len() != 6 || !h.is_ascii() { bail!("colour {s} is not #rrggbb"); }
    let c = |i: usize| -> Result<f32> { Ok((u8::from_str_radix(&h[i..i + 2], 16)? as f32 / 255.0).powf(2.2)) };
    Ok(v3(c(0)?, c(2)?, c(4)?))
}
/// A resolved element ready to draw.
#[derive(Clone, Debug)]
pub struct Element {
    /// Display name.
    pub name: String,
    /// The traits.
    pub traits: Traits,
    /// Derived layer values.
    pub look: Look,
    /// Colours.
    pub pal: Palette,
}
impl Element {
    /// Fill in everything the file left out.
    pub fn new(spec: ElementSpec) -> Result<Element> {
        if spec.colours.body.is_empty() { bail!("colours.body needs at least one colour"); }
        let body = spec.colours.body.iter().map(|s| hex(s)).collect::<Result<Vec<_>>>()?;
        let mean = body.iter().fold(V3::default(), |a, &b| a + b) / body.len() as f32;
        let white = v3(1.0, 1.0, 1.0);
        let or = |o: &Option<String>, d: V3| -> Result<V3> { match o { Some(s) => hex(s), None => Ok(d) } };
        let pal = Palette {
            // dark values are kept beside bright ones, so there is always a shadow colour
            dark: or(&spec.colours.dark, mean * 0.08)?,
            edge: or(&spec.colours.edge, mean.lerp(white, 0.5))?,
            core: or(&spec.colours.core, mean.lerp(white, 0.82))?,
            floor: or(&spec.colours.floor, mean * 0.7)?,
            body,
        };
        let mut look = Look::derive(&spec.traits, pal.body.len());
        for (k, &v) in &spec.layers {
            if !v.is_finite() || !look.set(k, v) { bail!("unknown or bad [layers] entry {k}; known: {}", Look::names().join(", ")); }
        }
        Ok(Element { name: spec.name, traits: spec.traits, look, pal })
    }
}
