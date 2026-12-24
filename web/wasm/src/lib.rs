//! slashfx for the browser. Plain functions over one scene: put text in with `room`, take results out at `out`.
use slashfx::{element::Look, flipbook::{self, Alpha, Framing, Settings}, render::Scene};
use std::cell::RefCell;

#[derive(Default)]
struct State { text: Vec<u8>, out: Vec<u8>, scene: Option<Scene> }
thread_local! { static S: RefCell<State> = RefCell::default(); }

fn put(bytes: Vec<u8>) -> usize { S.with_borrow_mut(|s| { s.out = bytes; s.out.len() }) }
fn with<T>(f: impl FnOnce(&Scene) -> T) -> Option<T> { S.with_borrow(|s| s.scene.as_ref().map(f)) }

/// Make room for `n` bytes of text and say where.
#[no_mangle]
pub extern "C" fn room(n: usize) -> *mut u8 { S.with_borrow_mut(|s| { s.text = vec![0; n]; s.text.as_mut_ptr() }) }
/// Where the last result starts.
#[no_mangle]
pub extern "C" fn out() -> *const u8 { S.with_borrow(|s| s.out.as_ptr()) }

/// Read the text: a path file of `path` bytes and then an element file. 0 when good; otherwise the length of a message.
#[no_mangle]
pub extern "C" fn load(path: usize) -> usize {
    let text = S.with_borrow_mut(|s| std::mem::take(&mut s.text));
    let part = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    match slashfx::scene(&part(&text[..path]), &part(&text[path..])) {
        Ok(scene) => { S.with_borrow_mut(|s| s.scene = Some(scene)); 0 }
        Err(e) => put(format!("{e:#}").into_bytes()),
    }
}
/// What the scene works out by itself: camera and layer amounts, as JSON.
#[no_mangle]
pub extern "C" fn facts() -> usize {
    let t = with(|s| {
        let (e, a) = s.sweep.view(16.0 / 9.0, 1.0, true);
        let look: Vec<String> = Look::names().iter().zip(s.element.look.values()).map(|(n, v)| format!("\"{n}\":{v}")).collect();
        format!("{{\"eye\":[{},{},{}],\"look_at\":[{},{},{}],\"look\":{{{}}}}}", e.x, e.y, e.z, a.x, a.y, a.z, look.join(","))
    });
    put(t.unwrap_or_default().into_bytes())
}
/// A preview picture at `life` (0..1), RGBA.
#[no_mangle]
pub extern "C" fn shot(life: f32, w: usize, h: usize, ss: usize) -> usize {
    put(with(|s| s.shot(life, w, h, ss, true).chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect()).unwrap_or_default())
}

fn settings(w: usize, h: usize, nx: usize, ny: usize, straight: bool, ground: bool) -> Settings {
    Settings { cell: [w, h], grid: [nx, ny], alpha: if straight { Alpha::Straight } else { Alpha::Premultiplied }, ground }
}
/// Frame a flipbook: three floats, or nothing when there is nothing to frame.
#[no_mangle]
pub extern "C" fn frame(w: usize, h: usize, nx: usize, ny: usize, ground: bool) -> usize {
    let f = with(|s| flipbook::frame(s, &settings(w, h, nx, ny, false, ground)).ok()).flatten();
    put(f.map(|f| [f.k, f.x, f.y].iter().flat_map(|v| v.to_le_bytes()).collect()).unwrap_or_default())
}
/// Picture `n` of a flipbook framed as (k, x, y), RGBA.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn cell(w: usize, h: usize, nx: usize, ny: usize, straight: bool, ground: bool, k: f32, x: f32, y: f32, n: usize) -> usize {
    put(with(|s| flipbook::cell(s, &settings(w, h, nx, ny, straight, ground), Framing { k, x, y }, n)).unwrap_or_default())
}
/// The flipbook's description, JSON.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn info(w: usize, h: usize, nx: usize, ny: usize, straight: bool, ground: bool, k: f32, x: f32, y: f32) -> usize {
    put(with(|s| flipbook::blank(s, settings(w, h, nx, ny, straight, ground), Framing { k, x, y }).json()).unwrap_or_default().into_bytes())
}
/// The built-in paths and elements, JSON: `{paths: [[name, settings]], elements: [[name, settings]]}`.
#[no_mangle]
pub extern "C" fn presets() -> usize {
    let list = |files: &[(&str, &str)]| -> Vec<_> { files.iter().map(|(n, t)| (n.to_string(), toml::from_str::<serde_json::Value>(t).unwrap_or_default())).collect() };
    put(serde_json::json!({ "paths": list(slashfx::presets::PATHS), "elements": list(slashfx::presets::ELEMENTS) }).to_string().into_bytes())
}
/// Pack the bytes put in with `room`, RGBA pixels, into a PNG. The page cannot do it: a canvas forgets the colour of
/// pixels that give light without covering anything.
#[no_mangle]
pub extern "C" fn png(w: u32, h: u32) -> usize {
    use image::ImageEncoder;
    let pixels = S.with_borrow_mut(|s| std::mem::take(&mut s.text));
    let mut file = vec![];
    let done = image::codecs::png::PngEncoder::new(&mut file).write_image(&pixels, w, h, image::ExtendedColorType::Rgba8);
    put(if done.is_ok() { file } else { vec![] })
}
