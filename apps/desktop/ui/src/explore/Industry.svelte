<!-- Industrial plants (Haber–Bosch, contact process) and electrolysis cells: the trade-offs a chemical engineer makes. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '../glass/Button.svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Readout from '../vehicles/Readout.svelte';
  import Chart from './Chart.svelte';
  import Field from './Field.svelte';
  import { num, type Run } from './run';
  let { run, onerror }: { run: Run; onerror: (m: string) => void } = $props();

  type Plant = { id: string; name: string; equation: string; real: string };
  type PlantRun = { equilibrium_conversion: number; single_pass_conversion: number; overall_conversion: number; tonnes_per_day: number; heat_mw: number; compressor_mw: number; working: string[]; real: string; curve: [number, number, number][] };
  let plants = $state<Plant[]>([]);
  let cells = $state<{ id: string; name: string; product: string }[]>([]);
  let plant = $state('haber'); let temp = $state(450); let pres = $state(200); let cat = $state(true); let recycle = $state(true);
  let pr = $state<PlantRun | null>(null);
  let cell = $state('copper'); let amps = $state(10); let hours = $state(1); let eff = $state(95);
  let el = $state<{ grams: number; kwh: number; kwh_per_kg: number; working: string[] } | null>(null);
  const err = (e: unknown) => onerror(String(e));
  async function goPlant() { try { pr = await run('plant', { plant, temp_c: temp, pressure_bar: pres, catalyst: cat, recycle, feed_kmol_h: 1000 }); } catch (e) { err(e); } }
  async function goCell() { try { el = await run('electrolysis', { cell, amps, hours, efficiency: eff / 100 }); } catch (e) { err(e); } }
  onMount(async () => {
    try { const l = await run('industry_list'); plants = l.plants; cells = l.cells; } catch (e) { err(e); }
    await Promise.all([goPlant(), goCell()]);
  });
  const p = $derived(plants.find((x) => x.id === plant));
</script>

<div class="cols">
  <Frame label="Plant">
    <div class="row">{#each plants as x (x.id)}<Button small pressed={plant === x.id} onclick={() => { plant = x.id; temp = x.id === 'haber' ? 450 : 430; pres = x.id === 'haber' ? 200 : 2; goPlant(); }}>{x.name}</Button>{/each}</div>
    {#if p}<p class="eq">{p.equation.replace('->', '→')}</p>{/if}
    <Field label="Reactor temperature" bind:value={temp} unit="°C" step={10} />
    <Field label="Pressure" bind:value={pres} unit="bar" step={10} />
    <div class="row">
      <Button small pressed={cat} onclick={() => { cat = !cat; goPlant(); }}>Catalyst</Button>
      <Button small pressed={recycle} onclick={() => { recycle = !recycle; goPlant(); }}>Recycle unreacted gas</Button>
      <Button small primary onclick={goPlant}>Run the plant</Button>
    </div>
    {#if pr}
      <div class="grid">
        <Readout label="Could react" value={num(pr.equilibrium_conversion * 100)} unit="%" note="At balance" />
        <Readout label="Reacts per pass" value={num(pr.single_pass_conversion * 100)} unit="%" />
        <Readout label="Overall" value={num(pr.overall_conversion * 100)} unit="%" />
      </div>
      <div class="grid">
        <Readout label="Product" value={num(pr.tonnes_per_day)} unit="t/day" />
        <Readout label="Heat given out" value={num(pr.heat_mw, 1)} unit="MW" />
        <Readout label="Compressors" value={num(pr.compressor_mw, 1)} unit="MW" />
      </div>
      <Chart width={460} height={170} xLabel="Temperature, °C" yLabel="Share reacted" yDigits={1} yMax={1}
        series={[{ label: 'At balance', points: pr.curve.map((c) => [c[0], c[1]]), dash: true, color: 'var(--accent-orange)' }, { label: 'Per pass', points: pr.curve.map((c) => [c[0], c[2]]) }]} />
      <p class="why">Hotter is faster but shifts the balance back. {pr.real}</p>
    {/if}
  </Frame>
  <Frame label="Electrolysis">
    <label class="pick">Cell <select bind:value={cell} onchange={goCell}>{#each cells as c (c.id)}<option value={c.id}>{c.name}</option>{/each}</select></label>
    <Field label="Current" bind:value={amps} unit="A" />
    <Field label="Time" bind:value={hours} unit="h" step={0.5} />
    <Field label="Efficiency" bind:value={eff} unit="%" min={1} max={100} />
    <div class="row"><Button small primary onclick={goCell}>Run the cell</Button></div>
    {#if el}
      <div class="grid">
        <Readout label="Made" value={num(el.grams, 1)} unit="g" />
        <Readout label="Energy" value={num(el.kwh, 3)} unit="kWh" />
        <Readout label="Per kilogram" value={num(el.kwh_per_kg, 1)} unit="kWh" />
      </div>
      <details><summary>Show the working</summary><ol>{#each el.working as w (w)}<li>{w}</li>{/each}</ol></details>
    {/if}
  </Frame>
</div>

<style>
  .cols { display: flex; gap: 14px; flex-wrap: wrap; align-items: flex-start; }
  .eq { font-size: 16px; margin: 4px 0 8px; }
  .grid { display: flex; gap: 16px; margin: 8px 0; }
  .row { display: flex; gap: 6px; margin: 8px 0; flex-wrap: wrap; }
  .pick { display: grid; gap: 4px; font-size: 13px; color: var(--text-secondary); margin-bottom: 6px; }
  select { padding: 4px; background: rgba(255, 255, 255, 0.08); color: var(--text-primary); border: 1px solid rgba(255, 255, 255, 0.22); border-radius: 4px; font: inherit; }
  details { font-size: 13px; color: var(--text-secondary); } ol { padding-left: 18px; margin: 4px 0; max-width: 46ch; }
  .why { color: var(--text-secondary); font-size: 13px; max-width: 56ch; margin: 6px 0 0; }
</style>
