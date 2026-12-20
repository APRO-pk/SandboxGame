<!--
  The sky at the launch site (Sonmiani, 25.2° N): the time of day and the
  season set where the Sun is, and so the light, for every launch.
-->
<script lang="ts">
  import Frame from '../vehicles/Frame.svelte';
  import Readout from '../vehicles/Readout.svelte';
  import { call, type SkyView } from '../world/bridge';
  import { num, lerp } from '../vehicles/fmt';

  let { initial, onerror }: { initial: SkyView; onerror: (m: string) => void } = $props();
  // svelte-ignore state_referenced_locally
  let sky = $state<SkyView>(initial);
  let hour = $state(initial.settings.hour);
  let dec = $state(initial.settings.declination_deg);

  async function send() {
    try {
      const w = await call('world_sky', { hour, declination_deg: dec });
      if (w) sky = w.sky;
    } catch (e) {
      onerror(String(e));
    }
  }

  const W = 560, H = 220;
  const px = (h: number) => lerp(h, 0, 24, 30, W - 10);
  const py = (e: number) => lerp(e, -90, 90, H - 20, 10);
  const path = $derived(sky.path.map((p, i) => `${i ? 'L' : 'M'}${px(p[0]).toFixed(1)},${py(p[1]).toFixed(1)}`).join(''));
  const hhmm = (h: number) => (Number.isFinite(h) ? `${Math.floor(h)}:${String(Math.round((h % 1) * 60)).padStart(2, '0')}` : '–');
  const light = $derived(sky.sun_elevation_deg > 15 ? 'Day' : sky.sun_elevation_deg > 0 ? 'Low Sun' : sky.sun_elevation_deg > -12 ? 'Twilight' : 'Night');
</script>

<div class="sky">
  <Frame label="Launch time">
    <label>Time of day <input type="range" min="0" max="24" step="0.25" bind:value={hour} onchange={send} /> <b>{hhmm(hour)}</b></label>
    <label>Season
      <select bind:value={dec} onchange={send}>
        <option value={23.44}>June (longest day)</option>
        <option value={0}>March or September</option>
        <option value={-23.44}>December (shortest day)</option>
      </select>
    </label>
    <div class="readouts">
      <Readout label="Sun height" value={num(sky.sun_elevation_deg, 0)} unit="°" note={light} />
      <Readout label="Sunrise" value={hhmm(sky.sunrise_h)} />
      <Readout label="Sunset" value={hhmm(sky.sunset_h)} />
    </div>
    <p class="note">Every launch uses this light. Climbing, the horizon drops away, so a rocket launched before dawn flies into sunlight while the pad is still dark.</p>
  </Frame>
  <Frame label="The Sun across the day">
    <svg viewBox="0 0 {W} {H}" role="img" aria-label="The Sun's height through the day">
      <rect class="below" x="30" y={py(0)} width={W - 40} height={H - 20 - py(0)} />
      <line class="hz" x1="30" x2={W - 10} y1={py(0)} y2={py(0)} />
      <path class="path" d={path} />
      <line class="now" x1={px(hour)} x2={px(hour)} y1="10" y2={H - 20} />
      <circle class="sun" cx={px(sky.settings.hour)} cy={py(sky.sun_elevation_deg)} r="6" />
      {#each [0, 6, 12, 18, 24] as h (h)}<text class="axis" x={px(h)} y={H - 4} text-anchor="middle">{h}:00</text>{/each}
      <text class="axis" x="32" y={py(0) - 4}>horizon</text>
    </svg>
  </Frame>
</div>

<style>
  .sky { display: grid; grid-template-columns: 340px 1fr; gap: 16px; align-items: start; }
  label { display: grid; grid-template-columns: 90px 1fr auto; gap: 8px; align-items: center; font-size: 13px; color: var(--text-secondary); margin: 6px 0; }
  select { font: inherit; color: var(--text-primary); background: rgba(255, 255, 255, 0.06); border: 1px solid var(--glass-edge); grid-column: span 2; }
  option { background: #0e1a2b; }
  b { color: var(--text-primary); font-weight: 500; }
  .readouts { display: flex; gap: 18px; margin: 10px 0; }
  .note { font-size: 12px; color: var(--text-secondary); max-width: 40ch; }
  svg { width: 100%; }
  .below { fill: rgba(0, 0, 0, 0.35); }
  .hz { stroke: rgba(255, 255, 255, 0.4); }
  .path { fill: none; stroke: var(--accent-yellow); stroke-width: 2; }
  .now { stroke: var(--accent-sky-blue); stroke-dasharray: 3 4; }
  .sun { fill: var(--accent-yellow); }
  .axis { fill: var(--text-secondary); font-size: 11px; }
</style>
