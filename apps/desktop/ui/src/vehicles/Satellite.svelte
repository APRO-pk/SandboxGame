<!--
  Satellite: design the power and heat, pick an orbit, and see a few orbits
  of battery charge and temperature, with the Earth's shadow shaded.
-->
<script lang="ts">
  import Button from '../glass/Button.svelte';
  import Frame from './Frame.svelte';
  import Readout from './Readout.svelte';
  import { call, type SatAsk, type SatReport } from '../world/bridge';
  import { num, lerp } from './fmt';

  let { fixture = null, onerror }: { fixture?: { ask: SatAsk; report: SatReport } | null; onerror: (m: string) => void } = $props();

  let ask = $state<SatAsk>(fixture?.ask ?? {
    panel_m2: 1.2, cell_efficiency: 0.29, battery_wh: 100, load_w: 80, radiator_m2: 1,
    absorptivity: 0.3, emissivity: 0.8, mass_kg: 100, altitude_km: 400, beta_deg: 0, orbits: 3,
  });
  let report = $state<SatReport | null>(fixture?.report ?? null);

  async function run() {
    try {
      report = await call('sat_run', $state.snapshot(ask));
    } catch (e) {
      onerror(String(e));
    }
  }

  const fields: [keyof SatAsk, string, string, number][] = [
    ['panel_m2', 'Solar panels', 'm²', 0.1],
    ['cell_efficiency', 'Cell efficiency', '0–1', 0.01],
    ['battery_wh', 'Battery', 'Wh', 10],
    ['load_w', 'Electrical load', 'W', 5],
    ['radiator_m2', 'Radiator', 'm²', 0.1],
    ['absorptivity', 'Absorbs sunlight', '0–1', 0.05],
    ['emissivity', 'Radiates heat', '0–1', 0.05],
    ['mass_kg', 'Mass', 'kg', 10],
    ['altitude_km', 'Orbit height', 'km', 50],
    ['beta_deg', 'Beta angle', '°', 5],
    ['orbits', 'Orbits to fly', '', 1],
  ];

  // The chart: 640 x 220, charge on the left axis, temperature on the right.
  const W = 640, H = 220, L = 44, R = 48, T = 12, B = 28;
  const TMIN = -40, TMAX = 80;
  const end = $derived(report?.samples.at(-1)?.t_min ?? 1);
  const x = (t: number) => lerp(t, 0, end, L, W - R);
  const yc = (p: number) => lerp(p, 0, 100, H - B, T);
  const yt = (c: number) => lerp(Math.max(TMIN, Math.min(TMAX, c)), TMIN, TMAX, H - B, T);
  const shadows = $derived.by(() => {
    const out: [number, number][] = [];
    let from: number | null = null;
    for (const s of report?.samples ?? []) {
      if (!s.sunlit && from === null) from = s.t_min;
      if (s.sunlit && from !== null) { out.push([from, s.t_min]); from = null; }
    }
    if (from !== null) out.push([from, end]);
    return out;
  });
  const path = (f: (s: SatReport['samples'][number]) => number) =>
    (report?.samples ?? []).map((s, i) => `${i ? 'L' : 'M'}${x(s.t_min).toFixed(1)},${f(s).toFixed(1)}`).join('');
  const balance = $derived(report ? report.mean_solar_w - report.load_w : 0);
</script>

<div class="sat">
  <Frame label="Design and orbit">
    <div class="form">
      {#each fields as [k, label, unit, step] (k)}
        <label>{label}<span><input type="number" {step} bind:value={ask[k]} /> {unit}</span></label>
      {/each}
    </div>
    <Button primary onclick={run}>Fly the orbits</Button>
  </Frame>

  {#if report}
    <Frame label="Power and heat">
      <div class="readouts">
        <Readout label="Orbit" value={num(report.period_min, 1)} unit="min" />
        <Readout label="In shadow" value={num(report.eclipse_pct, 0)} unit="%" />
        <Readout label="Power in − out" value={num(balance, 0)} unit="W" status={balance < 0 ? 'critical' : 'good'} note={balance < 0 ? 'Short of power' : 'Enough power'} />
        <Readout label="Lowest charge" value={num(report.min_charge_pct, 0)} unit="%" status={report.min_charge_pct < 20 ? 'warning' : 'normal'} />
        <Readout label="Coldest" value={num(report.min_temperature_c, 0)} unit="°C" status={report.min_temperature_c < -20 ? 'critical' : 'normal'} note={report.min_temperature_c < -20 ? 'Too cold' : ''} />
        <Readout label="Hottest" value={num(report.max_temperature_c, 0)} unit="°C" status={report.max_temperature_c > 50 ? 'critical' : 'normal'} note={report.max_temperature_c > 50 ? 'Too hot' : ''} />
      </div>
      <svg viewBox="0 0 {W} {H}" role="img" aria-label="Battery charge and temperature over the orbits">
        {#each shadows as [a, b], i (i)}<rect class="shadow" x={x(a)} y={T} width={x(b) - x(a)} height={H - T - B} />{/each}
        {#each [0, 25, 50, 75, 100] as p (p)}
          <line class="grid" x1={L} x2={W - R} y1={yc(p)} y2={yc(p)} />
          <text class="axis" x={L - 6} y={yc(p) + 4} text-anchor="end">{p}%</text>
        {/each}
        {#each [-40, -20, 0, 20, 50, 80] as c (c)}<text class="axis" x={W - R + 6} y={yt(c) + 4}>{c}°</text>{/each}
        <line class="limit" x1={L} x2={W - R} y1={yt(-20)} y2={yt(-20)} />
        <line class="limit" x1={L} x2={W - R} y1={yt(50)} y2={yt(50)} />
        <path class="charge" d={path((s) => yc(s.charge_pct))} />
        <path class="temp" d={path((s) => yt(s.temperature_c))} />
        <text class="axis" x={L} y={H - 8}>0 min</text>
        <text class="axis" x={W - R} y={H - 8} text-anchor="end">{num(end, 0)} min</text>
      </svg>
      <p class="key"><span class="k charge"></span>Battery charge <span class="k temp"></span>Temperature <span class="k shade"></span>Earth's shadow <span class="k lim"></span>Limits −20 °C and 50 °C</p>
      {#each report.troubles as tr (tr)}<p class="trouble">{tr}</p>{/each}
      <p class="hint">A radiator of {num(report.radiator_suggest_m2, 2)} m² would hold it near 20 °C on average.</p>
    </Frame>
  {/if}
</div>

<style>
  .sat { display: grid; grid-template-columns: 300px 1fr; gap: 16px; align-items: start; }
  .form { display: grid; gap: 6px; margin-bottom: 10px; }
  label { display: flex; justify-content: space-between; align-items: center; font-size: 13px; color: var(--text-secondary); }
  input { width: 76px; font: inherit; color: var(--text-primary); background: rgba(255, 255, 255, 0.06); border: 1px solid var(--glass-edge); padding: 2px 4px; }
  .readouts { display: flex; flex-wrap: wrap; gap: 12px 20px; margin-bottom: 8px; }
  svg { width: 100%; max-width: 760px; }
  .shadow { fill: rgba(0, 0, 0, 0.45); }
  .grid { stroke: rgba(255, 255, 255, 0.08); }
  .limit { stroke: var(--status-critical); stroke-dasharray: 4 4; opacity: 0.7; }
  .axis { fill: var(--text-secondary); font-size: 11px; }
  .charge { fill: none; stroke: var(--status-good); stroke-width: 2; }
  .temp { fill: none; stroke: var(--accent-orange); stroke-width: 2; }
  .key { font-size: 12px; color: var(--text-secondary); display: flex; gap: 6px; align-items: center; flex-wrap: wrap; }
  .k { display: inline-block; width: 14px; height: 3px; margin-left: 8px; }
  .k.charge { background: var(--status-good); }
  .k.temp { background: var(--accent-orange); }
  .k.shade { background: rgba(0, 0, 0, 0.6); height: 10px; outline: 1px solid var(--glass-edge); }
  .k.lim { border-top: 2px dashed var(--status-critical); height: 0; }
  .trouble { color: var(--status-critical); font-weight: 600; margin: 4px 0; }
  .hint { color: var(--text-secondary); font-size: 13px; }
</style>
