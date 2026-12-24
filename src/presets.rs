//! Settings files built into the program.

macro_rules! files { ($dir:literal: $($n:literal),*) => { &[$(($n, include_str!(concat!("../", $dir, "/", $n, ".toml")))),*] } }

/// Blade paths, by name.
pub const PATHS: &[(&str, &str)] = files!("paths": "sweep", "spin", "rising", "falling", "overhead");
/// Elements, by name.
pub const ELEMENTS: &[(&str, &str)] = files!("elements": "fire", "water", "lightning", "crystal", "light", "poison", "shadow");
