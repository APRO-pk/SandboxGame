# Heavy HUD plan

How the game reaches the "heavy, high-definition game HUD" look in the owner's
reference board, screen by screen, and how the two references that were **not**
on the original board get built.

Read this next to [VISUAL_REFERENCES.md](VISUAL_REFERENCES.md) (the board of 11
pictures and which screen takes each) and [ART_BIBLE.md](ART_BIBLE.md) (the rules
every frame is judged against). This page adds the two new references, a shared
widget kit, and a build order.

## The look is live 3D, not a backdrop (current direction)

The reference material (the orbital planner and spaceport HTML files, and the
diorama / Star Citizen / Mars-rover images) is **live real-time 3D with a HUD
projected over it**, not a flat panel over a still. The main screens are built
that way now, in the webview with Three.js (bundled by Vite, so it respects the
`'self'` CSP — no CDN), sharing `apps/desktop/ui/src/hud/three/stage.ts` for the
renderer/camera/controls, screen projection and the reduced-motion check:

| View | Scene | Reference |
| --- | --- | --- |
| `diorama` | Low-poly launch complex, 3-point lighting, rising cryo-steam, projected telemetry callouts | 12, 16 |
| `orbital` / `map` | Solar system: GLSL plasma sun, orbiting textured planets, asteroid belt, transfer arc, projected planet tags | 15 |
| `builder` | Craft on a turntable with part hotspots projected onto the geometry | 4, 7 |
| `rover` | Lander on displaced Martian terrain at dusk, selection brackets from the 3D bounding box | 17 |
| `title` | Craft orbiting a rotating planet in starfield space | 6 |
| `vitals` | Live orbiting globe (textured Earth, graticule, orbit ring, vessel marker) framed by flight instruments | control deck |
| `chem` | Live chemistry bench: burner (the real light), bubbling flask, condenser drip, gas cell, all driven by a heat sim with projected telemetry | chemistry apparatus |

Each derives its whole palette (planet/material textures included) from
`assets/tokens/colors.json`, keeps panels solid and chamfered (no glassmorphism),
takes glow only from real 3D lights, and gates all motion behind
`prefers-reduced-motion`. The earlier flat mock-ups stay reachable under `*_flat`
gallery keys.

**Still a styled dashboard:** the Classroom monitoring wall (`teacher`) — a grid
of many students, a dashboard by nature rather than one hero scene.

**In the app, on real data (so far):**

| Scene | Where | Fed by |
| --- | --- | --- |
| `orbital` | Worlds → Solar System → "3D view" | `world_solar`: each planet's real direction from the Sun on the chosen date, its mean orbit, and the Hohmann trip time and Δv from Earth to the picked planet. Distances squeezed on a log scale; planets not to size (both said on screen). |
| `rover` | Vehicles → Rover, above the profile chart | The live `vehicle` summary: the course profile to true scale, the rover's distance and tilt, the path driven, and speed, slope against its tip and grip limits, battery and gravity. |

Both load only when opened (their Three.js code is a separate chunk), and both
stay off while Low detail is on. The others are not mounted, on purpose: the
launchpad, builder and flight-deck scenes would draw a second 3D world over the
native wgpu one that already shows the real craft, doubling the GPU cost on the
school machines; the chemistry bench is already drawn by the pixel pass from
the real bench simulation; and the title scene has no data to show. Each can
replace or join its native view later, one at a time, if the native view is
retired there.

## What "heavy HUD" means here, within the rules

The look the owner wants — dense mission-control panels, segmented bars, radial
dials, orbit mini-maps, pitch ladders, blueprint line-art, big light numerals —
is reached **without breaking the classroom rules already in the repo**:

- **Tokens only.** Every colour comes from `assets/tokens/colors.json`
  (`--accent-*`, `--status-*`, `--text-*`). No new hex in a component.
- **Readable with blur off.** Panels keep a tinted backing; density never
  depends on a blur that may be absent.
- **Colour is never the only signal.** Every bar, dot and dial also carries a
  word or a number (Okabe-Ito palette, `prefers-reduced-motion` honoured).
- **Every effect is a measurement.** A glowing part is hot *because the sim says
  so*; a bar fills from a real reading; animation reads state and never writes it.
- **Motion is cheap and optional.** Idle shimmer, sweep lines and ticking
  numerals are CSS/`requestAnimationFrame` in the webview or whole-cell steps in
  the pixel pass — all suppressed under reduced-motion.

Density is bought with **more small, honest instruments per panel**, not with
decoration. That is the whole trick.

## Design guardrails — the "engine HUD", not a template

The look must read as an in-game cockpit, not a web dashboard or an
AI-generated landing page. These are hard rules for every heavy-HUD screen; the
Vitals cockpit (`hud/Vitals.svelte`) is built to all of them.

- **Diegetic, not a card grid.** Instruments hug the screen edges around a
  central subject (the craft, the globe, the bench). No tidy 2–3 column grid of
  equal cards; no "everything boxed in a card"; panels vary in size and purpose.
- **Sharp, not rounded.** Engine panels are chamfered (clipped corners) with a
  one-pixel edge and a solid dark fill — **not** translucent glassmorphism, not
  rounded-everything. Bars and status cells are flat squares, not pills.
- **Crisp, not glowing.** No blurry glow or halo behind the subject or the
  panels (this also keeps the art-bible rule that glow comes only from a real
  light in the 3D pass). Lines are one pixel and legible on their own.
- **Still by default.** No pulsing dots, no blinking, no decorative motion. The
  only movement is a sweep line or a value that changes because the sim changed,
  and all of it is suppressed under `prefers-reduced-motion`.
- **Honest readings.** Every number is a real quantity from the sim or a
  physically coherent telemetry value (e.g. a 302 km orbit really is ≈7.73 km/s
  and a ≈90 min period). No invented, impressive-looking stats.
- **Plain type.** One sans family (Noto Sans); no instrument-serif, no italic
  accent word, no mono "chip" labels as decoration. Labels are functional and
  few — a reading, not an eyebrow over every block.
- **No separator or badge tics.** No middot chains between words, no pill or
  badge above a heading, no coloured left stripe, no arrow on every control, no
  emoji or sparkle icons.

If a screen could be mistaken for a generic admin dashboard, it is wrong; rebuild
it around its subject.

## The reference look is a composite: 3D render + HUD overlay

Every picture on the board is a **real-time 3D scene with a HUD drawn over it** —
a craft, a building, a machine or a planet rendered with depth and light, then
leader-line callouts, side panels and gauges on top. The app already works this
way: the wgpu renderer (`crates/render`) draws the 3D world and the transparent
webview draws the HUD above it. So "the look" is two tracks, not one:

- **The HUD overlay** (this kit, in the webview). Built and shown over a real
  engine frame in `hud/FlightOverlay.svelte` (gallery `?view=overlay`): leader
  callouts on the craft's parts, a launch panel, a readout band and a dial over
  a rocket rendered by `crates/render`.
- **The 3D fidelity** (the renderer and art). The engine renders a **stylised**
  model on a grid floor (the art-bible choice: "closer to a polished model than
  to a photo"), not a photoreal one. Richer materials, lighting and model detail
  are a renderer/art effort tracked against the reference frames in
  `ART_BIBLE.md`; the HUD does not wait on it.

**Live leader anchors.** `Leaders` takes node positions in percent of the layer.
The renderer already projects part positions to screen space — `hud_frames`
writes them to `anchors.json`. Wiring the bridge to feed those projected points
(updated each frame) makes the callouts track parts as the camera moves, which
is the only piece between the static showcase and the live overlay.

## The shared heavy-HUD widget kit (`apps/desktop/ui/src/hud/`)

Most of the board is one of a dozen widgets reused at different scales. The kit
is the first thing to build because it unlocks every screen at once. Status
below is as of this plan.

| Widget | What it is | On the board | Status |
| --- | --- | --- | --- |
| `Frame` | Corner brackets + small-caps label around any group | 1, 2, 3, 4, 7, 9, 11 | **Built** (in `vehicles/`, to move to `hud/`) |
| `Readout` | Big light numeral + unit + status word | 1, 9, 11 | **Built** (in `vehicles/`) |
| `SegBar` | Segmented / dashed value bar, N of M lit | 1, 5, 9, Earth deck | **Built (new)** |
| `DotRow` | Row of status squares, each a word on hover | 1, Earth deck | **Built (new)** |
| `Dial` | Radial gauge / compass with a needle and a sweep | 2, 11, Earth deck | **Built (new)** |
| `Sparkline` | Tiny line chart under a reading | 1, 5, 9, Earth deck | **Built (new)** |
| `OrbitMini` | Small orbit diagram (sun/body + ellipse + marker) | 3, Earth deck | To build |
| `Leaders` | Labels on thin leader lines pointing at nodes on the model | 2, 3, 8 | **Built (new)** |
| `TickTape` | Vertical/horizontal numbered tape (speed, alt, heading) | 11 | **Built** (inside `Aircraft`, to extract) |
| `MiniMap` | Corner map with a position marker | 2, 11 | To build |
| `SelectBrackets` | Four corner handles around a picked 3D object | 2, 4, 7 | To build |
| `ContextMenu` | Small action list beside a selection (Go / Analyse / Zoom) | 2 | To build |
| `EventTable` | Compact time-stamped rows (what happened, when) | 1, 9 | Partly (flight recorder) |
| `Blueprint` | Craft as a line drawing, numbered callouts, big figures | 8 | To build |
| `MoonPhase` | Phase disc that tracks a real angle | Earth deck | To build |

Each widget is a small Svelte component with an ARIA role, a word/number as
well as a colour, and a `reduced` path. The first four signature ones (`SegBar`,
`DotRow`, `Dial`, `Sparkline`) and a composed **Vitals dashboard** ship with this
plan; see `apps/desktop/ui/src/hud/` and the gallery `?view=vitals`.

## The two references that were not on the board

### A. The animated chemistry apparatus (the GIF)

A Rube-Goldberg glassware rig: a burner heats a flask, vapour climbs a condenser,
coloured liquid drips through tubes into test-tubes, bubbles rise, a manometer
swings. It is **motion that means something** — exactly the art-bible line "every
effect is a measurement."

**Where it goes:** the chemistry bench (pixel pass, `crates/render/src/pixel.rs`),
inside the pixel-art lab room (board picture 10). It is not a new screen; it is
the bench made to *live*, driven by the chemistry sim in `crates/chem`.

**How it is built, within the pixel rules** (one art pixel per cell, light
computed, palette-snapped, whole-cell motion on the 1/60 s tick):

1. **Apparatus as cells, not a sprite.** Extend the bench scene so glassware
   (flask, condenser, tubes, test-tubes, manometer) is laid out as material cells
   using the existing `bench_glass`, `bench_metal`, `bench_water` ramps. No pasted
   bitmap — the "Not allowed" list forbids it.
2. **Fill levels and colour from the sim.** `crates/chem` already knows amounts,
   temperature and products. A liquid column's height = the amount in that vessel;
   its ramp = the substance (`bench_acid`, `bench_alkali`, `bench_water`,
   `bench_ethanol`, …). When a reaction runs, the colour cross-fades by snapping
   through the ramp.
3. **Bubbles and vapour as gas cells.** Gas production (a real rate from the
   tables) spawns cells that rise one whole cell per few ticks and fade at the
   top — the same gas-cell mechanic the methane-flame reference frame already
   specifies. Rate ∝ reaction rate, so a faster reaction bubbles harder.
4. **The flame is the light.** The burner is an emitter (like `FLAME` today); its
   intensity tracks the heat setting, and everything near it is lit from it, not
   painted. Turning the burner up literally brightens the rig.
5. **The condenser and drips.** A drip is a single bright `bench_water` cell that
   steps down the tube on the tick; drip interval ∝ condensation rate. The
   manometer needle is one column of cells whose height = pressure.
6. **Reduced-motion:** bubbles and drips freeze at representative positions; the
   fill levels and the lit flame still read as a still life.

**Why this and not a GIF:** a looping GIF would be decoration that disagrees with
the sim (and a pasted bitmap, which the rules forbid). Driving the same visual
from `crates/chem` keeps it honest *and* makes it a teaching instrument — the
student sees the reaction's rate, heat and products in the glassware itself.

**Smallest first step:** add a "distillation" bench scene (flask → condenser →
receiver) with sim-driven fill levels and rising gas cells, behind the existing
pixel pass. One scene proves the mechanic; the rest are data.

### B. The "Planet Earth Control Deck" infographic (1.webp)

A dense dashboard of vitals: segmented dashed bars, colour-coded dot matrices,
small orbit diagrams, a moon-phase disc, sine-wave strips, and big numerals with
tiny units. It is the purest statement of the "heavy HUD" density the owner wants.

**Where it goes:** a new **Vitals / Mission Control** overview, reusable in three
places:

- **Flight (rocket & aircraft):** a left rail of ship vitals beside the attitude
  view — hull temp, humidity, wind, day length, surface area, density, crew, core
  temp (the infographic's "ship vitals" panel is literally this).
- **Worlds:** a planet read-out when a body is selected in the Solar System —
  gravity, orbit velocity, rotation period, axial tilt, atmosphere mix, moon
  count and phase (the infographic *is* an Earth read-out).
- **Teacher dashboard:** the class's live "control deck" — one tile per student
  craft, each a mini vitals strip.

**How it is built:** as a **diegetic cockpit**, not a dashboard — the globe/orbit
view sits in the centre and the instruments hug the edges (left rail: flight
numerals + `SegBar`; right rail: `DotRow` + `Sparkline`; bottom band: secondary
readouts; corner: `Dial`). Engine-style chamfered panels, crisp lines, honest
telemetry, following the guardrails above. It is composition over the shared
kit, no new rendering. The first version (`hud/Vitals.svelte`, gallery
`?view=vitals`) ships with this plan as the proof.

## Built screens (gallery views)

The engine-HUD look is now carried across every pillar of the app as showcase
screens in the gallery, each built from the shared kit and chrome (`hud/Screen`,
`hud/Bezel`) and, where it has a subject, composited over a real frame from the
wgpu renderer. Open with `gallery.html?view=<name>`:

| View | Pillar | Reference | What it shows |
| --- | --- | --- | --- |
| `title` | Title | 6 | Space scene, thin-line menu, no boxes |
| `builder` | Build | 4, 7 | Craft on the pad, part palette, round hotspots, stats, corner actions |
| `overlay` | Fly | 2, 8 | Rocket on the pad with leader callouts, launch panel, readout band, dial |
| `vitals` | Fly / Worlds | B | Mission-control cockpit: orbit view, flight rail, systems, attitude |
| `map` | Worlds | 3 | Orbits, labelled bodies, route list, filter list, timeline |
| `rover` | Vehicles | 2, 10 | Ground view: selection brackets, context menu, mini-map, camera dial |
| `teacher` | Classroom | 1, 5, 9 | Class wall of craft tiles, summary dials, activity table |

These are the design of each screen. Wiring them to live data and into the
production screens (Vehicles, Worlds, Game, Class) is the next step — each swaps
its sample constants for the `world/bridge` feeds the production screens already
use, and the backdrop for the live wgpu frame. The chemistry bench stays pixel
art (reference A / 10) and is its own track.

## The board, re-checked against what is actually built

Correcting the "Status" column of VISUAL_REFERENCES.md with the current code:

| # | Reference | Screen | Status now |
| --- | --- | --- | --- |
| 1 | Factory / launch digital-twin dashboard | Teacher dashboard, pad view | Explore `Industry` exists; needs the kit's SegBar/DotRow/EventTable density |
| 2 | Rover app: handles, context menu, mini-map, camera dial, readings row | Ground vehicles, any selection | Rover readings exist; **SelectBrackets, ContextMenu, MiniMap, Dial** to build |
| 3 | Star-system route planner | Map / Solar System | `SolarSystem` exists; needs **OrbitMini/LeaderLabel**, filter list, timeline |
| 4, 7 | Ship designer: palette, hotspots, stats, corner actions | Builder | Backdrop + stats exist; **hotspots, Blueprint** to build |
| 5 | Warehouse robots: schematic paths, charts, picture cards | Template picker, library | Cards exist; **schematic-path + chart panels** to build |
| 6 | Calm 3D space main menu, thin-line buttons | Title screen | To build (3D scene) |
| 8 | Rocket cutaway, numbered callouts, huge figures | Builder "Blueprint", codex | **Blueprint** widget to build |
| 9 | Equipment monitoring: big numerals, event table, sparkline | Flight recorder, "what broke" | Partly; restyle with `Readout`/`Sparkline`/`EventTable` |
| 10 | Pixel-art science lab room | Chemistry lab | Pixel pass exists; **lab room around bench** to build |
| 11 | Airliner flight display: pitch ladder, tapes, compass | Flight HUD | **Built** in `vehicles/Aircraft`; extract `TickTape`/`Dial` to kit |
| A | Animated chemistry apparatus (GIF) | Chemistry bench | New — see §A above |
| B | Planet control-deck infographic | Vitals / Mission Control | New — kit + `Vitals.svelte` shipped; wire into flight/worlds/teacher |

## Build order

1. **Kit first.** Finish the shared widgets: ship `SegBar`, `DotRow`, `Dial`,
   `Sparkline` (done); then `OrbitMini`, `LeaderLabel`, extract `TickTape`/`Dial`
   from `Aircraft`, `MiniMap`, `SelectBrackets`, `ContextMenu`, `Blueprint`,
   `MoonPhase`, `EventTable`. Each lands in the gallery with a visual test.
2. **Vitals dashboard** (ref B) wired into flight, worlds and teacher.
3. **Builder** hotspots + Blueprint view (refs 4, 7, 8).
4. **Map view** leader labels, filter list, timeline (ref 3).
5. **Selection kit** brackets + context menu + mini-map + camera dial (ref 2),
   shared by every 3D view.
6. **Chemistry apparatus** distillation scene, then more reactions (ref A, 10).
7. **Title screen** 3D space scene (ref 6).
8. **Digital-twin dashboards** density pass (refs 1, 5, 9).

Each step is a self-contained PR that lands a widget or a screen, keeps the token
and accessibility tests green, and adds a gallery frame so the look is reviewed
against the board.
