//! Presets load and pass the checks, pictures repeat exactly, elements get the layers they should, flipbooks are clean.
use slashfx::{element::Element, flipbook::{make, Alpha, Settings}, load, presets::{ELEMENTS, PATHS}, render::PEAK};

fn names(l: &'static [(&str, &str)]) -> impl Iterator<Item = &'static str> { l.iter().map(|p| p.0) }

#[test]
fn geometry_is_finite() {
    for p in names(PATHS) {
        let s = load(p, "water").unwrap().sweep;
        for i in 0..=120 {
            for r in [-0.2, 0.0, 0.8, 1.4] {
                let v = s.at(i as f32 / 100.0, r, 0.3);
                assert!(v.x.is_finite() && v.y.is_finite() && v.z.is_finite(), "{p} {i} {r}");
            }
        }
    }
}

#[test]
fn same_settings_give_the_same_picture() {
    for e in names(ELEMENTS) {
        let shot = || load("rising", e).unwrap().shot(PEAK, 160, 90, 1, true);
        assert_eq!(shot(), shot(), "{e}");
    }
}

#[test]
fn mistakes_in_settings_are_refused() {
    let text = ELEMENTS.iter().find(|e| e.0 == "water").unwrap().1;
    for bad in [format!("{text}\n[layers]\nno_such_layer = 1.0\n"), text.replace("\"#122c70\"", "\"blue\"")] {
        assert_ne!(bad, text);
        assert!(Element::new(toml::from_str(&bad).unwrap()).is_err());
    }
    assert!(load("sweep", "no_such_element").is_err());
}

#[test]
fn traits_pick_the_layers() {
    for e in names(ELEMENTS) {
        let look = load("sweep", e).unwrap().element.look;
        assert_eq!(look.burn > 0.0, e == "fire", "{e}: burn {}", look.burn);
        assert_eq!(look.bolts > 0.0, e == "lightning", "{e}: bolts {}", look.bolts);
        assert_eq!(look.claws > 0.0, e == "water", "{e}: claws {}", look.claws);
    }
}

fn passes(path: &str) {
    for e in names(ELEMENTS) {
        let (report, notes) = load(path, e).unwrap().correct();
        assert!(report.faults.is_empty(), "{path} {e}: {report:?} after {notes:?}");
    }
}
#[test] fn sweep_passes_the_checks() { passes("sweep"); }
#[test] fn spin_passes_the_checks() { passes("spin"); }
#[test] fn rising_passes_the_checks() { passes("rising"); }
#[test] fn falling_passes_the_checks() { passes("falling"); }
#[test] fn overhead_passes_the_checks() { passes("overhead"); }

#[test]
fn flipbook_cells_are_filled_clear_at_the_border_and_end_empty() {
    const C: usize = 64;
    for e in names(ELEMENTS) {
        for alpha in [Alpha::Premultiplied, Alpha::Straight] {
            let b = make(&load("rising", e).unwrap(), Settings { cell: [C, C], grid: [4, 2], alpha, ground: false }).unwrap();
            assert_eq!(b.size(), [256, 128]);
            let px = |f: usize, x: usize, y: usize| { let i = ((f / 4 * C + y) * 256 + f % 4 * C + x) * 4; &b.rgba[i..i + 4] };
            for f in 0..8 {
                for i in 0..C { for q in [px(f, i, 0), px(f, i, C - 1), px(f, 0, i), px(f, C - 1, i)] { assert!(q[3] <= 4, "{e} {alpha:?}: border of {f}: {q:?}"); } }
                let filled = (0..C * C).filter(|i| px(f, i % C, i / C).iter().any(|v| *v > 40)).count();
                if f == 7 { assert_eq!(filled, 0, "{e}: the last picture is not empty"); }
                if (1..5).contains(&f) { assert!(filled > 60, "{e}: picture {f} has {filled} pixels"); }
            }
        }
    }
}

#[test]
fn light_adds_and_glass_covers() {
    // the brightest pixel of pure light hides little; the same share of a crystal hides more
    let cover = |e: &str| {
        let b = make(&load("sweep", e).unwrap(), Settings { cell: [96, 96], grid: [4, 1], ..Default::default() }).unwrap();
        let p: Vec<&[u8]> = b.rgba.chunks(4).filter(|p| p[..3].iter().any(|c| *c > 90)).collect();
        p.iter().map(|p| p[3] as f32).sum::<f32>() / p.len() as f32
    };
    let (light, crystal) = (cover("light"), cover("crystal"));
    assert!(light < 20.0 && crystal > 80.0, "light {light}, crystal {crystal}");
}
