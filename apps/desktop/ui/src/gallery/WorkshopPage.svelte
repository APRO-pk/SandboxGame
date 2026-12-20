<!--
  The propellant workshop as the app draws it: kerosene and oxygen on the
  test stand, the estimate beside the full tables, from a real estimate
  saved by the desktop crate's workshop_fixture test.
  URL: gallery.html?view=workshop
-->
<script lang="ts">
  import PropellantPanel from '../lab/PropellantPanel.svelte';
  import type { PropellantReport, Shelf } from '../world/bridge';
  import fixture from '../../tests/visual/fixtures/workshop.json';

  const data = fixture as unknown as { shelf: Shelf; report: PropellantReport };
  localStorage.setItem('workshop.fuel', 'kerosene');
  localStorage.setItem('workshop.oxidiser', 'liquid_oxygen');
</script>

<div class="lab">
  <PropellantPanel initialShelf={data.shelf} initialReport={data.report} onerror={() => {}} />
</div>

<style>
  :global(body) {
    background: #05070b;
  }
  .lab {
    position: absolute;
    top: 96px;
    left: 16px;
    width: 348px;
  }
</style>
