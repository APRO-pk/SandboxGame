<!-- Radiation belts as a design limit: how much dose an orbit collects, and which chips survive it. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '../glass/Button.svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Readout from '../vehicles/Readout.svelte';
  import Chart from './Chart.svelte';
  import Field from './Field.svelte';
  import { num, type Run } from './run';
  let { run, onerror }: { run: Run; onerror: (m: string) => void } = $props();

  type Dose = { krad_per_year: number; mission_krad: number; shares: [number, number, number]; time_in_belts: number; period_h: number; profile: [number, number][]; parts: [string, number, boolean][] };
  let planet = $state('earth');
  let perigee = $state(250);
  let apogee = $state(35786);
  let shield = $state(2);
  let years = $state(1);
  let d = $state<Dose | null>(null);
  async function go() { try { d = await run('radiation', { planet, perigee_km: perigee, apogee_km: apogee, shield_mm: shield, years }); } catch (e) { onerror(String(e)); } }
  onMount(go);
  const presets: [string, number, number][] = [['Space station', 400, 420], ['GPS', 20180, 20200], ['Transfer to geostationary', 250, 35786], ['Geostationary', 35786, 35786]];
</script>

<div class="cols">
  <div class="side">
    <Frame label="Orbit and shielding">
      <div class="row">
        <Button small pressed={planet === 'earth'} onclick={() => { planet = 'earth'; go(); }}>Earth</Button>
        <Button small pressed={planet === 'jupiter'} onclick={() => { planet = 'jupiter'; go(); }}>Jupiter</Button>
      </div>
      <div class="row">{#each presets as [n, p, a] (n)}<Button small onclick={() => { perigee = p; apogee = a; go(); }}>{n}</Button>{/each}</div>
      <Field label="Lowest point" bind:value={perigee} unit="km" step={100} />
      <Field label="Highest point" bind:value={apogee} unit="km" step={100} />
      <Field label="Aluminium shield" bind:value={shield} unit="mm" step={0.5} min={0} />
      <Field label="Mission length" bind:value={years} unit="years" step={1} min={0.1} />
      <Button primary onclick={go}>Work out the dose</Button>
    </Frame>
  </div>
  {#if d}
    <Frame label="Dose along the orbit">
      <div class="grid">
        <Readout label="Each year" value={num(d.krad_per_year, 1)} unit="krad" />
        <Readout label="Whole mission" value={num(d.mission_krad, 1)} unit="krad" />
        <Readout label="Time in the belts" value={num(d.time_in_belts * 100)} unit="%" />
        <Readout label="One orbit" value={num(d.period_h, 1)} unit="h" />
      </div>
      <Chart xLabel="Height, km (log)" yLabel="krad a year" xLog series={[{ label: 'Belts', points: d.profile }]} />
      <p class="why">From the inner belt (protons) {num(d.shares[0] * 100)}%, the outer belt (electrons) {num(d.shares[1] * 100)}%, cosmic rays {num(d.shares[2] * 100)}%. More shield stops electrons much better than protons.</p>
    </Frame>
    <Frame label="Will the electronics survive?">
      <ul>
        {#each d.parts as [name, tol, ok] (name)}
          <li><span class={ok ? 'good' : 'bad'}>{ok ? 'Survives' : 'Fails'}</span> {name} <small>up to {num(tol)} krad</small></li>
        {/each}
      </ul>
    </Frame>
  {/if}
</div>

<style>
  .cols { display: flex; gap: 14px; flex-wrap: wrap; align-items: flex-start; }
  .side { width: 330px; }
  .grid { display: flex; gap: 14px; margin-bottom: 10px; }
  .row { display: flex; gap: 6px; margin-bottom: 8px; flex-wrap: wrap; }
  ul { list-style: none; padding: 0; margin: 0; display: grid; gap: 8px; font-size: 14px; }
  small { color: var(--text-secondary); }
  .good { color: var(--status-good); font-weight: 600; }
  .bad { color: var(--status-critical); font-weight: 600; }
  .why { color: var(--text-secondary); font-size: 13px; max-width: 52ch; margin: 6px 0 0; }
</style>
