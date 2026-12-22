<!--
  The mission-control HUD over the world, as the app draws it: a diegetic
  cockpit, instruments anchored to the edges around the orbital view. The heavy
  HUD kit (SegBar, DotRow, Dial, Sparkline) in an engine-style frame.
  URL: gallery.html?view=vitals
-->
<script lang="ts">
  import Vitals from '../hud/Vitals.svelte';
</script>

<div class="backdrop" aria-hidden="true"></div>
<div class="wrap"><Vitals /></div>

<style>
  /* Flat dark field with a crisp survey grid and a dark vignette at the edges —
     no blurry glow behind the subject. */
  .backdrop {
    position: fixed; inset: 0; z-index: -1; background-color: #06090f;
    background-image:
      linear-gradient(rgba(120, 150, 190, 0.045) 1px, transparent 1px),
      linear-gradient(90deg, rgba(120, 150, 190, 0.045) 1px, transparent 1px),
      radial-gradient(ellipse 90% 90% at 50% 50%, transparent 55%, rgba(0, 0, 0, 0.55));
    background-size: 44px 44px, 44px 44px, auto;
  }
  .wrap { position: absolute; inset: 12px; }
</style>
