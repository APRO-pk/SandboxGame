<!--
  Screen shell (heavy-HUD kit): the common frame every heavy-HUD screen sits in —
  a 3D backdrop (a frame from the wgpu renderer) or a survey grid, a dark
  vignette, viewport corner brackets, and a top-left identifier. Children are the
  HUD drawn over the view.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  let {
    title, sub = [], backdrop = '', grid = false, children,
  }: { title: string; sub?: string[]; backdrop?: string; grid?: boolean; children: Snippet } = $props();
</script>

<div class={['screen', { grid }]} aria-label={title}>
  {#if backdrop}<img class="bg" src={backdrop} alt="" />{/if}
  <div class="vignette" aria-hidden="true"></div>
  <svg class="brackets" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    <path d="M1 7 V1 H7 M93 1 H99 V7 M99 93 V99 H93 M7 99 H1 V93" />
  </svg>
  <header class="ident">
    <h2>{title}</h2>
    {#if sub.length}<div class="sub">{#each sub as s (s)}<span>{s}</span>{/each}</div>{/if}
  </header>
  {@render children()}
</div>

<style>
  .screen { position: absolute; inset: 0; overflow: hidden; color: var(--text-primary); font-variant-numeric: tabular-nums; background: #05070b; }
  .screen.grid {
    background-color: #06090f;
    background-image: linear-gradient(rgba(120, 150, 190, 0.05) 1px, transparent 1px), linear-gradient(90deg, rgba(120, 150, 190, 0.05) 1px, transparent 1px);
    background-size: 44px 44px, 44px 44px;
  }
  .bg { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
  .vignette { position: absolute; inset: 0; pointer-events: none; background: radial-gradient(ellipse 88% 88% at 50% 45%, transparent 48%, rgba(0, 0, 0, 0.5)); }
  .brackets { position: absolute; inset: 0; width: 100%; height: 100%; }
  .brackets path { fill: none; stroke: color-mix(in srgb, var(--accent-sky-blue) 60%, transparent); stroke-width: 0.4; vector-effect: non-scaling-stroke; }
  .ident { position: absolute; inset-block-start: 6px; inset-inline-start: 10px; text-shadow: 0 1px 4px #05070b; }
  .ident h2 { margin: 0; font-size: 22px; font-weight: 500; letter-spacing: 0.06em; }
  .ident .sub { display: flex; gap: 18px; margin-block-start: 3px; font-size: 11px; letter-spacing: 0.1em; color: var(--text-secondary); }
</style>
