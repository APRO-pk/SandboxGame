# Plans

- [Sandbox build plan: desktop only](https://claude.ai/artifact/3XrXdeGn8V9BvXR5TwzSGR): seven phases with a gate at the end of each; the pilot starts after week 30.
- [Sandbox implementation plan: 3D, glass HUD and pixel art](https://claude.ai/artifact/CoruESqq8jvdQq8BkDdn6a): how the three visual systems are built across the same phases.

Both follow the product spec, [Sandbox concept: a physics and chemistry creation game](spec/concept.md),
and the stack proposal, [Sandbox stack: Rust core, Tauri shell, built to be fast](spec/stack.md).

Two points in those documents are superseded by the plans: the concept doc's "browser
first" (the product is desktop only), and its determinism plan of one WebAssembly build
as the reference (the Windows x64 build is the reference, checked by CI on four runners).

## Phase 0 checklist

| Item | Where | Status |
| --- | --- | --- |
| Cargo workspace from the stack doc, without `wasm` and `script` | `Cargo.toml`, `crates/`, `tools/`, `apps/desktop/` | Done |
| Simulation crates never depend on Tauri, wgpu or network crates | `tools/depcheck.sh`, run in CI | Done |
| CI on Windows x64, macOS ARM, macOS x64 and Linux x64 with tests, clippy and benchmarks | `.github/workflows/ci.yml` | Done; green on all four is the gate |
| Clippy bans platform maths, the wall clock and hash maps in the simulation crates | `crates/*/clippy.toml`, `crates/core/src/det_math.rs` | Done |
| Lab hardware survey | `tools/lab-survey/survey.ps1`, `docs/lab-survey.md` | Script ready; not run on the lab PCs yet |
| UI framework set up for the first choice | `apps/desktop/ui` (Svelte 5, TypeScript), `docs/decisions/0001-ui-framework.md` | Done; final decision after the spike |
| Owners named | `docs/OWNERS.md` | Not assigned yet |
| Art bible with five reference frames and what is banned | `docs/art/ART_BIBLE.md` | Written; images come in phases 1 to 3 |
| One colour-token file for Rust, the UI and pixel art | `assets/tokens/colors.json`, `crates/tokens`, `apps/desktop/ui/scripts/gen-tokens.mjs`, `tools/pixelcore/export-palette.mjs` | Done, with contrast tests |
| HUD test backgrounds: three scenes at noon and dusk | `assets/test-scenes/hud_backgrounds.json`, `crates/render/src/scenes.rs` | Done as camera data; rendered in phase 2 |
| Pixelcore toolchain | `tools/pixelcore/check-toolchain.mjs` | Node, Chrome and ffmpeg checked; the skill's selftest needs its folder |
| `render::assembly`, `render::pixel` and the glass component folder | `crates/render/src/`, `apps/desktop/ui/src/glass/` | Done as module stubs with their rules |
