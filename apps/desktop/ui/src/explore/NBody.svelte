<!-- Free n-body: every body pulls on every other. Seen still, or turning with the pair so the Lagrange points stand still. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '../glass/Button.svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Readout from '../vehicles/Readout.svelte';
  import Field from './Field.svelte';
  import { num, type Run } from './run';
  let { run, onerror }: { run: Run; onerror: (m: string) => void } = $props();

  type Track = { name: string; test: boolean; still: [number, number][]; turning: [number, number][]; crashed_into: string | null };
  type Res = { scene: { id: string; name: string; about: string; pair: [number, number] | null }; run: { days: number; tracks: Track[]; lagrange: [number, number][]; drift: [string, number][]; energy_drift: number } };
  const DAYS: Record<string, number> = { earth_moon: 365, sun_jupiter: 13000, figure_eight: 200, binary_planet: 365 };
  const COLORS = ['var(--accent-yellow)', 'var(--accent-sky-blue)', 'var(--accent-orange)', 'var(--accent-bluish-green)', 'var(--accent-reddish-purple)', 'var(--accent-vermillion)', 'var(--accent-blue)'];

  let scenes = $state<{ id: string; name: string }[]>([]);
  let scene = $state('sun_jupiter');
  let mass = $state(1);
  let days = $state(13000);
  let turning = $state(true);
  let res = $state<Res | null>(null);
  let busy = $state(false);

  async function go() {
    busy = true;
    try { res = await run('nbody', { scene, mass_scale: mass, days }); } catch (e) { onerror(String(e)); }
    busy = false;
  }
  onMount(async () => { try { scenes = await run('nbody_scenes'); } catch (e) { onerror(String(e)); } await go(); });

  const S = 380;
  const view = $derived.by(() => {
    if (!res) return null;
    const pts = res.run.tracks.flatMap((t) => (turning ? t.turning : t.still));
    const ext = Math.max(...pts.map((p) => Math.max(Math.abs(p[0]), Math.abs(p[1])))) * 1.1 || 1;
    const P = (p: [number, number]) => [S / 2 + (p[0] / ext) * (S / 2), S / 2 - (p[1] / ext) * (S / 2)];
    return { P, ext };
  });
  const line = (pts: [number, number][]) => pts.map((p, i) => `${i ? 'L' : 'M'}${view!.P(p)[0].toFixed(1)},${view!.P(p)[1].toFixed(1)}`).join('');
  const L = ['L1', 'L2', 'L3', 'L4', 'L5'];
</script>

<div class="cols">
  <Frame label="Bodies and paths">
    {#if res && view}
      <svg width={S} height={S} role="img" aria-label={`Paths over ${num(res.run.days)} days`}>
        {#each res.run.tracks as t, i (t.name)}
          <path d={line(turning ? t.turning : t.still)} fill="none" stroke={t.test ? 'rgba(255,255,255,0.75)' : COLORS[i % COLORS.length]} stroke-width={t.test ? 1 : 1.6} />
          {@const end = view.P((turning ? t.turning : t.still).at(-1) ?? [0, 0])}
          <circle cx={end[0]} cy={end[1]} r={t.test ? 2 : 4} fill={t.test ? 'white' : COLORS[i % COLORS.length]} />
          {#if !t.test}<text x={end[0] + 7} y={end[1] - 6}>{t.name}</text>{/if}
        {/each}
        {#if turning && res.scene.pair}
          {#each res.run.lagrange as p, i (i)}
            {@const q = view.P(p)}
            <path d={`M${q[0] - 5},${q[1]}h10M${q[0]},${q[1] - 5}v10`} stroke="var(--accent-yellow)" stroke-width="1.5" />
            <text x={q[0] + 6} y={q[1] + 14} class="lp">{L[i]}</text>
          {/each}
        {/if}
      </svg>
      <p class="why">{res.scene.about}</p>
    {/if}
  </Frame>
  <div class="side">
    <Frame label="Set up">
      <label class="pick">Scene
        <select bind:value={scene} onchange={() => (days = DAYS[scene] ?? 365)}>
          {#each scenes as s (s.id)}<option value={s.id}>{s.name}</option>{/each}
        </select>
      </label>
      <Field label="Second body's mass ×" bind:value={mass} step={0.5} min={0.01} />
      <Field label="Run for" bind:value={days} unit="days" step={50} min={1} />
      <div class="row">
        <Button pressed={turning} small onclick={() => (turning = true)}>Turning with the pair</Button>
        <Button pressed={!turning} small onclick={() => (turning = false)}>Still</Button>
      </div>
      <Button primary disabled={busy} onclick={go}>{busy ? 'Running…' : 'Run'}</Button>
    </Frame>
    {#if res}
      <Frame label="What the test particles did">
        {#if res.run.drift.length}
          <div class="grid">
            {#each res.run.drift as [name, d] (name)}
              <Readout label={name} value={num(d * 100, 0)} unit="%" status={d < 0.2 ? 'good' : 'warning'} note={d < 0.2 ? 'Stayed' : 'Wandered off'} />
            {/each}
          </div>
          <p class="why">Furthest each particle wandered, as a share of the distance between the pair.</p>
        {:else}
          <p class="why">This scene has no test particles.</p>
        {/if}
        <p class="why">Total energy changed by {Math.abs(res.run.energy_drift) < 1e-9 ? 'less than one part in a billion' : `${num(Math.abs(res.run.energy_drift) * 1e6, 2)} parts in a million`}: a check that the maths keeps its sums.</p>
        {#each res.run.tracks.filter((t) => t.crashed_into) as t (t.name)}<p class="warn">{t.name} hit {t.crashed_into}.</p>{/each}
      </Frame>
    {/if}
  </div>
</div>

<style>
  .cols { display: flex; gap: 14px; align-items: flex-start; flex-wrap: wrap; }
  .side { display: grid; gap: 12px; width: 330px; }
  .grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; }
  .row { display: flex; gap: 6px; margin: 8px 0; flex-wrap: wrap; }
  .pick { display: grid; gap: 4px; font-size: 13px; color: var(--text-secondary); margin-bottom: 6px; }
  select { padding: 4px; background: rgba(255, 255, 255, 0.08); color: var(--text-primary); border: 1px solid rgba(255, 255, 255, 0.22); border-radius: 4px; font: inherit; }
  svg text { fill: var(--text-primary); font-size: 12px; }
  .lp { fill: var(--accent-yellow); font-weight: 600; }
  .why { color: var(--text-secondary); font-size: 13px; max-width: 46ch; margin: 6px 0 0; }
  .warn { color: var(--status-warning); font-size: 13px; margin: 4px 0 0; }
</style>
