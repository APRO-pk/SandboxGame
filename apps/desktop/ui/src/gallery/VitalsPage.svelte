<!--
  The Vitals / mission-control dashboard over the grid backdrop, as the app
  draws it. The heavy-HUD kit (SegBar, DotRow, Dial, Sparkline) composed into the
  control-deck layout from the reference board. URL: gallery.html?view=vitals
-->
<script lang="ts">
  import Vitals from '../hud/Vitals.svelte';
</script>

<div class="backdrop" aria-hidden="true"></div>
<div class="wrap"><Vitals /></div>

<style>
  .backdrop {
    position: fixed; inset: 0; z-index: -1;
    background-image: linear-gradient(rgba(86, 180, 233, 0.05) 1px, transparent 1px), linear-gradient(90deg, rgba(86, 180, 233, 0.05) 1px, transparent 1px), radial-gradient(ellipse at 70% 15%, #12263f 0%, #070c15 60%);
    background-size: 40px 40px, 40px 40px, auto;
    background-color: #070c15;
  }
  .wrap { position: absolute; inset: 20px; overflow-y: auto; }
</style>
