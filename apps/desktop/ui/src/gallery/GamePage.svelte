<!-- The Game screen with saved data (game_fixture). URL: gallery.html?view=game&tab=challenges (or career, codex, program) -->
<script lang="ts">
  import GameScreen from '../game/GameScreen.svelte';
  import fixture from '../../tests/visual/fixtures/game.json';
  import type { GameState, RollView } from '../world/bridge';
  import v2 from '../../tests/visual/fixtures/v2.json';
  import crewData from '../../tests/visual/fixtures/crew.json';
  import packsData from '../../tests/visual/fixtures/packs.json';

  const q = new URLSearchParams(location.search);
  const tab = (q.get('tab') ?? 'challenges') as 'challenges' | 'career' | 'codex' | 'program' | 'crew' | 'agency' | 'packs' | 'library';
  const state = structuredClone(fixture) as unknown as GameState;
  if (q.get('mode') === 'text') {
    state.program = { ...state.program, mode: 'text', running: true, log: ['staged at 41 km', 'staged at 96 km'], error: null };
  }
</script>

<div class="page"><GameScreen initialTab={tab} fixture={state} crewFixture={{ ...(crewData as any), crew: q.get('lobby') ? null : (crewData as any).crew }} packsFixture={packsData as any} roll={q.get('roll') ? (v2.roll as unknown as RollView) : null} onerror={() => {}} /></div>

<style>
  .page { position: absolute; top: 24px; left: 16px; right: 16px; }
</style>
