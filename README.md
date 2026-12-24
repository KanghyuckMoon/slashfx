<p align="center"><a href="https://moonswork.stream/slash-lab/#en"><img src="docs/slashfx.webp" width="100%" alt="The same spinning slash in fire, water, lightning, crystal, light and shadow"></a></p>

<p align="center"><a href="https://moonswork.stream/slash-lab/#en"><img src="docs/try.svg" height="56" alt="Try it in your browser"></a></p>
<p align="center">Nothing to install. <a href="https://moonswork.stream/slash-lab/#en">English</a> · <a href="https://moonswork.stream/slash-lab/#ko">한국어</a> · <a href="https://moonswork.stream/slash-lab/#ja">日本語</a> · <a href="https://moonswork.stream/slash-lab/#zh">简体中文</a> · <a href="https://moonswork.stream/slash-lab/#zh-tw">繁體中文</a></p>

# slashfx

**Sword slash effects from a few numbers. Fire, water, lightning, crystal, or one you make up.**

You say where the blade goes and what it is made of. slashfx draws the whole effect in code, with no textures and no
Blender scene, and hands you a transparent sprite sheet (a flipbook) for **Unity, Godot** or anything else that can
play one.

```
slashfx flipbook --element fire --path spin --out my_slash
```

<p align="center"><img src="docs/flipbook.jpg" width="100%" alt="A flipbook sheet laid over a dark background"></p>

## Make your own element

This is all of `fire`:

```toml
name = "fire"
[traits]
solidity = 0.0      # glass and ice, shards
fluidity = 0.7      # sheets of liquid, splashes, drops
energy = 0.35       # lines of light, sparks
weight = -0.5       # pieces fall (+) or rise (-)
sharpness = 0.6     # pointed or round
glow = 0.85
turbulence = 0.85   # ragged edges, smoke
[colours]
body = ["#c8280a", "#ff6a10", "#ffb428"]
dark = "#3a0a04"
edge = "#ff8a20"
core = "#fff0b8"
floor = "#e04a10"
```

There is no "fire" switch in the program. Matter that glows, churns and rises burns; matter that is heavy and flows
breaks into spray; light that is sharp and restless forks into lightning. Change the colours and you have blue fire,
change the traits and you have something new.

A path is a list of blade positions, so it can come from your own sword animation.
[All settings](docs/settings.md)

Built in: elements `fire water lightning crystal light poison shadow`, paths `sweep spin rising falling overhead`.

## Try it in a browser

[**moonswork.stream/slash-lab**](https://moonswork.stream/slash-lab/#en) has a slider for every setting, draws while you drag and saves the flipbook as a zip.
All the drawing happens on your own machine. The page itself is in [`web`](web).

## Install

With [Rust](https://rustup.rs) 1.87 or newer:

```
git clone https://github.com/KanghyuckMoon/slashfx
cd slashfx
cargo install --path .
```

It runs on the CPU. One flipbook takes from a few seconds to half a minute.

## Use it in your engine

`flipbook` writes `flipbook.png` and `flipbook.json` (grid, frames per second, size in metres, where the player stands,
when the blade hits). The scripts below read both.

| | |
|---|---|
| **Godot 4** | Copy the two files from [`engines/godot`](engines/godot) and your flipbook into the project. Select the PNG, and in the Import tab **turn off Process > Fix Alpha Border**, then Reimport (left on, it puts blocky fringes round every glow). Add a `SlashFlipbook` node, set `sheet` and `info`, call `play()`. |
| **Unity** | Copy the two files from [`engines/unity`](engines/unity) and your flipbook into Assets. In the PNG's import settings set *Non-Power of 2* to None, *Max Size* to at least the sheet's size and *Compression* to High Quality (the defaults shrink and blur it), and leave *Alpha Is Transparency* off. Add `SlashFlipbook` to an empty object, set `sheet` and `info`, call `Play()`. |
| **Anything else** | Blend `One, OneMinusSrcAlpha` (premultiplied alpha). If you can only have ordinary alpha blending, make the sheet with `--alpha straight`. |

Options worth knowing: `--cell 384x256` for wide slashes, `--grid 8x4` for a smaller sheet, `--ground` to keep scorch
marks and light pools on the floor.

**What a flipbook cannot do:** it is a picture from one direction, by default from behind the player and above. For another view,
put a `[camera]` in the path file. It does not light your scene either, so add a short point light at `hit_seconds`.

## How it works

A small software renderer written in Rust. About a dozen layers (body, smoke, sparks, spray, the hit...) read their
amounts from the traits and place themselves on the surface the blade sweeps. Each frame is drawn once over black and
once over dark grey; the difference tells how much of the background still shows, so glass, smoke and pure light all get
the right transparency from one rule.

Built together with [Claude](https://claude.com/claude-code).

## Licence

[MIT](LICENSE). Use it and what you make with it in anything, commercial games included.
