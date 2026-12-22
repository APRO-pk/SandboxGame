# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

<!-- Design language is web (a Svelte 5 + TypeScript webview). It ships as a
desktop-only Tauri 2 app, not a browser site or a mobile app: the webview is a
transparent glass HUD layered over a native wgpu 3D world. Treat it as `web` for
design purposes; iOS/Android native guidance does not apply. -->

## Users

Primary users are **students in Class 7–12 (roughly ages 12–18), in a school
classroom**, building rockets and experiments and setting or taking goals. The
interface is optimized for students at the moment; teacher-facing surfaces (class
setup, marking, results review) exist in the product but are a supporting layer,
not the surface current design decisions optimize for.

## Product Purpose

A physics and chemistry *creation game* for school classrooms. Students build
anything the laws of physics and chemistry allow, then set their own goals or take
a teacher's. Every run is recorded, graphed and replayable, so a failure is a
result to read rather than a dead end. Success means students experiment freely
with honest simulation, reach real understanding at their own grade level, and
want to keep building — "it looks like a game," not a worksheet.

## Positioning

Combines three things no single neighboring product does together: Minecraft's
freedom to build, share and remix; Kerbal Space Program / Juno's honest physics;
and Noita-style materials that genuinely react — with a classroom layer on top.
The differentiating mechanism is a **depth dial**: the same honest simulation shows
forces to a Class 7 student and the underlying maths to a Class 12 student, so one
world serves a wide grade range without dumbing down or walling off. Few systems
that all talk to each other, rather than a long list of separate features.

## Operating Context

- Desktop-only application (Tauri 2 shell). Cross-platform code (Windows, macOS, Linux,
  all checked in CI), but **schools run it on Windows 10/11 (64-bit) via WebView2** — the
  primary target webview engine. The app bundles its own fonts and needs **no internet**.
- **Hardware floor:** the spec assumes 4 GB of memory and integrated graphics on student
  machines. Performance budget is tight; heavy webview effects compete with the wgpu world.
- **No accounts, no cloud.** Student and teacher computers talk only to a **school-LAN
  server** (Rust + axum + SQLite, one file) that stores classes, marks and the library and
  re-runs replays. Everything works without the public internet.
- Used in a classroom on school computers; sessions may be student-set or driven by
  a teacher-assigned mission.
- Composed of a native **wgpu 3D world** (builder, pad, flight, map, replays) with a
  **transparent glass-HUD webview** layered on top, plus **pixel-art** chemistry
  surfaces. Empty overlay space is click-through: clicks there belong to the 3D world.
- Every run can be replayed and marked; a school server re-runs replays
  deterministically.
- Major UI areas present in the webview: game, lab, explore, class (teacher/results),
  lessons, vehicles, and a gallery used for visual review of the pages.

## Capabilities and Constraints

- **Deterministic simulation:** fixed 1/60 s step, deterministic math. Simulation
  crates (`core`, `orbits`, `chem`, `formats`) may not depend on Tauri, wgpu or
  network crates, and may not call platform maths, read the clock or iterate hash
  maps (enforced by `tools/depcheck.sh` and clippy).
- **Rendering reads state, never writes it:** no visual effect may change the
  simulation.
- **Token-only color:** every color in the game comes from `assets/tokens/colors.json`.
  Nothing uses a color that is not a token. The Rust renderer reads it via
  `crates/tokens`; the webview panels via a generated `tokens.css`; pixel art via
  `tools/pixelcore/export-palette.mjs`.
- **Glass panels must be readable with blur off** — they may not rely on backdrop
  blur to pass.
- **Originality required:** no copying any existing game's ships, characters, parts,
  logos or look; all characters, mascots and designs are original.
- **Pixel-art discipline:** whole-number scale only, no mixed pixel scales, no painted
  shading, no pasted bitmaps; glow comes from bloom on a real light, never a drawn halo.
- Versioned file formats for craft, missions, replays and packs.

## Brand Commitments

- Name: **Sandbox**.
- Visual north star (art bible): "Mission control over a stylised world" — clean
  stylised 3D on a grid floor against dark slate and navy; thin-line glass panels with
  corner brackets, leader-line labels and big light numerals; a bright pixel-art lab
  for chemistry. Closer to a polished model than a photo. **Every effect on screen is
  also a measurement.**
- Three visual systems, one shared palette: stylised 3D (wgpu), glass HUD (webview),
  pixel art.
- Bundled typeface: Noto Sans (SIL OFL), shipped with the app for offline, identical
  rendering everywhere.
- Loaded/hateful symbols are barred from decoration (general Impeccable rule; no
  project-specific exception).

## Evidence on Hand

- Product spec: `docs/spec/concept.md`; stack: `docs/spec/stack.md`.
- Art direction: `docs/art/ART_BIBLE.md`, `docs/art/VISUAL_REFERENCES.md`.
- Color tokens: `assets/tokens/colors.json`, generated `tokens.css`, with contrast
  tests in `crates/tokens`.
- Plans and phase checklists: `docs/plans.md`, `docs/phase2`–`docs/phase7`.
- Visual regression: Playwright suite under `apps/desktop/ui/tests`.
- No marketing testimonials, customer names, pricing, benchmarks or deployment claims
  are established; future work must not fabricate them.

## Product Principles

1. **Honest laws, variable depth.** The simulation is real; the UI reveals as much or
   as little of the maths as the student's grade needs. Never fake the physics to
   simplify the interface.
2. **Failure is data.** Treat every crash, miss and anomaly as a readable result —
   graphed, replayable, worth inspecting — not an error to apologize for.
3. **It looks like a game, not a worksheet.** Strong visuals, clarity and personality;
   never let the classroom context make the surface feel like homework.
4. **Few systems, endless combinations.** Prefer a small set of systems that talk to
   each other over a long list of separate features; the UI should expose relationships,
   not silos.
5. **Every effect is a measurement.** On-screen effects correspond to real simulated
   quantities; decoration that implies a measurement it isn't is off-limits.

## Accessibility & Inclusion

- **Language: English only** (confirmed in SOFTWARE.md). No localization is promised;
  copy should still read clearly across the Class 7–12 range.
- **Target standard: WCAG 2.1 AA** (confirmed with the owner). Future design and the
  audit hold the webview UI to AA: color contrast, keyboard operability, visible focus,
  and adequate target sizes.
- Reduced-motion is already honored globally (`prefers-reduced-motion` disables
  transitions and animations).
- Grade range 12–18 is wide: readability and clear language matter across it. Glass
  panels must stay legible against the brightest and darkest 3D scenes with blur off.
