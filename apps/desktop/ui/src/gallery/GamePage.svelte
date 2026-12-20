<!-- The Game screen with saved data (game_fixture). URL: gallery.html?view=game&tab=challenges (or career, codex, program) -->
<script lang="ts">
  import GameScreen from '../game/GameScreen.svelte';
  import fixture from '../../tests/visual/fixtures/game.json';
  import type { GameState } from '../world/bridge';

  const tab = (new URLSearchParams(location.search).get('tab') ?? 'challenges') as 'challenges' | 'career' | 'codex' | 'program';
</script>

<div class="page"><GameScreen initialTab={tab} fixture={fixture as unknown as GameState} onerror={() => {}} /></div>

<style>
  .page { position: absolute; top: 24px; left: 16px; right: 16px; }
</style>
