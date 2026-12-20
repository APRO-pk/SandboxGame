<!--
  The lab's Work it out bench as the app draws it, with real results saved
  by the desktop crate's work_fixture test: methane burning in too little
  oxygen, nitrogen dioxide's equilibrium, and a zinc and copper cell.
  URL: gallery.html?view=work&tab=amounts (or equilibrium, cells)
-->
<script lang="ts">
  import WorkPanel from '../lab/WorkPanel.svelte';
  import fixture from '../../tests/visual/fixtures/work.json';

  const tab = (new URLSearchParams(location.search).get('tab') ?? 'amounts') as 'amounts' | 'equilibrium' | 'cells';
  const data = fixture as unknown as NonNullable<import('svelte').ComponentProps<typeof WorkPanel>['fixture']>;
</script>

<div class="lab">
  <WorkPanel initialTab={tab} fixture={data} onerror={() => {}} />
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
