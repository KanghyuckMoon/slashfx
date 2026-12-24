//! Command line of slashfx. `slashfx help` lists what it does.
use anyhow::{bail, Context, Result};
use slashfx::{flipbook::{self, Alpha, Settings}, presets, render::{Report, PEAK}};
use std::path::PathBuf;

const HELP: &str = "slashfx - sword slash effects from two small settings files

  slashfx flipbook --element fire --path sweep --out DIR   sprite sheet with transparency for a game engine
      --cell 256 | 384x256      size of one picture (default 256)
      --grid 8x8                columns x rows (default 8x8)
      --alpha premultiplied | straight    how transparency is stored (default premultiplied)
      --ground                  include what lies flat on the floor
  slashfx render --element fire --path sweep --out DIR     preview pictures on a stage
      --anim                    also every frame at 30 fps
  slashfx check --element fire --path sweep                measure the effect, exit 1 on a fault
  slashfx list                                             built-in elements and paths

--element and --path take a built-in name or the name of a .toml file.";

struct Args { given: Vec<(String, String)> }
impl Args {
    fn new(args: &[String], valued: &[&str], flags: &[&str]) -> Result<Args> {
        let mut given = vec![];
        let mut i = args.iter();
        while let Some(a) = i.next() {
            let v = if flags.contains(&a.as_str()) { String::new() } else if valued.contains(&a.as_str()) { i.next().with_context(|| format!("{a} needs a value"))?.clone() } else { bail!("unknown option {a}\n\n{HELP}") };
            given.push((a.clone(), v));
        }
        Ok(Args { given })
    }
    fn get(&self, k: &str) -> Option<&str> { self.given.iter().rev().find(|g| g.0 == k).map(|g| g.1.as_str()) }
    fn need(&self, k: &str) -> Result<&str> { self.get(k).with_context(|| format!("{k} is missing\n\n{HELP}")) }
}
fn pair(s: &str, single: bool) -> Result<[usize; 2]> {
    let n: Option<Vec<usize>> = s.split('x').map(|v| v.parse().ok()).collect();
    match n.as_deref() { Some([a, b]) => Ok([*a, *b]), Some([a]) if single => Ok([*a, *a]), _ => bail!("cannot read size {s}") }
}
fn print(r: &Report) {
    let p = |v: f32| format!("{:.2}%", v * 100.0);
    println!("coverage  {}", r.coverage.map(p).join(" "));
    println!("cut off   {}\nwhite     {}\nhidden    player {} target {}\nrebound   {}\nmoving    {}", p(r.cut), p(r.white), p(r.hidden[0]), p(r.hidden[1]), p(r.rebound), p(r.moving));
    println!("result    {}", if r.faults.is_empty() { "ok".to_string() } else { format!("FAIL: {}", r.faults.join(", ")) });
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else { println!("{HELP}"); return Ok(()) };
    let (valued, flags): (&[&str], &[&str]) = match cmd.as_str() {
        "help" | "--help" | "-h" => { println!("{HELP}"); return Ok(()); }
        "list" => {
            let names = |l: &[(&str, &str)]| l.iter().map(|p| p.0).collect::<Vec<_>>().join(" ");
            println!("elements  {}\npaths     {}", names(presets::ELEMENTS), names(presets::PATHS));
            return Ok(());
        }
        "flipbook" => (&["--path", "--element", "--out", "--cell", "--grid", "--alpha"], &["--ground"]),
        "render" => (&["--path", "--element", "--out"], &["--anim"]),
        "check" => (&["--path", "--element"], &[]),
        _ => bail!("unknown command {cmd}\n\n{HELP}"),
    };
    let args = Args::new(&args[1..], valued, flags)?;
    let mut scene = slashfx::load(args.need("--path")?, args.need("--element")?)?;
    if cmd == "check" {
        let r = scene.check();
        print(&r);
        if !r.faults.is_empty() { std::process::exit(1); }
        return Ok(());
    }
    let out = PathBuf::from(args.need("--out")?);
    let save = |name: &str, d: &[u8], w: usize, h: usize, kind: image::ColorType| -> Result<()> {
        let p = out.join(name);
        image::save_buffer(&p, d, w as u32, h as u32, kind).with_context(|| format!("cannot write {}", p.display()))?;
        println!("{}", p.display());
        Ok(())
    };
    if cmd == "flipbook" {
        let mut s = Settings::default();
        if let Some(v) = args.get("--cell") { s.cell = pair(v, true)?; }
        if let Some(v) = args.get("--grid") { s.grid = pair(v, false)?; }
        s.alpha = match args.get("--alpha") { None | Some("premultiplied") => Alpha::Premultiplied, Some("straight") => Alpha::Straight, Some(v) => bail!("--alpha is premultiplied or straight, not {v}") };
        s.ground = args.get("--ground").is_some();
        let book = flipbook::make(&scene, s)?;
        std::fs::create_dir_all(&out)?;
        let [w, h] = book.size();
        save("flipbook.png", &book.rgba, w, h, image::ColorType::Rgba8)?;
        std::fs::write(out.join("flipbook.json"), book.json())?;
        println!("{}\n{}", out.join("flipbook.json").display(), book.json().trim_end());
        return Ok(());
    }
    std::fs::create_dir_all(&out)?;
    let (r, notes) = scene.correct();
    for n in notes { println!("corrected {n}"); }
    print(&r);
    let rgb = image::ColorType::Rgb8;
    save("sheet.png", &scene.sheet(800, 450, 2), 1600, 1350, rgb)?;
    save("peak.png", &scene.shot(PEAK, 1280, 720, 2, true), 1280, 720, rgb)?;
    if args.get("--anim").is_some() {
        std::fs::create_dir_all(out.join("anim"))?;
        let n = (scene.sweep.spec.life * 30.0).ceil() as usize + 3;
        for k in 0..n { save(&format!("anim/{k:03}.png"), &scene.shot(k as f32 / 30.0 / scene.sweep.spec.life, 1280, 720, 2, true), 1280, 720, rgb)?; }
    }
    Ok(())
}
