//! Sword slash effects from two small settings files: any blade path, any element.
//!
//! Map:
//! - [`path`]: path file, the swept surface (path fraction, blade lengths, local frame), clock, camera framing.
//! - [`element`]: element file (traits and colours) and the rules that derive every layer amount.
//! - [`layers`]: the effect. `around` (dragged air, burnt ground), `fire` (burning gas), `bolt` (lightning),
//!   `claws` (spray), `body` (facets, sheet, lines), `fluid` (wet light), `pieces` (shards, splash, droplets, sparks,
//!   wisps, glints), `burst` (the hit), `stagefx` (dim, lights, floor, haze, edge lines), `mesh` (geometry helpers).
//! - [`render`]: layer order, preview pictures, checks and rule-based self-correction.
//! - [`flipbook`]: the effect alone, with transparency, as a sprite sheet for a game engine.
//! - [`stage`], [`math`]: software rasteriser with the preview scene, vectors and noise.
//! - [`presets`]: the settings files built into the program.
//!
//! Effect time `tau` is in reference seconds (swing 0.34, life 1.10); other swing and life settings are mapped onto it.
#![deny(missing_docs)]
// numeric literals and index loops are kept as they were tuned
#![allow(clippy::approx_constant, clippy::needless_range_loop, clippy::manual_range_contains, clippy::let_and_return, clippy::assign_op_pattern)]
pub mod element;
pub mod flipbook;
pub mod layers;
pub mod math;
pub mod path;
pub mod presets;
pub mod render;
pub mod stage;

use anyhow::{bail, Context, Result};

/// Text of a settings file: a file on disk if there is one of that name, otherwise a built-in preset.
fn text(name: &str, built_in: &[(&str, &str)]) -> Result<String> {
    if std::path::Path::new(name).is_file() { return std::fs::read_to_string(name).with_context(|| format!("cannot read {name}")); }
    match built_in.iter().find(|p| p.0 == name) {
        Some(p) => Ok(p.1.to_string()),
        None => bail!("no file or preset called {name}; presets: {}", built_in.iter().map(|p| p.0).collect::<Vec<_>>().join(", ")),
    }
}

/// Load a scene. `path` and `element` are each the name of a preset or of a settings file.
pub fn load(path: &str, element: &str) -> Result<render::Scene> { scene(&text(path, presets::PATHS)?, &text(element, presets::ELEMENTS)?) }

/// A scene from the text of a path file and of an element file.
pub fn scene(path: &str, element: &str) -> Result<render::Scene> {
    let p = toml::from_str(path).context("bad path settings")?;
    let e = toml::from_str(element).context("bad element settings")?;
    Ok(render::Scene { sweep: path::Sweep::new(p)?, element: element::Element::new(e)?, fix: Default::default() })
}
