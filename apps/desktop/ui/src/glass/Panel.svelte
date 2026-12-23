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
    collapsible = false,
    open = true,
    ontoggle,
    children,
  }: {
    title: string;
    solid?: boolean;
    /** The heading folds the panel shut and opens it again. */
    collapsible?: boolean;
    open?: boolean;
    ontoggle?: (open: boolean) => void;
    children: Snippet;
  } = $props();
</script>

<section class={["panel", { solid, folded: collapsible && !open }]} aria-label={title}>
  {#if collapsible}
    <h2>
      <button type="button" class="fold" aria-expanded={open} onclick={() => ontoggle?.(!open)}>
        <span class="chev" aria-hidden="true">{open ? '▾' : '▸'}</span>{title}
      </button>
    </h2>
    {#if open}{@render children()}{/if}
  {:else}
    <h2>{title}</h2>
    {@render children()}
  {/if}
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
  .fold {
    display: flex;
    align-items: center;
    gap: 6px;
    inline-size: 100%;
    padding: 0;
    font: inherit;
    letter-spacing: inherit;
    color: inherit;
    background: none;
    border: 0;
    cursor: pointer;
    text-align: start;
  }
  .fold:hover {
    color: var(--text-primary);
  }
  .chev {
    inline-size: 10px;
    font-size: 10px;
  }
  .folded h2 {
    margin-block-end: 0;
  }
  .solid h2 {
    color: var(--text-solid-secondary);
  }
  .panel :global(:focus-visible) {
    outline: 2px solid var(--glass-focus);
    outline-offset: 2px;
  }
</style>
