<!--
  A panel that follows a point in the 3D world (the selected part). It sits
  beside the point on the reading-direction side, flips when there is no room,
  and stays on screen. When the part is behind another one it says so.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import Panel from './Panel.svelte';
  import { place, type Viewport } from './place';

  let {
    anchor,
    visible = true,
    title,
    hiddenText = 'Behind another part. Turn the view to see it.',
    width = 280,
    viewport,
    children,
  }: {
    anchor: [number, number] | null;
    visible?: boolean;
    title: string;
    hiddenText?: string;
    width?: number;
    viewport: Viewport;
    children: Snippet;
  } = $props();

  const pos = $derived(anchor ? place(anchor, width, 120, viewport) : null);
</script>

{#if pos}
  <div class="inspector" style:left="{pos.x}px" style:top="{pos.y}px" style:width="{width}px">
    <Panel {title}>
      {@render children()}
      {#if !visible}<p class="hidden">{hiddenText}</p>{/if}
    </Panel>
  </div>
{/if}

<style>
  .inspector {
    position: absolute;
  }
  .hidden {
    margin: 6px 0 0;
    font-size: 13px;
    color: var(--status-warning);
  }
</style>
