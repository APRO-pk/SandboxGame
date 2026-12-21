<!--
  Survival base: design power, air, water and food for a crew on the Moon or
  Mars, run it day by day, and see which store runs out first and when.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '../glass/Button.svelte';
  import Frame from './Frame.svelte';
  import Readout from './Readout.svelte';
  import { call, type BaseDesign, type BaseEntry, type BaseRun } from '../world/bridge';

  let { fixture = null, onerror }: { fixture?: { bases: BaseEntry[]; base_run: BaseRun } | null; onerror: (m: string) => void } = $props();

  // svelte-ignore state_referenced_locally
  let presets = $state<BaseEntry[]>(fixture?.bases ?? []);
  // svelte-ignore state_referenced_locally
  let d = $state<BaseDesign | null>(fixture ? { ...fixture.bases[0].design } : null);
  // svelte-ignore state_referenced_locally
  let run = $state<BaseRun | null>(fixture?.base_run ?? null);
  let busy = $state(false);

  onMount(async () => {
    if (fixture) return;
    presets = (await call('base_presets')) ?? [];
    if (presets[0]) { d = { ...presets[0].design }; await go(); }
  });

  async function go() {
    if (!d || busy) return;
    busy = true;
    try {
      const r = await call('base_run', d);
      if (r) run = r;
    } catch (e) { onerror(String(e)); }
    busy = false;
  }

  function pick(id: string) {
    const p = presets.find((x) => x.id === id);
    if (p) { d = { ...p.design }; go(); }
  }

  const W = 520, H = 44;
  const series: [keyof BaseRun['days'][number], string, string][] = [
    ['o2_kg', 'Oxygen (kg)', '#56b4e9'],
    ['water_kg', 'Water (kg)', '#56b4e9'],
    ['food_kg', 'Food (kg)', '#56b4e9'],
    ['battery_kwh', 'Battery (kWh)', '#56b4e9'],
  ];
  function path(key: keyof BaseRun['days'][number]): string {
    if (!run || run.days.length < 2) return '';
    const vals = run.days.map((x) => Number(x[key]));
    const max = Math.max(1e-9, ...vals);
    const n = run.days.length - 1;
    return vals.map((v, i) => `${i ? 'L' : 'M'}${((i / n) * W).toFixed(1)},${(H - (v / max) * (H - 6)).toFixed(1)}`).join(' ');
  }
  const last = $derived(run?.days[run.days.length - 1] ?? null);
  const f1 = (v: number) => v.toFixed(1);
</script>

<div class="base">
  {#if d}
    <Frame label="Base design">
      <div class="grid">
        <label>Start from <select onchange={(e) => pick((e.target as HTMLSelectElement).value)}>{#each presets as p (p.id)}<option value={p.id}>{p.name}</option>{/each}</select></label>
        <label>Site <select bind:value={d.site}><option value="moon">Moon</option><option value="mars">Mars</option></select></label>
        <label>Crew <input type="number" min="1" max="12" bind:value={d.crew} /></label>
        <label>Solar (kW) <input type="number" min="0" step="1" bind:value={d.solar_kw} /></label>
        <label>Battery (kWh) <input type="number" min="0" step="10" bind:value={d.battery_kwh} /></label>
        <label>Reactor (kW) <input type="number" min="0" step="1" bind:value={d.reactor_kw} /></label>
        <label>Water recycled (0–1) <input type="number" min="0" max="0.98" step="0.05" bind:value={d.recycling} /></label>
        <label>Greenhouse (m²) <input type="number" min="0" step="5" bind:value={d.greenhouse_m2} /></label>
        <label>Ice mined (kg/day) <input type="number" min="0" step="1" bind:value={d.ice_kg_day} /></label>
        <label>Days <input type="number" min="1" max="1000" bind:value={d.days} /></label>
        <label class="tick"><input type="checkbox" bind:checked={d.electrolysis} /> Make oxygen from water</label>
        <label class="tick"><input type="checkbox" bind:checked={d.sabatier} /> Sabatier reactor</label>
      </div>
      <Button primary disabled={busy} onclick={go}>Run the base</Button>
    </Frame>
  {/if}

  {#if run}
    <Frame label="Stores over time">
      <p class={['verdict', { bad: !!run.ended }]}>{run.verdict}</p>
      {#each series as [k, name, c] (k)}
        <div class="row">
          <span class="name">{name}</span>
          <svg viewBox="0 0 {W} {H}" width={W} height={H} role="img" aria-label="{name} by day">
            <line x1="0" y1={H - 0.5} x2={W} y2={H - 0.5} stroke="rgba(255,255,255,0.15)" />
            <path d={path(k)} fill="none" stroke={run.ended && name.toLowerCase().startsWith(run.ended) ? 'var(--status-critical)' : c} stroke-width="2" />
          </svg>
          <span class="end">{last ? f1(Number(last[k])) : ''}</span>
        </div>
      {/each}
      <p class="axis">Day 1 to day {run.days.length}</p>
    </Frame>
    <Frame label="Each day">
      <div class="readouts">
        <Readout label="Power needed" value={f1(run.power_need_kw)} unit="kW" />
        <Readout label="Oxygen made" value={f1(run.o2_made_kg_day)} unit="kg/day" />
        <Readout label="Water back" value={f1(run.water_back_kg_day)} unit="kg/day" />
        <Readout label="Food grown" value={f1(run.food_grown_kg_day)} unit="kg/day" />
        {#if last}<Readout label="Oxygen left" value={f1(last.o2_kg)} unit="kg" status={run.ended === 'oxygen' ? 'critical' : 'normal'} note={run.ended === 'oxygen' ? 'Ran out' : ''} />{/if}
        {#if last}<Readout label="Food left" value={f1(last.food_kg)} unit="kg" status={run.ended === 'food' ? 'critical' : 'normal'} note={run.ended === 'food' ? 'Ran out' : ''} />{/if}
      </div>
    </Frame>
  {/if}
</div>

<style>
  .base { display: grid; grid-template-columns: minmax(300px, 380px) 1fr; gap: 16px; align-items: start; }
  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px 12px; margin-bottom: 12px; }
  label { display: grid; gap: 3px; font-size: 12px; color: var(--text-secondary); }
  label.tick { display: flex; align-items: center; gap: 6px; grid-column: span 2; color: var(--text-primary); font-size: 13px; }
  input[type='number'], select { font: inherit; font-size: 14px; color: var(--text-primary); background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.18); border-radius: 6px; padding: 4px 6px; }
  .verdict { margin: 0 0 8px; font-weight: 600; color: var(--status-good); }
  .verdict.bad { color: var(--status-critical); }
  svg { max-width: 100%; height: auto; display: block; }
  .row { display: grid; grid-template-columns: 110px 1fr 70px; align-items: center; gap: 10px; margin-bottom: 6px; }
  .name { font-size: 12px; color: var(--text-secondary); padding-bottom: 2px; }
  .end { font-size: 14px; font-variant-numeric: tabular-nums; text-align: right; }
  .axis { margin: 2px 0 0 120px; font-size: 11px; color: var(--text-secondary); }
  .readouts { display: grid; grid-template-columns: repeat(3, auto); gap: 12px 20px; }
</style>
