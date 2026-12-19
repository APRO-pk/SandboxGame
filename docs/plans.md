# Plans

- [Sandbox build plan: desktop only](https://claude.ai/artifact/3XrXdeGn8V9BvXR5TwzSGR): nine phases with a gate at the end of each. Nothing is deployed until phase 8, after the whole spec is built.
- [Sandbox implementation plan: 3D, glass HUD and pixel art](https://claude.ai/artifact/CoruESqq8jvdQq8BkDdn6a): how the three visual systems are built across the same phases.

Both follow the product spec, [Sandbox concept: a physics and chemistry creation game](spec/concept.md),
and the stack proposal, [Sandbox stack: Rust core, Tauri shell, built to be fast](spec/stack.md).

Two points in those documents are superseded by the plans: the concept doc's "browser
first" (the product is desktop only), and its determinism plan of one WebAssembly build
as the reference (the Windows x64 build is the reference, checked by CI on four runners).

## Release rule

Nothing is deployed to Bahria or anywhere else until the whole spec is built: version 1,
version 2 and the dream list. Until then only the team tests the app, on a [reference PC](reference-pc.md) set up
from the spec's hardware floor; no lab survey is run, and no students or teachers try
unfinished builds.
This overrides the concept doc's advice to ship the first playable first.

| Phase | What | Rough length |
| --- | --- | --- |
| 0 | Setup | 2 weeks |
| 1 | Spike | 2 weeks |
| 2 | Foundations | 6 weeks |
| 3 | Core flight game | 10 weeks |
| 4 | Classroom features | 6 weeks |
| 5 | Version 1 | about 12 months |
| 6 | Version 2 | about 16 months |
| 7 | Dream list | no estimate until each item has had its own spike |
| 8 | Release hardening and Bahria deployment | about 3 months, then one term |

## Phase 0 checklist

| Item | Where | Status |
| --- | --- | --- |
| Cargo workspace from the stack doc, without `wasm` and `script` | `Cargo.toml`, `crates/`, `tools/`, `apps/desktop/` | Done |
| Simulation crates never depend on Tauri, wgpu or network crates | `tools/depcheck.sh`, run in CI | Done |
| CI on Windows x64, macOS ARM, macOS x64 and Linux x64 with tests, clippy and benchmarks | `.github/workflows/ci.yml` | Done; green on all four is the gate |
| Clippy bans platform maths, the wall clock and hash maps in the simulation crates | `crates/*/clippy.toml`, `crates/core/src/det_math.rs` | Done |
| Reference PC from the spec's hardware floor (no lab survey) | `docs/reference-pc.md` | Specified; the machine is not set up yet |
| UI framework set up for the first choice | `apps/desktop/ui` (Svelte 5, TypeScript), `docs/decisions/0001-ui-framework.md` | Done; final decision after the spike |
| Owners named | `docs/OWNERS.md` | Not assigned yet |
| Art bible with five reference frames and what is banned | `docs/art/ART_BIBLE.md` | Written; images come in phases 1 to 3 |
| One colour-token file for Rust, the UI and pixel art | `assets/tokens/colors.json`, `crates/tokens`, `apps/desktop/ui/scripts/gen-tokens.mjs`, `tools/pixelcore/export-palette.mjs` | Done, with contrast tests |
| HUD test backgrounds: three scenes at noon and dusk | `assets/test-scenes/hud_backgrounds.json`, `crates/render/src/scenes.rs` | Done as camera data; rendered in phase 2 |
| Pixelcore toolchain | `tools/pixelcore/check-toolchain.mjs` | Node, Chrome and ffmpeg checked; the skill's selftest needs its folder |
| `render::assembly`, `render::pixel` and the glass component folder | `crates/render/src/`, `apps/desktop/ui/src/glass/` | Done as module stubs with their rules |
