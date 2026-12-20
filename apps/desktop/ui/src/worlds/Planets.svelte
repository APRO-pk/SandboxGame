<!-- The planet editor: build a world from layers and fly from it. -->
<script lang="ts">
  import Frame from '../vehicles/Frame.svelte';
  import Readout from '../vehicles/Readout.svelte';
  import Button from '../glass/Button.svelte';
  import { onMount } from 'svelte';
  import { call, type PlanetDesign, type PlanetEntry, type PlanetReport, type WorldState } from '../world/bridge';

  let { fixture = null, onerror, onflown }:
    { fixture?: PlanetEntry[] | null; onerror: (m: string) => void; onflown: (w: WorldState) => void } = $props();

  // svelte-ignore state_referenced_locally
  let presets = $state<PlanetEntry[]>(fixture ?? []);
  // svelte-ignore state_referenced_locally
  let design = $state<PlanetDesign | null>(fixture ? structuredClone(fixture[0].design) : null);
  // svelte-ignore state_referenced_locally
  let report = $state<PlanetReport | null>(fixture ? fixture[0].report : null);
  // svelte-ignore state_referenced_locally
  let picked = $state(fixture ? fixture[0].id : '');
  let problem = $state('');

  onMount(() => {
    if (fixture) return;
    void call('planet_presets').then((p) => {
      presets = p ?? [];
      if (presets.length) choose(presets[0]);
    }).catch((e) => onerror(String(e)));
  });

  const materials: [string, string, string][] = [
    ['iron', 'Iron', '#b9b2a6'], ['rock', 'Rock', '#a2683f'], ['water', 'Water', '#3d7fd0'], ['ice', 'Ice', '#cfe6f5'], ['gas', 'Hydrogen and helium', '#d9b779'],
  ];
  const airs: [string, string][] = [['nitrogen', 'Nitrogen and oxygen'], ['carbon_dioxide', 'Carbon dioxide'], ['hydrogen', 'Hydrogen']];
  const colour = (m: string) => materials.find((x) => x[0] === m)?.[2] ?? '#888';

  function choose(e: PlanetEntry) {
    picked = e.id;
    design = structuredClone($state.snapshot(e.design));
    report = e.report;
    problem = '';
  }
  async function work() {
    if (!design || fixture) return;
    picked = '';
    try {
      report = await call('planet_report', $state.snapshot(design));
      problem = '';
    } catch (e) {
      problem = String(e);
    }
  }
  function addLayer() {
    if (!design || design.layers.length >= 8) return;
    design.layers.push({ material: 'rock', thickness_km: 500 });
    void work();
  }
  function removeLayer(i: number) {
    if (!design || design.layers.length <= 1) return;
    design.layers.splice(i, 1);
    void work();
  }
  async function fly() {
    if (!design) return;
    try {
      const w = await call('planet_fly', $state.snapshot(design));
      if (w) onflown(w);
    } catch (e) {
      onerror(String(e));
    }
  }

  // The cross-section: rings drawn from the outside in.
  const rings = $derived.by(() => {
    if (!design) return [];
    const total = design.layers.reduce((a, l) => a + l.thickness_km, 0) || 1;
    let r = 0;
    const out = design.layers.map((l) => { r += l.thickness_km; return { r: (r / total) * 120, m: l.material }; });
    return out.reverse();
  });
  const f = (x: number, d = 1) => x.toLocaleString('en-GB', { maximumFractionDigits: d, minimumFractionDigits: d });
</script>

<div class="cols">
  <Frame label="Planets">
    <ul class="presets">
      {#each presets as p (p.id)}
        <li><button type="button" class={['p', { on: picked === p.id }]} onclick={() => choose(p)}>
          <span class="t">{p.design.name}</span><span class="m">{f(p.report.gravity_g, 2)} g · {f(p.report.radius_km, 0)} km</span>
        </button></li>
      {/each}
    </ul>
    {#if design}
      <label class="name">Name <input bind:value={design.name} maxlength="40" onchange={work} /></label>
      <h4>Layers, centre outwards</h4>
      <ol class="layers">
        {#each design.layers as l, i (i)}
          <li>
            <span class="sw" style:background={colour(l.material)}></span>
            <select aria-label={`Layer ${i + 1} material`} bind:value={l.material} onchange={work}>{#each materials as [v, n] (v)}<option value={v}>{n}</option>{/each}</select>
            <input aria-label={`Layer ${i + 1} thickness`} type="number" min="1" max="100000" bind:value={l.thickness_km} onchange={work} /> km
            <button type="button" class="x" aria-label={`Remove layer ${i + 1}`} onclick={() => removeLayer(i)}>×</button>
          </li>
        {/each}
      </ol>
      <Button small onclick={addLayer} disabled={design.layers.length >= 8}>+ Layer</Button>
      <div class="grid">
        <label>Day <input type="number" min="1" max="10000" step="0.1" bind:value={design.day_hours} onchange={work} /> h</label>
        <label>Air <input type="number" min="0" max="100" step="0.01" bind:value={design.air_bar} onchange={work} /> bar</label>
        <label class="wide">Air made of <select bind:value={design.air} onchange={work}>{#each airs as [v, n] (v)}<option value={v}>{n}</option>{/each}</select></label>
      </div>
      {#if problem}<p class="err" role="alert">{problem}</p>{/if}
    {/if}
  </Frame>

  <Frame label="Cross-section">
    <svg viewBox="-130 -130 260 260" role="img" aria-label="The planet's layers, cut in half">
      {#each rings as ring, i (i)}<circle r={ring.r} fill={colour(ring.m)} stroke="rgba(5,8,15,0.6)" stroke-width="1" />{/each}
      {#if design && design.air_bar > 0}<circle r="124" fill="none" stroke="rgba(150,200,255,0.45)" stroke-width={Math.min(8, 1 + design.air_bar * 2)} />{/if}
    </svg>
    {#if report}
      <ul class="share">
        {#each design?.layers ?? [] as l, i (i)}<li><span class="sw" style:background={colour(l.material)}></span>{materials.find((m) => m[0] === l.material)?.[1]}: {f((report.layer_mass_share[i] ?? 0) * 100, 0)} % of the mass</li>{/each}
      </ul>
    {/if}
  </Frame>

  <Frame label="What it is like">
    {#if report}
      <div class="readouts">
        <Readout label="Gravity" value={f(report.gravity_m_s2, 2)} unit="m/s²" note={`${f(report.gravity_g, 2)} × Earth`} status={report.gravity_g > 3 ? 'warning' : 'normal'} />
        <Readout label="Escape speed" value={f(report.escape_km_s, 1)} unit="km/s" />
        <Readout label="Orbit speed" value={f(report.orbit_km_s, 1)} unit="km/s" />
        <Readout label="Mass" value={f(report.mass_earths, 2)} unit="Earths" />
        <Readout label="Density" value={f(report.density_kg_m3, 0)} unit="kg/m³" />
        <Readout label="Stays overhead at" value={report.stationary_km === null ? '—' : f(report.stationary_km, 0)} unit={report.stationary_km === null ? '' : 'km'} />
        <Readout label="Air at the ground" value={f(report.air_density_kg_m3, 2)} unit="kg/m³" status={report.keeps_air ? 'normal' : 'warning'} note={design && design.air_bar > 0 ? (report.keeps_air ? 'Kept' : 'Leaks away') : ''} />
      </div>
      <ul class="notes">{#each report.notes as n, i (i)}<li>{n}</li>{/each}</ul>
      <Button primary onclick={fly}>Fly from here</Button>
      <p class="why">Launches then use gravity × {f(report.gravity_scale, 2)} and air × {f(report.air_density_scale, 2)}.</p>
    {/if}
  </Frame>
</div>

<style>
  .cols { display: grid; grid-template-columns: minmax(300px, 1.1fr) minmax(260px, 1fr) minmax(300px, 1.1fr); gap: 16px; align-items: start; }
  ul, ol { list-style: none; margin: 0; padding: 0; }
  .presets { display: grid; grid-template-columns: 1fr 1fr; gap: 4px; margin-bottom: 10px; }
  .p { all: unset; box-sizing: border-box; width: 100%; cursor: pointer; display: grid; padding: 5px 8px; border-left: 3px solid transparent; background: rgba(120, 170, 230, 0.05); }
  .p.on { border-left-color: var(--accent-sky-blue); background: rgba(120, 170, 230, 0.14); }
  .p:focus-visible { outline: 2px solid var(--accent-sky-blue); }
  .t { font-size: 14px; }
  .m { font-size: 12px; color: var(--text-secondary); }
  h4 { margin: 10px 0 6px; font-size: 12px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-secondary); font-weight: 600; }
  .layers { display: grid; gap: 4px; margin-bottom: 8px; }
  .layers li { display: flex; gap: 6px; align-items: center; font-size: 13px; color: var(--text-secondary); }
  .sw { width: 12px; height: 12px; display: inline-block; flex: none; margin-right: 6px; }
  .x { all: unset; cursor: pointer; padding: 0 6px; color: var(--text-secondary); }
  .x:hover, .x:focus-visible { color: var(--text-primary); }
  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin-top: 10px; }
  .wide { grid-column: 1 / -1; }
  label { font-size: 13px; color: var(--text-secondary); display: flex; gap: 6px; align-items: center; }
  .name { margin-top: 6px; }
  input, select { font: inherit; color: var(--text-primary); background: rgba(4, 10, 20, 0.7); border: 1px solid rgba(140, 180, 230, 0.35); padding: 3px 6px; }
  input[type='number'] { width: 76px; }
  .name input { flex: 1; }
  svg { width: 100%; max-width: 280px; display: block; margin: 0 auto; }
  .share { display: grid; gap: 3px; margin-top: 10px; font-size: 13px; }
  .share li { display: flex; align-items: center; }
  .readouts { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin-bottom: 10px; }
  .notes { display: grid; gap: 6px; margin: 0 0 10px; font-size: 13px; color: var(--text-secondary); max-width: 44ch; }
  .why { font-size: 12px; color: var(--text-secondary); margin: 8px 0 0; }
  .err { color: var(--status-critical); font-size: 13px; }
</style>
