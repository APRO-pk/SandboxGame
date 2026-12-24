<script lang="ts">
  import { ICONS } from './icons';
  let { name, size = 20 }: { name: string; size?: number } = $props();
</script>

<svg class="icon" width={size} height={size} viewBox="0 0 20 20" aria-hidden="true" focusable="false">
  <path d={ICONS[name] ?? ''} />
</svg>

<style>
  .icon { flex: none; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
</style>
