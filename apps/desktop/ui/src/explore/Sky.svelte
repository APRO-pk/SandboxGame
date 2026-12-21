<!-- The galaxy sky map: 32 real stars, moved along their real motions. Drag the years and watch the Big Dipper bend. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Frame from '../vehicles/Frame.svelte';
  import { num, type Run } from './run';
  let { run, onerror }: { run: Run; onerror: (m: string) => void } = $props();

  type Star = { name: string; group: string; ra_deg: number; dec_deg: number; distance_ly: number; mag: number; bv: number; xyz_ly: [number, number, number] };
  let years = $state(0);
  let sky = $state<{ stars: Star[]; lines: [string, string][] } | null>(null);
  let t: ReturnType<typeof setTimeout> | undefined;
  async function go() { try { sky = await run('sky', { years }); } catch (e) { onerror(String(e)); } }
  onMount(go);
  function slide() { clearTimeout(t); t = setTimeout(go, 60); }

  const W = 620, H = 310;
  const X = (ra: number) => W - (ra / 360) * W;
  const Y = (dec: number) => H / 2 - (dec / 90) * (H / 2);
  const r = (mag: number) => Math.max(1.2, 4.6 - mag * 0.75);
  // B−V colour: blue-white hot stars to orange cool ones.
  const tint = (bv: number) => (bv < 0.1 ? '#bcd4ff' : bv < 0.6 ? '#ffffff' : bv < 1.1 ? '#ffe7b8' : '#ffc38a');
  const by = $derived(new Map((sky?.stars ?? []).map((s) => [s.name, s])));
  const M = 330, R = 140;
  const near = $derived((sky?.stars ?? []).filter((s) => s.distance_ly < 30));
</script>

<div class="cols">
  <Frame label="The night sky">
    {#if sky}
      <svg width={W} height={H} role="img" aria-label="Star map by right ascension and declination">
        <rect width={W} height={H} fill="rgba(0,0,0,0.35)" />
        <line x1="0" y1={H / 2} x2={W} y2={H / 2} class="eq" />
        {#each sky.lines as [a, b] (a + b)}
          {@const p = by.get(a)}{@const q = by.get(b)}
          {#if p && q && Math.abs(p.ra_deg - q.ra_deg) < 180}
            <line x1={X(p.ra_deg)} y1={Y(p.dec_deg)} x2={X(q.ra_deg)} y2={Y(q.dec_deg)} class="con" />
          {/if}
        {/each}
        {#each sky.stars as s (s.name)}
          <circle cx={X(s.ra_deg)} cy={Y(s.dec_deg)} r={r(s.mag)} fill={tint(s.bv)} />
          {#if s.mag < 1.0 || s.group === 'Big Dipper' && s.name === 'Dubhe'}<text x={X(s.ra_deg) + 6} y={Y(s.dec_deg) - 5}>{s.name}</text>{/if}
        {/each}
        <text x="6" y={H / 2 - 5} class="cap">Celestial equator</text>
      </svg>
      <label class="slide">
        <span>{years === 0 ? 'Today' : `${num(Math.abs(years))} years ${years > 0 ? 'from now' : 'ago'}`}</span>
        <input type="range" min="-200000" max="200000" step="5000" bind:value={years} oninput={slide} aria-label="Years from now" />
      </label>
    {/if}
  </Frame>
  <Frame label="From above: our neighbours">
    <svg width={M} height={M} role="img" aria-label="Nearby stars seen from above the galaxy's plane">
      <circle cx={M / 2} cy={M / 2} r={R} class="ring" /><circle cx={M / 2} cy={M / 2} r={R / 2} class="ring" />
      <text x={M / 2} y={M / 2 - R / 2 - 4} text-anchor="middle" class="cap">15 ly</text><text x={M / 2} y={M / 2 - R - 4} text-anchor="middle" class="cap">30 ly</text>
      <circle cx={M / 2} cy={M / 2} r="3.5" fill="var(--accent-yellow)" /><text x={M / 2 + 6} y={M / 2 + 14}>Sun</text>
      {#each near as s (s.name)}
        <circle cx={M / 2 + (s.xyz_ly[0] / 30) * R} cy={M / 2 - (s.xyz_ly[1] / 30) * R} r="3" fill={tint(s.bv)} />
        {#if s.distance_ly > 7}<text x={M / 2 + (s.xyz_ly[0] / 30) * R + 5} y={M / 2 - (s.xyz_ly[1] / 30) * R + 4}>{s.name}</text>{/if}
      {/each}
    </svg>
    <ul class="near">{#each [...near].sort((a, b) => a.distance_ly - b.distance_ly) as s (s.name)}<li>{s.name} <span>{num(s.distance_ly, 1)} ly</span></li>{/each}</ul>
    <p class="why">Stars drift a little each year. Over 100,000 years the Big Dipper's handle bends, because its end stars move a different way from the middle five.</p>
  </Frame>
</div>

<style>
  .cols { display: flex; gap: 14px; flex-wrap: wrap; align-items: flex-start; }
  svg { display: block; }
  svg text { fill: var(--text-primary); font-size: 11px; }
  .cap { fill: var(--text-secondary); font-size: 10px; letter-spacing: 0.05em; }
  .eq { stroke: rgba(255, 255, 255, 0.18); stroke-dasharray: 4 4; }
  .con { stroke: var(--accent-sky-blue); stroke-width: 1; opacity: 0.7; }
  .near { list-style: none; padding: 0; margin: 6px 0 0; columns: 2; font-size: 13px; } .near span { color: var(--text-secondary); }
  .ring { fill: none; stroke: rgba(255, 255, 255, 0.18); }
  .slide { display: grid; gap: 4px; margin-top: 10px; font-size: 13px; color: var(--text-secondary); }
  .why { color: var(--text-secondary); font-size: 13px; max-width: 40ch; margin: 6px 0 0; }
</style>
