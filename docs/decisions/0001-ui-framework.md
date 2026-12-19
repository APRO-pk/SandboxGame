# 0001: UI framework for the panels

Status: **proposed**. Decided at the end of the phase 1 spike.

## Context

The world is drawn by wgpu in the Rust process. The webview draws only the panels
around it. The stack document offers Svelte or Solid with TypeScript, or Leptos if
the team wants Rust only.

## Proposal

Svelte 5 with TypeScript and Vite. It is set up in `apps/desktop/ui` so the spike
has something to build on. Reasons: small runtime (the phase 0 build is about 15 kB
of gzipped script), components with scoped styles suit the glass kit, and a large
pool of people who know it.

## How the spike decides

Keep Svelte unless the spike shows one of these:

- Rust types shared through `ts-rs` or `specta` are awkward enough that Leptos would
  remove real work.
- Panel updates at 30 Hz cost more than 1 ms a frame on the weakest lab PC.
- Right-to-left Urdu layout needs workarounds that another framework avoids.

## Alternatives

- **Solid:** similar size and speed; smaller pool of people.
- **Leptos:** one language for the whole team; fewer ready-made UI pieces, and
  slower to build in the webview.
