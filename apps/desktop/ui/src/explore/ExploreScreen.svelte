<!-- The Explore screen: the dream-list tools, one tab each. -->
<script lang="ts">
  import Button from '../glass/Button.svelte';
  import Toolbar from '../glass/Toolbar.svelte';
  import NBody from './NBody.svelte';
  import Sky from './Sky.svelte';
  import Radiation from './Radiation.svelte';
  import Fluids from './Fluids.svelte';
  import Light from './Light.svelte';
  import Stand from './Stand.svelte';
  import Industry from './Industry.svelte';
  import Imaginary from './Imaginary.svelte';
  import Coach from './Coach.svelte';
  import { live, type Run } from './run';

  export type Tab = 'nbody' | 'sky' | 'radiation' | 'fluids' | 'light' | 'stand' | 'industry' | 'imaginary' | 'coach';
  let { initialTab = 'nbody', run = live, onerror }: { initialTab?: Tab; run?: Run; onerror: (m: string) => void } = $props();
  // svelte-ignore state_referenced_locally
  let tab = $state<Tab>(initialTab);
  const TABS: [Tab, string][] = [['nbody', 'Gravity'], ['sky', 'Galaxy'], ['radiation', 'Radiation'], ['fluids', 'Fluids'], ['light', 'Light'], ['stand', 'Test stand'], ['industry', 'Industry'], ['imaginary', 'Imaginary lab'], ['coach', 'Coach']];
</script>

<div class="screen">
  <Toolbar label="Explore tools">
    {#each TABS as [t, name] (t)}<Button pressed={tab === t} onclick={() => (tab = t)}>{name}</Button>{/each}
  </Toolbar>
  <div class="body">
    {#if tab === 'nbody'}<NBody {run} {onerror} />
    {:else if tab === 'sky'}<Sky {run} {onerror} />
    {:else if tab === 'radiation'}<Radiation {run} {onerror} />
    {:else if tab === 'fluids'}<Fluids {run} {onerror} />
    {:else if tab === 'light'}<Light {run} {onerror} />
    {:else if tab === 'stand'}<Stand {run} {onerror} />
    {:else if tab === 'industry'}<Industry {run} {onerror} />
    {:else if tab === 'imaginary'}<Imaginary {run} {onerror} />
    {:else}<Coach {run} {onerror} />{/if}
  </div>
</div>

<style>
  .screen { display: grid; gap: 12px; }
  .body { min-height: 200px; }
</style>
