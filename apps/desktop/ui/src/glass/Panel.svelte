<!--
  Glass panel (design-glass-game-hud skill).
  Text first: the tint is readable with backdrop blur off, which the token tests
  in crates/tokens check against white and black scenes. Blur, if the phase 1
  spike keeps it, is drawn by wgpu under the panel, not by CSS.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    title,
    solid = false,
    children,
  }: { title: string; solid?: boolean; children: Snippet } = $props();
</script>

<section class={["panel", { solid }]} aria-label={title}>
  <h2>{title}</h2>
  {@render children()}
</section>

<style>
  .panel {
    pointer-events: auto;
    background: var(--glass-panel);
    box-shadow: inset 0 0 0 1px var(--glass-edge);
    border-radius: 10px;
    padding: 12px 16px;
    color: var(--text-primary);
  }
  .panel.solid {
    background: var(--glass-panel-solid);
    color: var(--text-solid-primary);
  }
  h2 {
    margin: 0 0 8px;
    font-size: 13px;
    font-weight: 600;
    letter-spacing: 0.02em;
    color: var(--text-secondary);
  }
  .solid h2 {
    color: var(--text-solid-secondary);
  }
  .panel :global(:focus-visible) {
    outline: 2px solid var(--glass-focus);
    outline-offset: 2px;
  }
</style>
