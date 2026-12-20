<!-- HUD line frame: corner brackets and a small caps label (docs/art/VISUAL_REFERENCES.md). -->
<script lang="ts">
  import type { Snippet } from 'svelte';
  let { label, children }: { label: string; children: Snippet } = $props();
</script>

<section class="frame" aria-label={label}>
  <span class="c tl"></span><span class="c tr"></span><span class="c bl"></span><span class="c br"></span>
  <h3>{label}</h3>
  {@render children()}
</section>

<style>
  .frame { position: relative; padding: 14px 14px 12px; background: rgba(8, 16, 28, 0.62); color: var(--text-primary); }
  .c { position: absolute; width: 12px; height: 12px; border: 0 solid var(--accent-sky-blue); }
  .tl { top: 0; left: 0; border-top-width: 1.5px; border-left-width: 1.5px; }
  .tr { top: 0; right: 0; border-top-width: 1.5px; border-right-width: 1.5px; }
  .bl { bottom: 0; left: 0; border-bottom-width: 1.5px; border-left-width: 1.5px; }
  .br { bottom: 0; right: 0; border-bottom-width: 1.5px; border-right-width: 1.5px; }
  h3 { margin: 0 0 8px; font-size: 11px; font-weight: 600; letter-spacing: 0.12em; text-transform: uppercase; color: var(--text-secondary); }
</style>
