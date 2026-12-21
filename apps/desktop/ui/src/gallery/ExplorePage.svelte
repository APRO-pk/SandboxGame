<!--
  The Explore screen answering from the desktop crate's explore_fixture test.
  URL: gallery.html?view=explore&tab=nbody (or sky, radiation, fluids, light,
  stand, industry, imaginary, coach)
-->
<script lang="ts">
  import ExploreScreen, { type Tab } from '../explore/ExploreScreen.svelte';
  import fx from '../../tests/visual/fixtures/explore.json';
  import type { Run } from '../explore/run';

  const tab = (new URLSearchParams(location.search).get('tab') ?? 'nbody') as Tab;
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const d = fx as any;
  const coach = {
    questions: [
      { topic: 'Stability', ask: 'Where is the centre of pressure compared with the centre of mass?', nudge: 'If the tail is lighter than the nose, which way would a gust turn it?', look_at: 'Centre of mass and centre of pressure markers' },
      { topic: 'Speed change', ask: 'Is the total speed change enough for the height you chose?', nudge: 'What does each stage add, and which one adds the least?', look_at: 'Speed change per stage' },
      { topic: 'Staging', ask: 'What is the top stage still carrying that it no longer needs?', nudge: 'How heavy is each empty tank compared with its fuel?', look_at: 'Mass of each stage' },
    ],
  };
  const map: Record<string, unknown> = {
    nbody_scenes: d.scenes, nbody: d.nbody, radiation: d.radiation, sky: d.sky, fluids_list: d.fluids, pipe: d.pipe, drain: d.drain,
    around: d.around, light_list: d.light, mystery: d.mystery, refract: d.refract, lens: d.lens, decay: d.decay, stand_list: d.standList,
    stand: d.stand, industry_list: d.industry, plant: d.plant, electrolysis: d.electrolysis, imaginary_list: d.substances,
    imaginary_engine: d.imaginary, imaginary_reaction: d.imaginary, coach,
    mystery_check: { ok: false, words: 'Not quite: one line near 589 nm has no match.' },
  };
  const run: Run = async (tool) => {
    if (!(tool in map)) throw new Error(`no saved answer for ${tool}`);
    return structuredClone(map[tool]);
  };
</script>

<div class="page"><ExploreScreen initialTab={tab} {run} onerror={(m) => { throw new Error(m); }} /></div>

<style>
  .page { position: absolute; top: 24px; left: 16px; right: 16px; }
</style>
