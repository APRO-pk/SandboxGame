<!-- The Worlds screen: the Solar System, the rules workbench and the sky. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '../glass/Button.svelte';
  import Toolbar from '../glass/Toolbar.svelte';
  import SolarSystem from './SolarSystem.svelte';
  import Rules from './Rules.svelte';
  import Sky from './Sky.svelte';
  import Planets from './Planets.svelte';
  import { call, type CompareResult, type PlanetEntry, type SolarView, type WorldState } from '../world/bridge';

  type Tab = 'solar' | 'rules' | 'sky' | 'planets';
  let { initialTab = 'solar', fixture = null, lowDetail = false, onerror }:
    { initialTab?: Tab; fixture?: { world: WorldState; solar: SolarView; compare: CompareResult; planets?: PlanetEntry[] } | null; lowDetail?: boolean; onerror: (m: string) => void } = $props();

  // svelte-ignore state_referenced_locally
  let tab = $state<Tab>(initialTab);
  // svelte-ignore state_referenced_locally
  let world = $state<WorldState | null>(fixture?.world ?? null);
  onMount(() => {
    if (!fixture) void call('world_state').then((w) => (world = w)).catch((e) => onerror(String(e)));
  });
  const ruled = $derived(world && (world.laws.gravity_scale !== 1 || world.laws.air_density_scale !== 1 || world.laws.wind_m_s !== 0));
</script>

<div class="backdrop" aria-hidden="true"></div>
<div class="worlds">
  <div class="bar">
    <Toolbar label="Worlds">
      <Button pressed={tab === 'solar'} onclick={() => (tab = 'solar')}>Solar System</Button>
      <Button pressed={tab === 'rules'} onclick={() => (tab = 'rules')}>Rules</Button>
      <Button pressed={tab === 'sky'} onclick={() => (tab = 'sky')}>Sky</Button>
      <Button pressed={tab === 'planets'} onclick={() => (tab = 'planets')}>Planet editor</Button>
    </Toolbar>
    {#if ruled && world}<span class="ruled">Launches use your rules: gravity × {world.laws.gravity_scale}, air × {world.laws.air_density_scale}, wind {world.laws.wind_m_s} m/s</span>{/if}
  </div>
  {#if tab === 'solar'}
    <SolarSystem fixture={fixture?.solar ?? null} {lowDetail} {onerror} />
  {:else if tab === 'rules' && world}
    <Rules initial={world.laws} fixture={fixture?.compare ?? null} {onerror} onapplied={(l) => world && (world = { ...world, laws: l })} />
  {:else if tab === 'sky' && world}
    <Sky initial={world.sky} {onerror} />
  {:else if tab === 'planets'}
    <Planets fixture={fixture?.planets ?? null} {onerror} onflown={(w) => (world = w)} />
  {/if}
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; z-index: -1;
    background: radial-gradient(ellipse at 30% 30%, #10203a 0%, #05080f 65%), #05080f;
  }
  .worlds { display: grid; gap: 16px; pointer-events: auto; color: var(--text-primary); }
  .bar { display: flex; gap: 16px; align-items: center; }
  .ruled { font-size: 13px; color: var(--status-warning); font-weight: 600; }
</style>
