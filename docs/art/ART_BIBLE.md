# Art bible

Status: phase 0 draft. The five reference frames below are written specifications.
Images of them are made in phase 1 and 2 and replace each description's "to make" line.

## The look in one line

Mission control over a stylised world: clean stylised 3D on a grid floor against dark
slate and navy, thin-line glass panels with corner brackets, leader-line labels and big
light numerals, and a bright pixel-art lab for chemistry. Closer to a polished model
than to a photo. Every effect on screen is also a measurement.

The owner's reference board, and which screen takes what from it, is in
[VISUAL_REFERENCES.md](VISUAL_REFERENCES.md).

## Three visual systems, one palette

| System | Share | Used for | Rules from |
| --- | --- | --- | --- |
| Stylised 3D (wgpu) | Most of the game | Builder, pad, flight, map view, planets, replays, structures | animate-3d-construction skill |
| Glass HUD (webview) | Always on, over the 3D view | Toolbar, inspector, gauges, graphs, tier panels | design-glass-game-hud skill |
| Pixel art | Small and fixed | Chemistry bench and the lab room round it (scale ladder rungs 1 and 2), mission cards, codex art, posters | pixelcore skill |

All colours come from `assets/tokens/colors.json`. Nothing in the game uses a colour
that is not a token. The Rust renderer reads it through `crates/tokens`, the panels
through the generated `tokens.css`, and pixel art through
`tools/pixelcore/export-palette.mjs`.

## Reference frames

Each frame is the target that its system is judged against at phase gates.

### 1. The template rocket on the pad, noon

- **System:** 3D.
- **Shows:** the starter rocket in white paint with an orange accent band, standing on
  a grey pad by a sandy coast, sky blue overhead. Camera at the `pad_bright_noon` test frame.
- **Ramps:** `paint_white`, `paint_accent`, `ground_pad`, `sand_coast`, `sky_day`, `aluminium`.
- **Proves:** bold silhouettes, material differences visible at a glance (aluminium
  tank against composite fins), and readable glass over the brightest scene.
- **To make:** phase 2, once the 3D pass renders.

### 2. Lift-off at dusk

- **System:** 3D.
- **Shows:** the same rocket a second after lift-off, low sun, long shadows, an orange
  kerosene plume lighting the pad.
- **Ramps:** `sky_dusk`, `plume_kerolox`, `ground_pad`.
- **Proves:** the plume colour comes from the propellant (the chemistry tables pick the
  ramp), and a light effect is a measurement, not decoration.
- **To make:** phase 3.

### 3. Orbit over the night side

- **System:** 3D and glass.
- **Shows:** the vessel at 300 km, the planet's terminator below, the orbit line in the
  map view, with the staging panel and gauges open.
- **Ramps:** `space`, `sky_day` for the limb, glass `panel` with `text.on_panel`.
- **Proves:** the HUD reads over black space; the orbit line and gauges use accent
  tokens, not new colours.
- **To make:** phase 3.

### 4. Mid-assembly, build clock at 0.5

- **System:** 3D build animation.
- **Shows:** the rocket assembled from the engine up to the first tank, the second tank
  settling down the stack axis, temporary scaffolding beside it.
- **Proves:** the build order follows what holds what up, nothing floats, and the
  scaffolding is clearly temporary.
- **To make:** phase 2, with the assembly module.

### 5. The chemistry bench: methane burning

- **System:** pixel art.
- **Shows:** a 320 × 180 bench at a whole-number scale, a burner with a blue methane
  flame lighting the bench and glassware, products rising as gas cells.
- **Ramps:** `flame_bench`, `plume_methalox`, `steel`, `ceramic_tile`.
- **Proves:** one art pixel per screen pixel, light computed from the flame (the
  `light` view alone shows the bench), sparks under 0.15 % of the frame, palette-snapped.
- **To make:** phase 1, as the pixelcore reference for the wgpu pixel pass.

## Not allowed

- Copying any existing game's ships, characters, parts, logos or look. All characters,
  mascots and designs are original.
- Painted shading on pixel art, sprite sheets or pasted bitmaps in the pixel pass.
- Shading or highlights baked into 3D textures that would disagree with the sun.
- Colours outside the token file.
- A drawn glow or halo: glow comes from bloom on a real light.
- Visual effects that change the simulation. Rendering reads state and never writes it.
- Glass panels that rely on blur to be readable: they must pass with blur off.
- Mixed pixel scales, or pixel art drawn at a non-whole-number scale.
