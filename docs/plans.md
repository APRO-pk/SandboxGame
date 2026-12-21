# Plans

- [Sandbox build plan: desktop only](https://claude.ai/artifact/3XrXdeGn8V9BvXR5TwzSGR): nine phases in order, each ending with a check on your laptop; deployed once the whole spec is built.
- [Sandbox implementation plan: 3D, glass HUD and pixel art](https://claude.ai/artifact/CoruESqq8jvdQq8BkDdn6a): how the three visual systems are built across the same phases.

Both follow the product spec, [Sandbox concept: a physics and chemistry creation game](spec/concept.md),
and the stack proposal, [Sandbox stack: Rust core, Tauri shell, built to be fast](spec/stack.md).

Three points in those documents are superseded by the plans: the concept doc's "browser
first" (the product is desktop only); its determinism plan of one WebAssembly build
as the reference (the Windows x64 build is the reference, checked by CI on four runners);
and its Urdu interface (the app is English only, with no other language).

## How it gets built

One person builds the whole app on their own laptop, at home: version 1, version 2 and
the dream list. It is deployed once, when it is done. There is no team, no test lab and
no outside testers. Each phase ends with a check run on that laptop, and GitHub CI builds
and tests every push on Windows, macOS and Linux.

| Phase | What |
| --- | --- |
| 0 | Setup (done) |
| 1 | Spike (built; two checks on your laptop, see [spike results](spike/RESULTS.md)) |
| 2 | Foundations (built; checks on your laptop, see [phase 2 results](phase2/RESULTS.md)) |
| 3 | Core flight game (built; checks on your laptop, see [phase 3 results](phase3/RESULTS.md)) |
| 4 | Classroom features (built; the check on your laptop, see [phase 4 results](phase4/RESULTS.md)) |
| 5 | Version 1 (built, see [phase 5 results](phase5/RESULTS.md)) |
| 6 | Version 2 (built, see [phase 6 results](phase6/RESULTS.md)) |
| 7 | Dream list (built without VR and school competitions, which the owner dropped; see [phase 7 results](phase7/RESULTS.md)) |
| 8 | Deploy |

## Phase 0 checklist

| Item | Where | Status |
| --- | --- | --- |
| Cargo workspace from the stack doc, without `wasm` and `script` | `Cargo.toml`, `crates/`, `tools/`, `apps/desktop/` | Done |
| Simulation crates never depend on Tauri, wgpu or network crates | `tools/depcheck.sh`, run in CI | Done |
| CI on Windows x64, macOS ARM, macOS x64 and Linux x64 with tests, clippy and benchmarks | `.github/workflows/ci.yml` | Done; green on all four |
| Clippy bans platform maths, the wall clock and hash maps in the simulation crates | `crates/*/clippy.toml`, `crates/core/src/det_math.rs` | Done |
| UI framework set up for the first choice | `apps/desktop/ui` (Svelte 5, TypeScript), `docs/decisions/0001-ui-framework.md` | Done; kept after the spike |
| Art bible with five reference frames and what is banned | `docs/art/ART_BIBLE.md` | Written; images come in phases 1 to 3 |
| One colour-token file for Rust, the UI and pixel art | `assets/tokens/colors.json`, `crates/tokens`, `apps/desktop/ui/scripts/gen-tokens.mjs`, `tools/pixelcore/export-palette.mjs` | Done, with contrast tests |
| HUD test backgrounds: three scenes at noon and dusk | `assets/test-scenes/hud_backgrounds.json`, `crates/render/src/scenes.rs` | Done as camera data; rendered in phase 2 |
| Pixelcore toolchain | `tools/pixelcore/check-toolchain.mjs` | Node, Chrome and ffmpeg checked; the skill's selftest needs its folder |
| `render::assembly`, `render::pixel` and the glass component folder | `crates/render/src/`, `apps/desktop/ui/src/glass/` | Done as module stubs with their rules |
