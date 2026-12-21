<!-- The imaginary chemistry lab: change a substance's energy and see what would happen. Always labelled IMAGINARY. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '../glass/Button.svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Readout from '../vehicles/Readout.svelte';
  import Field from './Field.svelte';
  import { num, type Run } from './run';
  let { run, onerror }: { run: Run; onerror: (m: string) => void } = $props();

  type Sub = { id: string; name: string; formula: string; dhf: number };
  type Side = { flame_k: number | null; isp_vacuum_s: number | null; dh_kj_per_mol: number | null; heat_kj: number | null; note: string };
  type Cmp = { label: string; real: Side; imaginary: Side; edits: [string, number, number][] };
  let subs = $state<Sub[]>([]);
  let target = $state('methane'); let value = $state(150);
  let edits = $state<{ id: string; dhf_kj_mol: number }[]>([{ id: 'methane', dhf_kj_mol: 150 }]);
  let fuel = $state('methane'); let ox = $state('oxygen'); let of = $state(3.4);
  let cmp = $state<Cmp | null>(null);
  async function go() { try { cmp = await run('imaginary_engine', { fuel, oxidiser: ox, of, edits }); } catch (e) { onerror(String(e)); } }
  onMount(async () => { try { subs = await run('imaginary_list'); } catch (e) { onerror(String(e)); } await go(); });
  function add() { edits = [...edits.filter((e) => e.id !== target), { id: target, dhf_kj_mol: value }]; go(); }
  const real = $derived(subs.find((s) => s.id === target)?.dhf);
  const fuels = $derived(subs.filter((s) => ['hydrogen', 'methane', 'kerosene', 'ethanol', 'hydrazine', 'propane', 'udmh', 'mmh', 'ammonia', 'octane'].includes(s.id)));
  const oxes = $derived(subs.filter((s) => ['oxygen', 'dinitrogen_tetroxide', 'hydrogen_peroxide', 'nitrous_oxide', 'fluorine'].includes(s.id)));
</script>

<div class="banner" role="note"><strong>IMAGINARY</strong> Not real chemistry. These substances do not exist; nothing here changes the real tables or any flight.</div>
<div class="cols">
  <Frame label="Change a substance">
    <label class="pick">Substance <select bind:value={target}>{#each subs as s (s.id)}<option value={s.id}>{s.name} ({s.formula})</option>{/each}</select></label>
    <p class="why">Real energy of formation: {real === undefined ? '–' : `${num(real, 1)} kJ/mol`}</p>
    <Field label="Imaginary value" bind:value={value} unit="kJ/mol" step={10} min={-3000} max={1000} />
    <div class="row"><Button primary onclick={add}>Make it imaginary</Button></div>
    {#if edits.length}
      <ul>{#each edits as e (e.id)}<li>{subs.find((s) => s.id === e.id)?.name ?? e.id}: {num(e.dhf_kj_mol)} kJ/mol <Button small onclick={() => { edits = edits.filter((x) => x.id !== e.id); go(); }}>Undo</Button></li>{/each}</ul>
    {/if}
  </Frame>
  <Frame label="Engine: real against imaginary">
    <div class="two">
      <label class="pick">Fuel <select bind:value={fuel} onchange={go}>{#each fuels as s (s.id)}<option value={s.id}>{s.name}</option>{/each}</select></label>
      <label class="pick">Oxidiser <select bind:value={ox} onchange={go}>{#each oxes as s (s.id)}<option value={s.id}>{s.name}</option>{/each}</select></label>
    </div>
    <Field label="Oxidiser to fuel" bind:value={of} step={0.1} min={0.1} />
    <div class="row"><Button small primary onclick={go}>Compare</Button></div>
    {#if cmp}
      <div class="sides">
        <div><h4>Real</h4>
          <Readout label="Flame" value={cmp.real.flame_k === null ? '–' : num(cmp.real.flame_k)} unit="K" />
          <Readout label="Efficiency in vacuum" value={cmp.real.isp_vacuum_s === null ? '–' : num(cmp.real.isp_vacuum_s)} unit="s" />
        </div>
        <div class="im"><h4>Imaginary</h4>
          <Readout label="Flame" value={cmp.imaginary.flame_k === null ? '–' : num(cmp.imaginary.flame_k)} unit="K" />
          <Readout label="Efficiency in vacuum" value={cmp.imaginary.isp_vacuum_s === null ? '–' : num(cmp.imaginary.isp_vacuum_s)} unit="s" />
        </div>
      </div>
      {#if cmp.real.note || cmp.imaginary.note}<p class="why">{cmp.imaginary.note || cmp.real.note}</p>{/if}
      <p class="why">A substance with more stored energy (a higher energy of formation) releases more when it burns, so the flame is hotter and the exhaust faster. Simple model: no splitting of hot gas, so both flames read high.</p>
    {/if}
  </Frame>
</div>

<style>
  .banner { margin-bottom: 12px; padding: 8px 12px; border: 1.5px dashed var(--accent-reddish-purple); color: var(--text-primary); background: rgba(80, 20, 70, 0.55); font-size: 14px; max-width: 900px; }
  .banner strong { color: var(--accent-reddish-purple); letter-spacing: 0.14em; margin-right: 8px; }
  .cols { display: flex; gap: 14px; flex-wrap: wrap; align-items: flex-start; }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .sides { display: grid; grid-template-columns: 1fr 1fr; gap: 18px; margin-top: 6px; }
  .sides > div { display: grid; gap: 8px; }
  .im { border-left: 2px dashed var(--accent-reddish-purple); padding-left: 12px; }
  h4 { margin: 0; font-size: 12px; letter-spacing: 0.1em; text-transform: uppercase; color: var(--text-secondary); }
  .im h4 { color: var(--accent-reddish-purple); }
  .row { display: flex; gap: 6px; margin: 8px 0; }
  ul { list-style: none; padding: 0; margin: 6px 0 0; display: grid; gap: 6px; font-size: 14px; }
  .pick { display: grid; gap: 4px; font-size: 13px; color: var(--text-secondary); margin-bottom: 6px; }
  select { padding: 4px; background: rgba(255, 255, 255, 0.08); color: var(--text-primary); border: 1px solid rgba(255, 255, 255, 0.22); border-radius: 4px; font: inherit; max-width: 260px; }
  .why { color: var(--text-secondary); font-size: 13px; max-width: 48ch; margin: 6px 0 0; }
</style>
