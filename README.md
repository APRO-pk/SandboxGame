# Sandbox

A physics and chemistry creation game for school classrooms: students build rockets
and experiments that follow real laws, set their own goals or take a teacher's, and
every run can be replayed and marked. Desktop only: a Rust simulation core, a native
wgpu renderer and a Tauri 2 shell.

Product spec: [docs/spec/concept.md](docs/spec/concept.md). Stack: [docs/spec/stack.md](docs/spec/stack.md).
Plans and the phase 0 checklist: [docs/plans.md](docs/plans.md).

## Layout

```
crates/
  core/       deterministic simulation: fixed 1/60 s step, det_math
  orbits/     rails orbits and reference orbit tests
  chem/       chemistry tables, looked up at runtime
  formats/    versioned craft, mission, replay and pack files
  render/     wgpu renderer: 3D world, build-order assembly, pixel bench pass
  server/     school server that re-runs replays
  tokens/     the shared colour tokens, with contrast tests
apps/desktop/
  src-tauri/  Tauri 2 shell
  ui/         glass HUD panels (Svelte 5, TypeScript)
tools/        depcheck, lab survey, pixelcore toolchain, tablegen, replaycheck
assets/       colour tokens, HUD test scenes
docs/         plans, art bible, lab survey, decisions, owners
```

The simulation crates (`core`, `orbits`, `chem`, `formats`) may not depend on Tauri,
wgpu or any network crate, and may not call platform maths, read the clock or iterate
hash maps. `tools/depcheck.sh` and clippy enforce both.

## Build and test

Needs Rust (the version is pinned in `rust-toolchain.toml`) and Node 22. On Linux,
Tauri also needs `libwebkit2gtk-4.1-dev` and `libgtk-3-dev`.

```
cd apps/desktop/ui && npm ci && npm run build && cd -
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
tools/depcheck.sh
```

Run the app in development:

```
cd apps/desktop/ui && npx tauri dev
```
