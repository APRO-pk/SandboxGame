<!-- Real test-stand data: paste a thrust curve from your own motor test and compare it with the game's model. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '../glass/Button.svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Readout from '../vehicles/Readout.svelte';
  import Chart from './Chart.svelte';
  import Field from './Field.svelte';
  import { num, type Run } from './run';
  let { run, onerror }: { run: Run; onerror: (m: string) => void } = $props();

  type Report = { peak_n: number; burn_s: number; impulse_ns: number; average_n: number; class: string; measured_isp_s: number; simulated: [number, number][]; simulated_impulse_ns: number; efficiency: number; apogee_measured_m: number; apogee_simulated_m: number; working: string[] };
  let propList = $state<{ id: string; name: string; isp_s: number }[]>([]);
  let csv = $state(''); let prop = $state('black_powder');
  let pg = $state(12.5); let dry = $state(60); let dia = $state(24);
  let res = $state<{ curve: { points: [number, number][]; notes: string[] }; report: Report } | null>(null);
  let problem = $state('');
  async function go() {
    problem = '';
    try { res = await run('stand', { csv, propellant: prop, prop_g: pg, dry_g: dry, diameter_mm: dia }); } catch (e) { problem = String(e).replace(/^Error: /, ''); }
  }
  onMount(async () => {
    try { const l = await run('stand_list'); propList = l.propellants; csv = l.example; } catch (e) { onerror(String(e)); }
    await go();
  });
</script>

<div class="cols">
  <div class="side">
    <Frame label="Your test data">
      <label class="pick">Time and thrust, one pair a line (s or ms; N, kgf, lbf or g)
        <textarea bind:value={csv} rows="9" spellcheck="false"></textarea>
      </label>
      <label class="pick">Propellant <select bind:value={prop}>{#each propList as p (p.id)}<option value={p.id}>{p.name}</option>{/each}</select></label>
      <Field label="Propellant mass" bind:value={pg} unit="g" step={0.5} />
      <Field label="Rocket without it" bind:value={dry} unit="g" step={5} />
      <Field label="Body width" bind:value={dia} unit="mm" />
      <div class="row"><Button primary onclick={go}>Compare</Button></div>
      {#if problem}<p class="warn">{problem}</p>{/if}
    </Frame>
  </div>
  {#if res}
    {@const r = res.report}
    <Frame label="Measured against the model">
      <Chart width={480} height={200} xLabel="Seconds" yLabel="Thrust, N" xDigits={1} series={[{ label: 'Measured', points: res.curve.points }, { label: 'Model', points: r.simulated, dash: true, color: 'var(--accent-orange)' }]} />
      <div class="grid">
        <Readout label="Motor class" value={r.class} />
        <Readout label="Total push" value={num(r.impulse_ns, 2)} unit="N·s" note={`Model ${num(r.simulated_impulse_ns, 2)}`} />
        <Readout label="Peak" value={num(r.peak_n, 1)} unit="N" />
        <Readout label="Burn" value={num(r.burn_s, 2)} unit="s" />
      </div>
      <div class="grid">
        <Readout label="Measured efficiency" value={num(r.measured_isp_s)} unit="s" note={`${num(r.efficiency * 100)}% of the model`} />
        <Readout label="Height, your data" value={num(r.apogee_measured_m)} unit="m" />
        <Readout label="Height, model" value={num(r.apogee_simulated_m)} unit="m" />
      </div>
      {#each res.curve.notes as nte (nte)}<p class="warn">{nte}</p>{/each}
      <details><summary>Show the working</summary><ol>{#each r.working as w (w)}<li>{w}</li>{/each}</ol></details>
    </Frame>
  {/if}
</div>

<style>
  .cols { display: flex; gap: 14px; flex-wrap: wrap; align-items: flex-start; }
  .side { width: 360px; }
  textarea { width: 100%; box-sizing: border-box; background: rgba(0, 0, 0, 0.35); color: var(--text-primary); border: 1px solid rgba(255, 255, 255, 0.22); border-radius: 4px; font: 12px/1.4 ui-monospace, monospace; }
  .grid { display: flex; gap: 16px; margin: 10px 0 0; flex-wrap: wrap; }
  .row { display: flex; gap: 6px; margin: 8px 0; }
  .pick { display: grid; gap: 4px; font-size: 13px; color: var(--text-secondary); margin-bottom: 6px; }
  select { padding: 4px; background: rgba(255, 255, 255, 0.08); color: var(--text-primary); border: 1px solid rgba(255, 255, 255, 0.22); border-radius: 4px; font: inherit; }
  details { font-size: 13px; color: var(--text-secondary); margin-top: 8px; } ol { padding-left: 18px; margin: 4px 0; }
  .warn { color: var(--status-warning); font-size: 13px; margin: 4px 0; }
</style>
