<!--
  The flight overlay over a real engine-rendered 3D scene: the reference look —
  a 3D subject with leader-line callouts and edge instruments drawn over it.
  URL: gallery.html?view=overlay
-->
<script lang="ts">
  import FlightOverlay from '../hud/FlightOverlay.svelte';
</script>

<div class="wrap"><FlightOverlay /></div>

<style>
  .wrap { position: absolute; inset: 0; background: #05070b; }
</style>
