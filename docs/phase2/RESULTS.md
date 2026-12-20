# Phase 2: foundations

> Later change: Urdu was removed from the app (commit b48f861). The app is English
> only; the Urdu lines below describe this phase as it was built.

Phase 2 builds the parts every later phase stands on: the simulation core,
orbits, chemistry tables, file formats, the renderer, the shell and the glass
kit. Everything here runs in CI on every push.

## The gate

| Check | Result | Where |
| --- | --- | --- |
| The scripted flight reaches a 300 km orbit headless | 290 × 299 km after 40,000 steps, 457 kg of propellant left; holds 285–305 km for two more orbits | `crates/core/src/rocket.rs` tests |
| Same final hash on all four CI runners | Pinned hash `575fb5e6aee6c4c6`; each runner also re-runs the other three runners' replays | `golden_hash_in_orbit`, CI `cross-replay` job |
| The same flight in the window | The sim thread steps the same `World` at 60 Hz; the render thread draws it | `apps/desktop/src-tauri/src/lib.rs` |
| Inside the criterion budgets | One step 53 ns (budget 2,000 ns); flight to orbit 2.5 ms (budget 60 ms) | `crates/core/benches/budgets.json`, CI step |
| No allocation inside the step | 0 allocations over 40,000 steps | `crates/core/tests/no_alloc.rs` |
| The last build frame matches a normally loaded rocket | Pixel for pixel, with shadows and in low detail, at noon and dusk; picking matches on a grid | `crates/render/tests/gate.rs` |

![The six HUD test frames with shadows: pad, close-up and orbit, at noon and dusk](world_frames.png)

## What was built

### Simulation core (`crates/core`)

- Fixed 1/60 s step, `det_math` for every transcendental function, the seeded
  SplitMix64 generator, and a run that stops as `Failed` the moment a number
  stops being finite.
- Guidance that flies the two-stage rocket to orbit: pitch over, stage, raise
  the high point, coast, circularise. Used by the tests, the replays and the app.

### Orbits (`crates/orbits`)

- Elliptic and hyperbolic orbits on rails, with Kepler's equation solved in both.
- A compact Earth–Moon system: the Moon on its own orbit, spheres of influence
  (about 66,000 km for the Moon), and a craft on rails that changes body when it
  crosses one, found by bisection on a fixed time grid.
- Moving a craft between rails and absolute position and velocity keeps the
  state to the bit, which is what a rails–physics handover needs. The flight
  sim itself still flies on physics only; switching to rails in flight comes
  with time warp in phase 3.

### Chemistry tables (`tools/tablegen`, `crates/chem`)

- Cantera 3.2.0 (BSD-3-Clause; licence checked first) computes shifting
  equilibrium rocket performance for four propellant pairs over chamber
  pressure, mixture ratio and area ratio. Specific impulse agrees with Sutton's
  table 5-5 within 1.5 % for every pair.
- The table ships as `assets/chem/propellants.json`; `chem` loads it at start
  and interpolates. Licences and the accuracy table: `docs/licences/chemistry.md`.

### File formats (`crates/formats`)

- Craft, mission and replay files, each with a format name and a schema number.
  A newer schema is refused with a clear message.
- Size limits are enforced when reading: a craft is at most 200 KB and 1,000
  parts, a replay at most 2 MB. The golden replay of the flight to orbit is
  188 KB.

### Renderer (`crates/render`)

- Floating origin, reversed-Z depth and instanced drawing (from the spike).
- Sun shadows (2048 map, 3 × 3 filtering), a shine value per material, sky
  colours that follow altitude and sun height, and a low-detail mode with no
  shadows and no blur.
- Drawing between sim steps: the renderer keeps the last two states and draws
  one step behind, so motion is smooth and never runs ahead of the sim.
- Build animation: parts arrive in the order that holds them up, with
  scaffolding and dust; a swapped part never leaves a hole. Seek tests at 0.25,
  0.5 and one frame before the end, at 30 and 60 fps, and after a cancel.

### Shell (`apps/desktop/src-tauri`)

- Three threads: the sim at a fixed 60 Hz, the renderer, and autosave.
- Files: crafts are saved and loaded only in `Documents/Sandbox` (or the app's
  own data folder if there is no Documents folder). A name can never be a
  path. Every craft is checked before it is written and after it is read, and
  written to a temporary file first, so a crash never leaves half a file.
- Autosave every 5 seconds, only when the craft changed.
- The capability file allows the app's ten commands and listening to events,
  nothing else: no shell, file system, network, window or app plugins.

### IPC

- Every command takes one typed argument. `ui/src/generated/ipc.ts` is
  generated from the Rust types with ts-rs; a wrong command name or argument
  is a type error in the panels.
- A test fails if the generated file is stale, if a command is missing from
  the handler list, or if the capability allows anything extra.
- The flight summary is sent 20 times a second; only the inspector anchor is
  sent every frame.

### Glass kit (`apps/desktop/ui/src/glass`)

Panel, Button, Toolbar, Gauge, List, Tooltip, TierRow (the material picker)
and Inspector. Each has visible keyboard focus, a disabled state and a
right-to-left layout for Urdu. Noto Sans and Noto Nastaliq Urdu are bundled
(SIL OFL), so the app needs no internet and looks the same everywhere.

- The camera orbits the rocket (drag on empty space, wheel to zoom). The
  inspector follows its part from every side; when the part is behind another
  one, the inspector says so instead of pointing at the wrong thing.
- Colour is never the only signal: statuses and material changes are also
  written as words and signs.

![The glass kit over two HUD frames, in English and in Urdu](glass_gallery.png)

### Visual tests (`apps/desktop/ui/tests`)

- A gallery page shows every component in every state. Playwright screenshots
  it over the six HUD frames in English and Urdu and compares against the
  approved baselines; a changed screenshot fails until it is approved with
  `npm run test:visual:approve`.
- Every piece of text is checked for 4.5:1 contrast against the glass over the
  real frame pixels, with no blur (the worst case). This found the status
  colours at 4.1–4.4:1 over bright sky; the tokens are now lighter on the dark
  glass and darker on the light panel, and the token test requires 4.5:1.

## Different from the plan

- **Screenshot tests run on Linux, not Windows.** The baselines are made in the
  Linux build container, and Windows draws text differently, so a Windows
  baseline would have to be made on Windows. With the fonts bundled, the Linux
  baselines hold on any Linux runner.
- **The build clock is tested by numbers and by the final-frame pixel test**,
  not by screenshots at each seek time.
- **The GPU tests skip on CI runners with no graphics adapter.** They run
  wherever there is one, including software rendering.

## Checks on your laptop

Run the app (one command per line in PowerShell):

```
cd apps\desktop\ui
npm install
npx tauri dev
```

1. The rocket builds itself with scaffolding and dust, then **Launch** lights up.
2. After **Launch**, the Flight panel climbs to an orbit low point above 140 km
   (shown as Good).
3. Drag on empty space to turn the view, and use the wheel to zoom. Click a
   part: the Inspector follows it while you turn the view.
4. Type a name in **Crafts** and press **Save**; it appears in the list, and
   clicking it loads it. The folder is `Documents\Sandbox`.
5. The Frame rate gauge stays at 30 fps or more with **Low detail** off.

The two phase 1 checks (the panels show over the world; 30 fps or more) are
part of the same run.
