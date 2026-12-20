<!--
  The rules workbench: change gravity, the air and the wind, fly the craft
  in the builder with the to-orbit autopilot under real Earth and under
  your rules, and see both paths; the real one is the ghost.
-->
<script lang="ts">
  import Button from '../glass/Button.svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Readout from '../vehicles/Readout.svelte';
  import { call, type CompareResult, type LawsView } from '../world/bridge';
  import { num, lerp } from '../vehicles/fmt';

  let { fixture = null, initial, onerror, onapplied }:
    { fixture?: CompareResult | null; initial: LawsView; onerror: (m: string) => void; onapplied: (l: LawsView) => void } = $props();

  // svelte-ignore state_referenced_locally
  let laws = $state<LawsView>({ ...initial });
  // svelte-ignore state_referenced_locally
  let result = $state<CompareResult | null>(fixture);
  let busy = $state(false);

  async function compare() {
    busy = true;
    try {
      result = await call('world_compare', $state.snapshot(laws));
    } catch (e) {
      onerror(String(e));
    } finally {
      busy = false;
    }
  }
  async function apply() {
    try {
      const w = await call('world_laws', $state.snapshot(laws));
      if (w) onapplied(w.laws);
    } catch (e) {
      onerror(String(e));
    }
  }

  const W = 640, H = 300, L = 48, B = 30;
  const span = $derived.by(() => {
    const all = [...(result?.real.points ?? []), ...(result?.yours.points ?? [])];
    return [Math.max(50, ...all.map((p) => p[0])), Math.max(20, ...all.map((p) => p[1]))];
  });
  const px = (x: number) => lerp(x, 0, span[0], L, W - 12);
  const py = (y: number) => lerp(y, 0, span[1] * 1.08, H - B, 10);
  const line = (pts: number[][]) => pts.map((p, i) => `${i ? 'L' : 'M'}${px(p[0]).toFixed(1)},${py(p[1]).toFixed(1)}`).join('');
  const ticks = (max: number) => { const step = 10 ** Math.floor(Math.log10(max / 2)); const n = Math.ceil(max / step / 5) * step; return [0, 1, 2, 3, 4, 5].map((i) => i * n).filter((v) => v <= max); };
  const presets: [string, LawsView][] = [
    ['Real Earth', { gravity_scale: 1, air_density_scale: 1, wind_m_s: 0 }],
    ['Mars-like gravity', { gravity_scale: 0.38, air_density_scale: 1, wind_m_s: 0 }],
    ['No air', { gravity_scale: 1, air_density_scale: 0, wind_m_s: 0 }],
    ['Thick air', { gravity_scale: 1, air_density_scale: 3, wind_m_s: 0 }],
    ['Strong headwind', { gravity_scale: 1, air_density_scale: 1, wind_m_s: -30 }],
  ];
</script>

<div class="rules">
  <Frame label="Your rules">
    <div class="presets">{#each presets as [name, l] (name)}<Button small onclick={() => (laws = { ...l })}>{name}</Button>{/each}</div>
    <label>Gravity <input type="range" min="0.1" max="3" step="0.05" bind:value={laws.gravity_scale} /> <b>{num(laws.gravity_scale, 2)} × Earth</b></label>
    <label>Air <input type="range" min="0" max="5" step="0.1" bind:value={laws.air_density_scale} /> <b>{num(laws.air_density_scale, 1)} × Earth</b></label>
    <label>Wind <input type="range" min="-40" max="40" step="1" bind:value={laws.wind_m_s} /> <b>{laws.wind_m_s === 0 ? 'Still' : `${num(Math.abs(laws.wind_m_s), 0)} m/s from the ${laws.wind_m_s > 0 ? 'west' : 'east'}`}</b></label>
    <p class="note">Wind grows to 2.5 times as strong near 11 km (the jet stream). The rocket flies east, so a west wind pushes it along.</p>
    <div class="row">
      <Button primary disabled={busy} onclick={compare}>{busy ? 'Flying both…' : 'Compare with real Earth'}</Button>
      <Button onclick={apply}>Use for my launches</Button>
    </div>
  </Frame>
  {#if result}
    <Frame label="Path to orbit · the ghost is real Earth">
      <svg viewBox="0 0 {W} {H}" role="img" aria-label="Altitude against distance for both flights">
        {#each ticks(span[1]) as t (t)}<line class="grid" x1={L} x2={W - 12} y1={py(t)} y2={py(t)} /><text class="axis" x={L - 6} y={py(t) + 4} text-anchor="end">{t}</text>{/each}
        {#each ticks(span[0]) as t (t)}<text class="axis" x={px(t)} y={H - 10} text-anchor="middle">{t}</text>{/each}
        <path class="ghost" d={line(result.real.points)} />
        <path class="yours" d={line(result.yours.points)} />
        <text class="axis" x={L} y="12">km up</text>
        <text class="axis" x={W - 12} y={H - 22} text-anchor="end">km downrange</text>
      </svg>
      <div class="cols">
        {#each [['Real Earth (ghost)', result.real, 'ghost'], ['Your rules', result.yours, 'yours']] as [name, tr, cls] (name)}
          {@const r = tr as CompareResult['real']}
          <div>
            <p class={['who', cls]}>{name}: <strong>{r.outcome}</strong></p>
            <div class="readouts">
              <Readout label="Highest" value={num(r.max_altitude_km, 0)} unit="km" />
              <Readout label="Max air push" value={num(r.max_q_kpa, 1)} unit="kPa" />
              <Readout label="Time" value={num(r.seconds, 0)} unit="s" />
            </div>
          </div>
        {/each}
      </div>
    </Frame>
  {/if}
</div>

<style>
  .rules { display: grid; grid-template-columns: 340px 1fr; gap: 16px; align-items: start; }
  .presets { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 10px; }
  label { display: grid; grid-template-columns: 56px 1fr auto; gap: 8px; align-items: center; font-size: 13px; color: var(--text-secondary); margin: 6px 0; }
  b { color: var(--text-primary); font-weight: 500; font-size: 13px; }
  .row { display: flex; gap: 8px; flex-wrap: wrap; }
  .note { font-size: 12px; color: var(--text-secondary); }
  svg { width: 100%; }
  .grid { stroke: rgba(255, 255, 255, 0.08); }
  .axis { fill: var(--text-secondary); font-size: 11px; }
  .ghost { fill: none; stroke: rgba(255, 255, 255, 0.45); stroke-width: 2; stroke-dasharray: 6 5; }
  .yours { fill: none; stroke: var(--accent-orange); stroke-width: 2.5; }
  .cols { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; }
  .who { font-size: 13px; margin: 6px 0; }
  .who.ghost { color: var(--text-secondary); }
  .who.yours { color: var(--accent-orange); }
  .readouts { display: flex; gap: 16px; flex-wrap: wrap; }
</style>
