<!-- The Game screen: challenges and the goal editor, career, the codex and badges, and block programs. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '../glass/Button.svelte';
  import Toolbar from '../glass/Toolbar.svelte';
  import Challenges from './Challenges.svelte';
  import CareerPanel from './CareerPanel.svelte';
  import Codex from './Codex.svelte';
  import Program from './Program.svelte';
  import CrewPanel from './CrewPanel.svelte';
  import AgencyPanel from './AgencyPanel.svelte';
  import PacksPanel from './PacksPanel.svelte';
  import LibraryPanel from './LibraryPanel.svelte';
  import { call, type GameState } from '../world/bridge';

  type Tab = 'challenges' | 'career' | 'codex' | 'program' | 'crew' | 'agency' | 'packs' | 'library';
  let { initialTab = 'challenges', fixture = null, roll = null, crewFixture = null, packsFixture = null, onerror, onplay = () => {}, onrun = () => {} }:
    { initialTab?: Tab; fixture?: GameState | null; roll?: import('../world/bridge').RollView | null; crewFixture?: { list: import('../world/bridge').CrewRow[]; crew: import('../world/bridge').CrewState | null; agency: import('../world/bridge').AgencyState } | null; packsFixture?: { packs: import('../world/bridge').PackRow[]; contents: import('../world/bridge').PackContents; library: import('../world/bridge').LibraryState } | null; onerror: (m: string) => void; onplay?: () => void; onrun?: () => void } = $props();

  // svelte-ignore state_referenced_locally
  let tab = $state<Tab>(initialTab);
  // svelte-ignore state_referenced_locally
  let game = $state<GameState | null>(fixture);
  onMount(() => {
    if (!fixture) void call('game_state').then((g) => (game = g)).catch((e) => onerror(String(e)));
  });

  async function act(p: () => Promise<GameState | null>, after?: () => void) {
    try {
      const g = await p();
      if (g) game = g;
      after?.();
    } catch (e) {
      onerror(String(e));
    }
  }
</script>

<div class="backdrop" aria-hidden="true"></div>
<div class="game">
  <div class="bar">
    <Toolbar label="Game">
      <Button pressed={tab === 'challenges'} onclick={() => (tab = 'challenges')}>Challenges</Button>
      <Button pressed={tab === 'career'} onclick={() => (tab = 'career')}>Career</Button>
      <Button pressed={tab === 'codex'} onclick={() => (tab = 'codex')}>Codex</Button>
      <Button pressed={tab === 'program'} onclick={() => (tab = 'program')}>Program</Button>
      <Button pressed={tab === 'crew'} onclick={() => (tab = 'crew')}>Crew</Button>
      <Button pressed={tab === 'agency'} onclick={() => (tab = 'agency')}>Agency</Button>
      <Button pressed={tab === 'packs'} onclick={() => (tab = 'packs')}>Packs</Button>
      <Button pressed={tab === 'library'} onclick={() => (tab = 'library')}>Library</Button>
    </Toolbar>
    {#if game?.active}<span class="active">Flying: {game.active}</span>{/if}
  </div>
  {#if tab === 'crew'}
    <CrewPanel fixture={crewFixture} {onerror} />
  {:else if tab === 'agency'}
    <AgencyPanel fixture={crewFixture?.agency ?? null} {onerror} />
  {:else if tab === 'packs'}
    <PacksPanel fixture={packsFixture} {onerror} />
  {:else if tab === 'library'}
    <LibraryPanel fixture={packsFixture?.library ?? null} challenges={game?.challenges ?? []} {onerror} />
  {:else if game}
    {#if tab === 'challenges'}
      <Challenges {game} {roll} {onerror}
        onplay={(form) => act(() => call('play_challenge', form), onplay)}
        onsave={(name, form) => act(() => call('challenge_save', { name, form }))}
        ondelete={(name) => act(() => call('challenge_delete', { name }))} />
    {:else if tab === 'career'}
      <CareerPanel career={game.career}
        onstart={(name) => act(() => call('career_start', { name }))}
        onaccept={(idea) => act(() => call('career_accept', { name: idea }), onplay)}
        onabandon={() => act(() => call('career_abandon'))}
        onend={() => act(() => call('career_end'))} />
    {:else if tab === 'codex'}
      <Codex codex={game.codex} />
    {:else}
      <Program program={game.program}
        onset={(blocks, mode, text) => act(() => call('program_set', { blocks, mode, text, log: [], error: null, running: false, finished: false }))}
        onrun={() => act(() => call('program_run'), onrun)}
        onstop={() => act(() => call('program_stop'))} />
    {/if}
  {/if}
</div>

<style>
  .backdrop { position: fixed; inset: 0; z-index: -1; background: radial-gradient(ellipse at 70% 20%, #12213a 0%, #05080f 65%), #05080f; }
  .game { display: grid; gap: 16px; pointer-events: auto; color: var(--text-primary); }
  .bar { display: flex; gap: 16px; align-items: center; }
  .active { font-size: 13px; color: var(--status-good); font-weight: 600; }
</style>
