<!--
  The teacher's results dashboard as the app draws it (full screen, solid
  glass), filled with a class's worth of real runs: 30 students, flown and
  marked by the school server in the phase 4 check, with each design's
  thumbnail rendered by the app's renderer. URL: gallery.html?view=dashboard
-->
<script lang="ts">
  import { t } from '../i18n/lang.svelte';
  import Panel from '../glass/Panel.svelte';
  import Results from '../class/Results.svelte';
  import type { Dashboard } from '../world/bridge';
  import fixture from '../../tests/visual/fixtures/dashboard.json';

  const data = fixture as unknown as { dashboard: Dashboard; thumbs: Record<string, string> };
</script>

<div class="full">
  <Panel title={`${t('teacher.title')}: ${t('teacher.results')}`} solid>
    <Results dash={data.dashboard} thumbs={data.thumbs} onwatch={() => {}} />
  </Panel>
</div>

<style>
  .full {
    position: absolute;
    inset: 16px;
    overflow-y: auto;
  }
  .full > :global(.panel) {
    min-block-size: 100%;
    box-sizing: border-box;
  }
</style>
