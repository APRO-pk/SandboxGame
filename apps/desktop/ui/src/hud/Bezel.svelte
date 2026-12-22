<!--
  Engine panel (heavy-HUD kit): a chamfered panel with a solid dark fill, a
  one-pixel edge and a small header with a short accent tick. The standard
  container for every heavy-HUD screen. Position it with the `style` prop.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  let { label = '', style = '', children }: { label?: string; style?: string; children: Snippet } = $props();
</script>

<section class="bezel" {style}>
  {#if label}<div class="h"><i></i>{label}</div>{/if}
  {@render children()}
</section>

<style>
  .bezel {
    background: rgba(7, 12, 21, 0.86); padding: 12px 14px; display: grid; gap: 11px;
    clip-path: polygon(0 0, calc(100% - 14px) 0, 100% 14px, 100% 100%, 14px 100%, 0 calc(100% - 14px));
    outline: 1px solid rgba(120, 150, 190, 0.22); outline-offset: -1px;
    color: var(--text-primary);
  }
  .h { display: flex; align-items: center; gap: 8px; font-size: 11px; font-weight: 600; letter-spacing: 0.16em; color: var(--text-secondary); }
  .h i { inline-size: 16px; block-size: 2px; background: var(--accent-sky-blue); flex: none; }
</style>
