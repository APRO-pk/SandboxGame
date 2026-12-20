<!--
  The chemistry lab as the app draws it: the panel column on the left and
  the bench in pixel art beside it, from a real run of the burning-fuel
  experiment (5 s in), saved by the desktop crate's lab_fixture test.
  URL: gallery.html?view=lab
-->
<script lang="ts">
  import LabPanel from '../lab/LabPanel.svelte';
  import type { LabExperiment, LabSummary } from '../world/bridge';
  import fixture from '../../tests/visual/fixtures/lab.json';

  const data = fixture as unknown as { experiments: LabExperiment[]; summary: LabSummary; bench: string };
</script>

<img class="bench" src={data.bench} alt="" />
<div class="lab">
  <LabPanel initial={data.summary} list={data.experiments} onerror={() => {}} />
</div>

<style>
  :global(body) {
    background: #05070b;
  }
  /* Where the app puts it at 1280 × 720: the room right of the column,
     at the largest whole-number scale (2), centred. */
  .bench {
    position: absolute;
    left: 502px;
    top: 220px;
    width: 640px;
    height: 360px;
    image-rendering: pixelated;
  }
  .lab {
    position: absolute;
    top: 96px;
    left: 16px;
    width: 348px;
  }
</style>
