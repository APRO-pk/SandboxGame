# Phase 1 spike results

The spike answers one question: does the stack hold? Each test below was run in the
cloud build container (4-core Xeon at 2.3 GHz, no GPU, so wgpu used Mesa's llvmpipe
software renderer through OpenGL). CI repeats the simulation tests on Windows x64,
macOS ARM, macOS Intel and Linux x64 on every push.

Two checks can only happen on your laptop. They are listed at the end.

## Results

| Test | Result | Where |
| --- | --- | --- |
| Same flight gives the same numbers every run | Pass. 10,000 ticks of the scripted ascent end on hash `6977036e0321cb2b`, pinned in a test | `crates/core/src/rocket.rs` |
| Replays verify | Pass. The golden replay (10,000 ticks, 34 checkpoints, 101 KB) verifies in the app's code and in the server | `assets/replays/golden_ascent.json`, `tools/replaycheck`, `crates/server` |
| Replays match across systems | Checked by CI: each runner records a replay, then every runner verifies all four | `.github/workflows/ci.yml`, job `cross-replay` |
| Rails orbits stay put under time warp | Pass. A month at 100,000x stays on the 300 km orbit; period 90 to 91 minutes; back at the start after 1, 10 and 1000 orbits; bits pinned | `crates/orbits/src/lib.rs` |
| Handover from rails to physics | Pass. Within 50 m after 60 s | same |
| 500-part rocket at 60 steps a second | See the physics table | `spikes/physics` |
| ECS | hecs and bevy_ecs give the same result hash; hecs is faster with 5 crates against 61 | `spikes/physics/src/ecs.rs` |
| Build animation: seek gives the same picture as play | Pass, with the last frame equal to the loaded craft, no floating parts, sounds only going forward, and reduced motion | `crates/render/src/assembly.rs` |
| Pixel pass on the GPU | Pass. 0 cells differ from the CPU reference; every colour is on the palette | `crates/render/src/pixel.rs`, `docs/spike/pixel_bench.png` |
| 3D world with floating origin, picking and screen anchors | Pass. The six HUD test frames render; picking and projection tests pass | `crates/render/src/world.rs`, `crates/render/src/demo.rs` |
| Glass panels readable over the world | Pass over all six frames, with blur on and off | `docs/spike/hud_frames.png` |
| World drawn in the app window | Pass on Linux: the window shows the rocket on the pad | `docs/spike/linux_window.png` |
| Panels on top of the world in the app window | Not visible on Linux (see below). Needs your laptop | `apps/desktop/src-tauri/src/lib.rs` |

### Physics, 500 parts, release build

| Option | Mean step | Slowest step | Stretch of the stack |
| --- | --- | --- | --- |
| rapier, impulse joints | 1.7 ms (10% of the 16.7 ms budget) | 3.6 ms | 43 m standing, 943 m under thrust: unusable for a craft |
| rapier, multibody joints | 3.2 ms after setup | 2.4 s on the first step (setup), then 6.5 ms | 0 m |
| Custom rigid assembly with joint loads | 0.3 µs | n/a | 0 m by construction |

### 3D world frame times (llvmpipe, software, 1280 x 720)

| Frame | Without blur | With blur |
| --- | --- | --- |
| Launch pad | 8 ms | 15 ms |
| Space at 300 km | 10 ms | 16 to 18 ms |
| Close to the rocket | 9 ms | 13 to 15 ms |

These are on a CPU renderer. Any real GPU, including integrated graphics, should be
far faster; your laptop gives the real number in the frame rate panel.

## What the app does now

`apps/desktop` opens a window and draws the world in it on its own thread:

1. The rocket builds itself part by part over 4 seconds (the build clock).
2. **Launch** in the Build panel starts the scripted ascent at 60 steps a second; the
   camera follows the rocket and switches to space above 100 km.
3. Clicking empty space picks the part under the mouse; the **Inspector** panel
   follows it on screen every frame.
4. **Blur on/off** switches the wgpu blur under the panels. The panels stay readable
   either way.
5. The **Flight** panel shows phase, altitude, speed and frame rate.

## What the spike found

- **Linux window: panels hidden under the world.** On Linux the GL surface covers the
  webview, so only the world is visible. The webview still runs (it reports its panel
  rectangles to Rust). On Windows the webview is a separate layer on top of the
  window, which is the layout the stack doc assumes, so this is expected to work
  there. If it does not, the fallback in the plan is a second, borderless window.
- **Tauri on Linux opens a new X display connection on every request**, which wgpu
  rejects. The app caches one handle. This is the only `unsafe` line in the project,
  allowed in the desktop crate only, with the reason written next to it.
- **rapier's joints cannot hold a rocket together.** Impulse joints stretch; multibody
  joints hold but cost 6.5 ms a step and 2.4 s to set up.

## Decisions

| Decision | Choice | Why |
| --- | --- | --- |
| Physics | Custom rigid assembly for intact craft; rapier (with enhanced determinism) only for contacts and debris | Rapier's joints stretch or are too slow; the assembly is exact and nearly free |
| ECS | hecs | Same results, faster, 5 crates instead of 61 |
| Glass | Tinted panels that are readable alone, with the wgpu blur under them on by default and a switch to turn it off | The tint passes on every test frame; blur costs a few ms on a CPU renderer only |
| UI framework | Keep Svelte 5 | Panel updates every frame worked with no trouble; no reason in the spike to switch |
| Floating origin | Positions camera-relative in f64 on the CPU, f32 on the GPU | The rocket at 300 km renders as cleanly as on the pad |

## Check on your laptop

These close phase 1. Both need a real screen.

```bash
cd apps/desktop/ui && npm install && npx tauri dev
```

- [ ] The glass panels show on top of the 3D world (Build, Flight, and the Inspector after a click).
- [ ] The rocket builds, **Launch** works, and the Flight panel shows 30 fps or more.
