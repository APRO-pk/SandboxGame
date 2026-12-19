# Sandbox stack: Rust core, Tauri shell, built to be fast

Status: proposal for the build team. It is the technical companion to the concept doc "Sandbox concept: a physics and chemistry creation game". Numbers marked (target) are proposals to confirm on the Bahria pilot machines. Facts about Tauri, WebView2, WebKitGTK and WebGPU come from the sources listed at the end.

## 1. Decision

1. **Rust runs everything that must be fast or exact:** the simulation, physics, orbits, chemistry tables, replay recorder, file formats, the marking server and the renderer.
2. **Tauri 2 is the desktop shell, not the game engine.** It gives the window, installer, file access, permissions, updates and the link to the school server.
3. **The world is drawn by native wgpu in the Rust process,** not inside the webview. The webview draws only the panels around it: part palette, goal editor, notebook, teacher dashboard, HUD.
4. **The UI panels are TypeScript with a small framework (Svelte or Solid).** If the team wants one language only, Leptos is the all-Rust alternative. Decide at the end of the spike in section 13.
5. **The same Rust core compiles to WASM** for a browser build, and runs inside a server binary that re-plays student replays to verify marks.
6. This matches the Rust and Tauri stack already used for APRO Works, so crates such as units, orbital maths and plotting can be shared where they fit.

## 2. Architecture

```
+-------------------------------------------------------------------+
|  Tauri 2 shell (Rust)                                             |
|  window, file dialogs, permissions, updater, offline pack store   |
|                                                                   |
|  +------------------------+        +----------------------------+ |
|  | Render surface         |        | Webview UI (TypeScript)    | |
|  | wgpu, native           | <----- | panels, editors, HUD       | |
|  | draws the world        | small  | no world drawing here      | |
|  +-----------^------------+ msgs   +-------------^--------------+ |
|              |                                   |                |
|  +-----------+-----------------------------------+--------------+ |
|  | sandbox-core (Rust library: no UI, no file or network I/O)    | |
|  | sim thread: rails + full physics + chemistry tables           | |
|  | fixed 1/60 s step, deterministic, replay recorder             | |
|  +---------------------------------------------------------------+ |
+-------------------------------------------------------------------+

The same sandbox-core also lives in three more places:
  browser build (WASM)  |  school server (axum)  |  CI replay tests
```

## 3. Why the world is not drawn in the webview

- **Tauri uses the operating system's own webview:** WebView2 on Windows, WebKit on macOS, WebKitGTK on Linux. A game that draws inside it gets whatever the machine has.
- **WebGPU in those webviews is uneven.** A Tauri issue from 2023 says the WebGPU flag existed only in non-stable WebView2 channels. A WebKit bug from 2023 says WebKitGTK had no WebGPU support. Both reports are old, so recheck them, but the design does not depend on the answer.
- **Linux has known graphics trouble.** Tauri's own Linux page warns that WebKitGTK and some NVIDIA setups can give blank windows or rendering problems, and advises a non-WebGL fallback.
- **Native wgpu gives one renderer everywhere,** on Vulkan, Metal and DirectX 12, and the sim and renderer share memory in one process.
- **Tauri 2 can host more than one surface in a window.** A community demo draws a webview UI over a wgpu texture in the same window and reports that it works well on Windows and Mac. Linux is unproven, so it is a spike item.

## 4. Workspace layout

```
sandbox/
  crates/
    core/         world state, units, parts, rigid bodies, replay
    orbits/       rails solver, transfers, reference orbit tests
    chem/         substance database, reaction levels, table loader
    formats/      craft, mission, replay, pack: read and write, versioned
    render/       wgpu renderer, camera, scale ladder, levels of detail
    script/       host for mission scripts and mods (WASM or embedded language)
    server/       axum school server: assign, collect, verify replays
    wasm/         browser entry point
  apps/
    desktop/      Tauri 2 app: src-tauri/ (Rust) and ui/ (TypeScript)
  tools/
    tablegen/     builds chemistry tables offline from NASA CEA or Cantera
    replaycheck/  replays files and compares state hashes (used in CI)
```

Rule: `core`, `orbits`, `chem` and `formats` never import Tauri, wgpu or any network crate. That keeps them testable, portable to WASM, and identical on server and client.

## 5. Simulation core: how it stays fast

- **Fixed step of 1/60 s on its own thread.** The renderer interpolates between the last two states, so a slow frame never changes the physics.
- **Data-oriented layout.** Parts and bodies live in contiguous arrays. Choose between `bevy_ecs` used standalone and `hecs` in the spike.
- **Floating origin.** World positions are f64 and are re-centred near the player. The GPU gets f32 values relative to the camera, which keeps planets and bolts in the same scene without jitter.
- **Two simulation tiers.** Rails (closed-form orbits, so time warp costs almost nothing) far from the player, and full physics near the player.
- **Chemistry is lookup, not solve.** Tables built offline are loaded at start, and runtime reads them.
- **No allocation inside the step loop.** Buffers are allocated once. Benchmarks with `criterion` run in CI and fail the build if a budget is missed.
- **Parallelism only where order does not matter,** or where results are merged in a fixed order.
- **Physics engine.** Evaluate `rapier` with its determinism option against a small custom solver tuned for jointed rockets. The spike decides, using the 500-part target.

## 6. Determinism rules

Fair marking, sharing and co-op all depend on the same input giving the same result on every machine.

1. A tick counter drives the sim. The sim never reads the wall clock.
2. Hash the full state every N ticks and store the hashes in the replay.
3. No fast-math. Do not call the platform maths library for sin, cos, exp or pow inside the sim. Use the pure-Rust `libm` crate through one `det_math` module, and ban the standard versions with clippy's `disallowed_methods`.
4. No dependence on hash map iteration order. Use ordered maps or sorted ids.
5. Random numbers come from a seeded generator whose state is part of the world state.
6. A state with a NaN or infinite value is a failed run, not something to continue from.
7. CI replays golden files on Windows, macOS, Linux and WASM and compares hashes. A mismatch blocks the merge.

## 7. Rendering

- **wgpu** on Vulkan, Metal and DirectX 12, with a GL path for old machines, to be verified on the lab PCs.
- **Camera-relative rendering and reversed-Z depth** for the scale ladder.
- **Instancing** for parts, simple levels of detail for far vessels, billboards for far planets, a precomputed lookup table for atmosphere colour.
- **Frame budget:** 16.6 ms for 60 fps, with a 30 fps floor on the weakest lab computer (target).
- **Low-detail mode:** no shadows, no atmosphere scattering, simple materials. Auto-selected when frames run long.
- **Renderer choice.** A thin custom renderer on wgpu is the recommendation. Bevy can serve as a renderer-only prototype, but it brings its own app loop and window handling, which fits poorly inside Tauri.
- **Plan B if a native surface under a webview fails on some OS:** a second Tauri window for the world, or the browser build's WebGL2 renderer inside the webview.

## 8. What the Tauri shell does

| Job | How |
|---|---|
| Window and surfaces | One main window with the wgpu surface and a transparent webview above it. Confirm on all three operating systems in the spike |
| Files | Craft, mission, replay and pack files in a user folder, through Tauri's file API with a scoped permission, never the whole disk |
| Permissions | Tauri 2 capability files give the webview only the commands it needs: no shell, no raw file access |
| Updates | Updater plugin with a switch so a school can turn updates off and install from its own server |
| Offline use | Packs and missions stored locally, and no network needed to play |
| School link | Optional connection to the school server to receive missions and submit replays |
| Telemetry | Off by default. Anything sent leaves a school only with its consent |
| Installers | Windows MSI or NSIS, macOS dmg, Linux AppImage or deb |

**Windows webview install modes** (from Tauri's installer docs):

| Mode | Internet needed | Extra installer size | Use |
|---|---|---|---|
| downloadBootstrapper (default) | Yes | 0 MB | Normal PCs with a connection |
| embedBootstrapper | Yes | about 1.8 MB | Older Windows and MSI installs |
| offlineInstaller | No | about 127 MB | Offline labs |
| fixedVersion | No | about 180 MB | A pinned runtime on every machine |

Tauri's docs say current Windows 10 and Windows 11 ship the runtime. Confirm on the actual Bahria machines, and use offlineInstaller for any lab without internet. Note that this extra size is on top of the core build size target in section 11.

## 9. The IPC contract: small and boring

- **Nothing per frame crosses IPC.** The sim and the renderer share memory in the Rust process.
- **UI to core:** small typed commands, for example set throttle, place part, load mission, start replay.
- **Core to UI:** a summary struct at 10 to 30 Hz through a Tauri `Channel`, never the full world.
- **Bulk data** such as a long replay or a big graph is fetched on demand as one binary response, not streamed per tick.
- **Why:** Tauri's default `invoke` sends JSON. Raw binary responses and channels exist for larger payloads, but an informal benchmark reported in a Tauri discussion put 10 MB at about 5 ms on macOS and about 200 ms on Windows, so large transfers are a bad habit.
- **Types:** generate the TypeScript types from the Rust types (`ts-rs` or `specta`), so the two sides cannot drift.

## 10. School server and browser build

- **Server:** a single `axum` binary using SQLite for a lab PC, or Postgres in the cloud. It assigns missions, collects replays, **re-runs each replay with the same `core` crate** and returns verified marks. Because it is the same code, client and server cannot disagree.
- **Browser build:** the `wasm` crate with wgpu on WebGPU where present and WebGL2 otherwise. WebGPU now ships in Chrome, Edge, Firefox 141 on Windows and Safari 26, so most up-to-date machines are covered. Use it for schools that cannot install software.
- **One mission format** everywhere, so a mission made on the desktop runs in the browser and on the server unchanged.

## 11. Performance targets (target)

| Measure | Target |
|---|---|
| Frame rate on the weakest lab computer | 30 fps floor, 60 fps on normal machines |
| App start to window | Under 2 s |
| Scene load | Under 15 s |
| First launch for a new student | Under 2 min |
| Core build size, compressed | Under 30 MB, before any offline webview installer |
| Parts per vessel | 500 |
| Vessels in full physics | 8 |
| Rails time warp | 100,000 times |
| Full physics time warp | 4 times |
| Memory | Under 1.5 GB |
| Autosave | Every 5 s without a visible stutter |
| Idle CPU when paused | Near zero |

## 12. Testing

- Orbit tests against known values: a 300 km low Earth orbit is about 7.7 km/s and about 90 minutes, a geostationary orbit is 35,786 km up.
- Golden replays, hashed on every platform in CI.
- `criterion` benchmarks with hard budgets.
- Chemistry tables checked against published data.
- A one hour soak run with flat memory.
- A nightly run on the weakest 4 GB laptop available.

## 13. Risks

| Risk | Why it matters | What to do |
|---|---|---|
| Native surface under the webview differs by OS | The demo is reported to work on Windows and Mac. Linux is unproven | Spike in week 1. Fall back to a second window or the browser renderer |
| WebKitGTK quirks on Linux | Documented blank windows on some NVIDIA setups | Linux is not the first target. Keep a software path and a setting to switch |
| OS webview versions differ between lab PCs | Panels may render differently | Keep the UI plain, test on the oldest machine, use a fixed runtime if needed |
| Floating-point drift between platforms | Breaks replay marking | `det_math` module, state hashes, CI on every platform |
| Two languages | Rust plus TypeScript slows small teams | Generated types, a thin UI, an all-Rust UI as the alternative |
| Physics engine choice | Wrong choice costs months | Decide in the spike with the 500-part test |
| Mod scripts | Untrusted code in a school | Run scripts in a WASM sandbox with no file or network access |

## 14. First spike: two weeks, one decision

1. A workspace with `core` and a fixed-step simulation of one rocket, with state hashes.
2. A Tauri window with a wgpu surface drawing the rocket and a webview HUD above it, on Windows, macOS, Linux and one weak laptop.
3. Record a replay, re-run it in the server binary, and match hashes across operating systems.
4. A rails orbit around one planet at 100,000 times warp, checked against the reference orbits.
5. Benchmarks: 500 parts at 60 steps a second, and frame time on a lab PC.
6. **Decision gate.** Pass means the stack is confirmed. A failed surface test means switch to the second-window plan, and a failed hash test means fix determinism before any feature work.

## Sources

- [Tauri: Linux graphics issues](https://v2.tauri.app/develop/debug/linux-graphics/)
- [Tauri: Windows installer and WebView2 modes](https://v2.tauri.app/distribute/windows-installer/)
- [Tauri issue 6381: WebGPU support](https://github.com/tauri-apps/tauri/issues/6381)
- [WebKit bug 257694: WebGPU for the GTK port](https://bugs.webkit.org/show_bug.cgi?id=257694)
- [Tauri v2 with wgpu: community demo of a webview over a wgpu surface](https://github.com/clearlysid/tauri-wgpu-cam)
- [wry example: wgpu with a webview](https://docs.rs/crate/wry/0.55.1/source/examples/wgpu.rs)
- [Tauri discussion: IPC performance for large data](https://github.com/orgs/tauri-apps/discussions/11915)
- [web.dev: WebGPU is now supported in major browsers](https://web.dev/blog/webgpu-supported-major-browsers)
