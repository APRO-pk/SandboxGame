<!--
  The Solar System on a date, seen from above. True scale squeezes the
  inner planets into a dot next to Neptune, so the view can switch to a
  log scale that keeps the order and spacing readable; planet dots are
  never to scale (Jupiter would be 0.0005 AU across).
-->
<script lang="ts">
  import Button from '../glass/Button.svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Readout from '../vehicles/Readout.svelte';
  import { call, type SolarView } from '../world/bridge';
  import { num } from '../vehicles/fmt';

  let { fixture = null, lowDetail = false, onerror }: { fixture?: SolarView | null; lowDetail?: boolean; onerror: (m: string) => void } = $props();

  // The 3D map loads only when asked for, so the app starts as fast as before;
  // Low detail keeps the flat chart for slow computers.
  let show3d = $state(false);
  const map3d = () => import('../hud/OrbitalMap.svelte');

  // svelte-ignore state_referenced_locally
  let view = $state<SolarView | null>(fixture);
  const fromDays = (d: number) => new Date(Date.UTC(2000, 0, 1, 12) + d * 86_400_000).toISOString().slice(0, 10);
  // svelte-ignore state_referenced_locally
  let date = $state(fixture ? fromDays(fixture.days_since_j2000) : new Date().toISOString().slice(0, 10));
  let scale = $state<'log' | 'true'>('log');
  let picked = $state('mars');
  let playing = $state(false);

  async function load() {
    if (fixture) return;
    const [y, m, d] = date.split('-').map(Number);
    try {
      view = await call('world_solar', { year: y, month: m, day: d });
    } catch (e) {
      onerror(String(e));
    }
  }
  $effect(() => { void date; void load(); });
  $effect(() => {
    if (!playing) return;
    const id = setInterval(() => {
      const t = new Date(date + 'T12:00:00Z');
      t.setUTCDate(t.getUTCDate() + 5);
      if (t.getUTCFullYear() > 2050) { playing = false; return; }
      date = t.toISOString().slice(0, 10);
    }, 100);
    return () => clearInterval(id);
  });

  const S = 460, C = S / 2;
  const radius = (au: number) => scale === 'true' ? (au / 31) * (C - 14) : (Math.log10(1 + au * 3) / Math.log10(1 + 31 * 3)) * (C - 14);
  const at = (p: SolarView['planets'][number]) => {
    const r = Math.hypot(p.at_au[0], p.at_au[1]);
    const k = r > 0 ? radius(r) / r : 0;
    return [C + p.at_au[0] * k, C - p.at_au[1] * k];
  };
  const dot = (km: number) => Math.max(3, Math.min(9, Math.log10(km) * 2 - 4));
  const pick = $derived(view?.planets.find((p) => p.id === picked) ?? null);
  const earth = $derived(view?.planets.find((p) => p.id === 'earth') ?? null);
</script>

<div class="solar">
  <Frame label="Solar System · seen from above">
    <div class="row">
      <label>Date <input type="date" min="1800-01-01" max="2050-12-31" bind:value={date} /></label>
      <Button pressed={playing} onclick={() => (playing = !playing)}>{playing ? 'Pause' : 'Run time'}</Button>
      <Button pressed={scale === 'log'} onclick={() => (scale = 'log')}>Spread out</Button>
      <Button pressed={scale === 'true'} onclick={() => (scale = 'true')}>True distances</Button>
      <Button pressed={show3d} disabled={lowDetail} onclick={() => (show3d = !show3d)}>{show3d ? 'Flat chart' : '3D view'}</Button>
      {#if lowDetail}<span class="note">3D is off while Low detail is on.</span>{/if}
    </div>
    {#if view && show3d && !lowDetail}
      <div class="map3d">
        {#await map3d()}
          <p class="note">Loading the 3D view…</p>
        {:then m}
          <m.default {view} {picked} onpick={(id: string) => (picked = id)} />
        {:catch e}
          <p class="note">The 3D view could not start here ({String(e)}). The flat chart still works.</p>
        {/await}
      </div>
    {:else if view}
      <svg viewBox="0 0 {S} {S}" role="img" aria-label="Planets around the Sun on {date}">
        {#each view.planets as p (p.id)}
          <circle class="orbit" cx={C} cy={C} r={radius(p.orbit_au)} />
        {/each}
        <circle class="sun" cx={C} cy={C} r="7" />
        {#each view.planets as p, i (p.id)}
          {@const [x, y] = at(p)}
          <g class={['planet', { on: p.id === picked }]} role="button" tabindex="0" aria-label={p.name} onclick={() => (picked = p.id)} onkeydown={(e) => e.key === 'Enter' && (picked = p.id)}>
            <circle cx={x} cy={y} r={dot(p.radius_km)} />
            <text x={x + 8} y={i % 2 ? y + 15 : y - 7}>{p.name}</text>
          </g>
        {/each}
        {#if earth && pick && pick.id !== 'earth'}
          {@const [ex, ey] = at(earth)}{@const [px, py] = at(pick)}
          <line class="gap" x1={ex} y1={ey} x2={px} y2={py} />
        {/if}
      </svg>
      <p class="note">{scale === 'true' ? 'Distances to scale: the inner planets crowd round the Sun.' : 'Distances squeezed to fit; the order and the gaps growing outward are real.'} Planet dots are not to scale.</p>
    {/if}
  </Frame>
  {#if pick}
    <Frame label={pick.name}>
      <div class="readouts">
        <Readout label="From the Sun" value={num(pick.from_sun_au, 2)} unit="AU" />
        {#if pick.id !== 'earth'}<Readout label="From Earth now" value={num(pick.from_earth_au, 2)} unit="AU" note="{num(pick.light_minutes, 1)} light-minutes" />{/if}
        <Readout label="Year" value={pick.year_days > 1000 ? num(pick.year_days / 365.25, 1) : num(pick.year_days, 0)} unit={pick.year_days > 1000 ? 'Earth years' : 'days'} />
        <Readout label="Day" value={pick.day_h > 100 ? num(pick.day_h / 24, 0) : num(pick.day_h, 1)} unit={pick.day_h > 100 ? 'Earth days' : 'h'} />
        <Readout label="Gravity" value={num(pick.gravity_m_s2, 2)} unit="m/s²" />
        <Readout label="Escape speed" value={num(pick.escape_km_s, 1)} unit="km/s" />
        <Readout label="Radius" value={num(pick.radius_km, 0)} unit="km" />
        <Readout label="Average temperature" value={num(pick.mean_temp_c, 0)} unit="°C" />
        <Readout label="Known moons" value={String(pick.moons)} />
      </div>
      {#if pick.id !== 'earth'}
        <p class="trip">A Hohmann transfer from Earth takes <strong>{num(pick.transfer_days, 0)} days</strong> ({num(pick.transfer_days / 365.25, 1)} years) and two burns of <strong>{num(pick.transfer_dv_km_s, 1)} km/s</strong> in all, counted from Earth's orbit to {pick.name}'s.</p>
      {/if}
    </Frame>
  {/if}
</div>

<style>
  .solar { display: grid; grid-template-columns: minmax(360px, 520px) 1fr; gap: 16px; align-items: start; }
  .solar:has(.map3d) { grid-template-columns: minmax(0, 1fr); }
  .map3d { position: relative; block-size: min(68vh, 640px); min-block-size: 420px; overflow: hidden; border-radius: 6px; }
  .row { display: flex; flex-wrap: wrap; gap: 10px; align-items: center; margin-bottom: 8px; }
  label { display: flex; gap: 6px; align-items: center; font-size: 13px; color: var(--text-secondary); }
  input { font: inherit; color: var(--text-primary); background: rgba(255, 255, 255, 0.06); border: 1px solid var(--glass-edge); padding: 2px 4px; color-scheme: dark; }
  svg { width: 100%; }
  .orbit { fill: none; stroke: rgba(255, 255, 255, 0.14); }
  .sun { fill: var(--accent-yellow); }
  .planet { cursor: pointer; }
  .planet circle { fill: var(--accent-sky-blue); }
  .planet text { fill: var(--text-secondary); font-size: 11px; }
  .planet.on circle { fill: var(--accent-orange); }
  .planet.on text { fill: var(--text-primary); font-weight: 600; }
  .gap { stroke: var(--accent-orange); stroke-dasharray: 4 4; }
  .note { font-size: 12px; color: var(--text-secondary); }
  .readouts { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 12px 18px; }
  .trip { font-size: 14px; max-width: 46ch; }
</style>
