# Settings

A slash is two files: a **path** (where the blade goes) and an **element** (what it is made of). Any path works with any
element. Copy one from [`paths/`](../paths) or [`elements/`](../elements), change it and pass its file name:

    slashfx render --path my_path.toml --element my_element.toml --out out

`render` writes `sheet.png` (six moments), `peak.png` and with `--anim` 30 fps frames. It first measures small pictures
and fixes what it can by rule (pulls the camera back, lowers emission or coverage) and says so.
`check` only reports, and exits 1 on a fault: empty moment, cut off by the picture edge, burnt white,
player or target hidden, brightness coming back after the peak, nothing moving near the end.
`flipbook` applies no corrections and frames the picture on the effect itself.

## Path file

    swing = 0.34              # seconds from first key to last (> 0)
    life = 1.10               # seconds until nothing is left (> swing)
    hit = 0.60                # path fraction where the blade meets the target (0.05..0.95)
    player = [0.0, 0.0, 0.7]  # foot positions, metres, y is up
    target = [1.15, 0.0, -1.0]
    # optional fixed view; leave it out and the camera picks its own (see below)
    [camera]
    eye = [-1.6, 6.3, 9.3]
    look_at = [0.15, 1.2, -0.1]
    [[key]]                   # two or more, evenly spaced in path fraction, smoothly interpolated
    base = [x, y, z]          # grip end of the blade
    tip  = [x, y, z]          # tip of the blade

The camera looks towards -z from above, +x is screen right. All sizes scale with the mean blade length.
Use 5 to 17 keys; keep the blade length roughly constant and keep keys above the floor.
The target should be within reach of the blade at `hit`.

What the program decides from the path:
- Camera (without `[camera]`): from behind the player and above (20 to 44 degrees up, at most 60 degrees to
  either side), the angle that shows most of the swept surface without the player covering the target.
- Where the blade would be seen nearly edge-on, the width of the stroke is rolled towards the camera.
- Floor: the longer and lower the blade runs, the larger and stronger the floor layer; a high swing leaves
  only a small mark under the hit.
- A rolling crest (fluid, heavy elements) appears only on roughly level swings.

## Element file

    name = "frost"
    [traits]                  # all seven are required
    solidity = 0.9
    fluidity = 0.1
    energy = 0.3
    weight = 0.3
    sharpness = 0.9
    glow = 0.5
    turbulence = 0.2
    [colours]                 # "#rrggbb"; only body is required
    body = ["#9fd8ff", "#dff4ff", "#6aa8f0"]
    dark = "#20345c"
    edge = "#bfe6ff"
    core = "#ffffff"
    floor = "#5a90d0"

| trait | range | what it does |
|---|---|---|
| solidity | 0..1 | above 0.5 the body is faceted glass or ice with shards and chips; kills drops and sheet |
| fluidity | 0..1 | above 0.5 a streaked sheet, splashes, round drops, a floor swirl, a rolling crest |
| energy | 0..1 | above 0.6 a bundle of light lines with S-shaped crossings, sparks, needle star, darker stage |
| weight | -1..1 | gravity on loose pieces: +1 falls hard, 0 floats, negative rises; rising blunt matter makes big bubbles |
| sharpness | 0..1 | pointed, crisp edge lines, jagged lines versus round knobs and soft edges |
| glow | 0..1 | light given off; below 0.5 lines are inked dark and dim turbulent matter turns to smoke |
| turbulence | 0..1 | ragged edges, curling pieces, lobed viscous bulges (when blunt), smoke wisps |

Matter that glows, churns and rises burns: when glow x turbulence is above 0.5 and weight is below -0.25 the body
is flame (tongues, loose licks, embers, smoke) and the sheet, drops and floor swirl switch off. Between 0.4 and 0.5
the two bodies mix, which looks like neither: stay out of that band. For flame the `body` colours are read as
temperature, darkest coolest, whatever their order, so give a dark, a middle and a light one.

Colours: `body` is spread from the start of the swing to its end, so several entries give a hue shift
(four or more also turn on rainbow drift in facets and edges). `dark` is the shadow side; keep it much
darker than `body`, since brightness only reads beside it. `core` is for flashes, foam and line centres,
near white with a tint. `edge` colours rims and sparks. `floor` colours the floor.
Defaults: dark = 8% of body, edge and core = body mixed towards white, floor = 70% of body.

## Choosing traits for a new element

1. Pick ONE dominant matter and set it high, the other two low: solid (crystal),
   fluid (water, venom, living smoke) or energy (light).
2. weight: water 0.85, crystal 0.45, light 0.15, venom -0.3, fire -0.5, smoke -0.6.
3. sharpness: crystal 0.95, light 0.85, smoke 0.6, water 0.3, venom 0.2.
4. glow: light 1.0, fire 0.85, crystal 0.65, water 0.45, venom 0.4, shadow 0.2. Below 0.45 the sheet gets a bright
   rim and a lifted middle tone so it reads on a dark floor.
5. turbulence: clean cuts 0.2, water 0.5, venom 0.85, fire 0.85, smoke 0.95.
6. Choose body hues first, then a dark that is clearly darker, then a near-white core.

## Overrides (rarely needed)

A `[layers]` table may set any derived value by name, for example `shards = 0.5` or `gravity = -1.0`:
facets sheet lines burn edges shards splash droplets sparks wisps glints haze star flash ring swirl pool dim
aura crest emission opacity (amounts, usually 0..1), gravity drag spread curl jagged (motion and shape),
break_start break_span (breakup wave, in reference seconds where the swing lasts 0.34 and life 1.10),
iridescence. Unknown names are an error. Fix a bad look in the traits first.
