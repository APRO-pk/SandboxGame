<!-- Simplified fluids: flow in a pipe, a tank draining, and air flowing round a shape. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '../glass/Button.svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Readout from '../vehicles/Readout.svelte';
  import Chart from './Chart.svelte';
  import Field from './Field.svelte';
  import { num, type Run } from './run';
  let { run, onerror }: { run: Run; onerror: (m: string) => void } = $props();

  type Flow = { width: number; height: number; speed: number[]; swirl: number[]; solid: boolean[]; reynolds: number; drag_coefficient: number; lift_coefficient: number };
  let fluids = $state<{ id: string; name: string }[]>([]);
  let shapes = $state<[string, string][]>([]);
  let fluid = $state('water'); let dia = $state(25); let len = $state(10); let dp = $state(50);
  let pipe = $state<{ speed_m_s: number; litres_per_s: number; reynolds: number; regime: string; working: string[] } | null>(null);
  let area = $state(1); let hole = $state(30); let height = $state(2);
  let drain = $state<{ levels: [number, number][]; empty_s: number; formula_s: number } | null>(null);
  let shape = $state('circle'); let re = $state(100);
  let flow = $state<Flow | null>(null); let busy = $state(false);
  let showSwirl = $state(false);
  let canvas = $state<HTMLCanvasElement>();

  const err = (e: unknown) => onerror(String(e));
  async function goPipe() { try { pipe = await run('pipe', { fluid, diameter_mm: dia, length_m: len, dp_kpa: dp }); } catch (e) { err(e); } }
  async function goDrain() { try { drain = await run('drain', { tank_m2: area, hole_mm: hole, height_m: height }); } catch (e) { err(e); } }
  async function goFlow() { busy = true; try { flow = await run('around', { shape, re, steps: 3000 }); } catch (e) { err(e); } busy = false; }
  onMount(async () => {
    try { const l = await run('fluids_list'); fluids = l.fluids; shapes = l.shapes; } catch (e) { err(e); }
    await Promise.all([goPipe(), goDrain(), goFlow()]);
  });

  // Speed: dark blue (still) to yellow (fast); swirl: blue one way, orange the other.
  function color(v: number, swirl: boolean): [number, number, number] {
    const t = v / 255;
    if (swirl) { const s = (v - 128) / 127; return s >= 0 ? [20 + 230 * s, 30 + 120 * s, 40] : [30, 60 - 30 * s, 60 - 190 * s]; }
    return [20 + 235 * t * t, 40 + 200 * t, 90 + 60 * (1 - t)];
  }
  $effect(() => {
    if (!flow || !canvas) return;
    const ctx = canvas.getContext('2d'); if (!ctx) return;
    const img = ctx.createImageData(flow.width, flow.height);
    const src = showSwirl ? flow.swirl : flow.speed;
    for (let i = 0; i < src.length; i++) {
      const [r, g, b] = flow.solid[i] ? [235, 235, 235] : color(src[i], showSwirl);
      img.data.set([r, g, b, 255], i * 4);
    }
    ctx.putImageData(img, 0, 0);
  });
  const name = (id: string) => shapes.find((s) => s[0] === id)?.[1] ?? id;
</script>

<div class="cols">
  <div class="flow"><Frame label="Air flowing round a shape">
    <canvas bind:this={canvas} width={flow?.width ?? 160} height={flow?.height ?? 64} aria-label={`Flow round a ${name(shape)}`}></canvas>
    <div class="row">
      {#each shapes as [id, n] (id)}<Button small pressed={shape === id} onclick={() => { shape = id; goFlow(); }}>{n}</Button>{/each}
    </div>
    <div class="row">
      <Button small pressed={!showSwirl} onclick={() => (showSwirl = false)}>Speed</Button>
      <Button small pressed={showSwirl} onclick={() => (showSwirl = true)}>Swirl</Button>
    </div>
    <Field label="Reynolds number" bind:value={re} step={20} min={5} max={400} />
    <div class="row"><Button primary disabled={busy} onclick={goFlow}>{busy ? 'Flowing…' : 'Run the flow'}</Button></div>
    {#if flow}
      <div class="grid">
        <Readout label="Drag coefficient" value={num(flow.drag_coefficient, 2)} />
        <Readout label="Lift coefficient" value={num(flow.lift_coefficient, 2)} />
      </div>
      <p class="why">A lattice-gas model at low speed: good for comparing shapes, not for exact numbers. Behind a blunt shape the flow swirls into eddies; a streamlined one leaves a thin wake.</p>
    {/if}
  </Frame></div>
  <div class="side">
    <Frame label="Flow in a pipe">
      <label class="pick">Fluid <select bind:value={fluid} onchange={goPipe}>{#each fluids as f (f.id)}<option value={f.id}>{f.name}</option>{/each}</select></label>
      <Field label="Inside width" bind:value={dia} unit="mm" />
      <Field label="Length" bind:value={len} unit="m" />
      <Field label="Pressure push" bind:value={dp} unit="kPa" step={5} />
      <div class="row"><Button small primary onclick={goPipe}>Work it out</Button></div>
      {#if pipe}
        <div class="grid">
          <Readout label="Speed" value={num(pipe.speed_m_s, 2)} unit="m/s" />
          <Readout label="Flow" value={num(pipe.litres_per_s, 2)} unit="L/s" />
          <Readout label="Flow is" value={pipe.regime} note={`Re ${num(pipe.reynolds)}`} />
        </div>
        <details><summary>Show the working</summary><ol>{#each pipe.working as w (w)}<li>{w}</li>{/each}</ol></details>
      {/if}
    </Frame>
    <Frame label="A tank draining">
      <Field label="Tank floor" bind:value={area} unit="m²" step={0.1} />
      <Field label="Hole width" bind:value={hole} unit="mm" />
      <Field label="Water depth" bind:value={height} unit="m" step={0.5} />
      <div class="row"><Button small primary onclick={goDrain}>Drain it</Button></div>
      {#if drain}
        <Chart width={320} height={140} xLabel="Seconds" yLabel="Depth, m" yDigits={1} series={[{ label: 'Depth', points: drain.levels }]} />
        <p class="why">Empty after {num(drain.empty_s)} s; the formula says {num(drain.formula_s)} s. It slows down because a lower level pushes less hard.</p>
      {/if}
    </Frame>
  </div>
</div>

<style>
  .cols { display: flex; gap: 14px; flex-wrap: wrap; align-items: flex-start; }
  .flow { width: 510px; }
  .side { display: grid; grid-template-columns: 330px 330px; gap: 12px; align-items: start; }
  canvas { width: 480px; height: 192px; image-rendering: pixelated; display: block; margin-bottom: 8px; }
  .grid { display: flex; gap: 14px; margin: 8px 0; }
  .row { display: flex; gap: 6px; margin: 6px 0; flex-wrap: wrap; }
  .pick { display: grid; gap: 4px; font-size: 13px; color: var(--text-secondary); margin-bottom: 6px; }
  select { padding: 4px; background: rgba(255, 255, 255, 0.08); color: var(--text-primary); border: 1px solid rgba(255, 255, 255, 0.22); border-radius: 4px; font: inherit; }
  details { font-size: 13px; color: var(--text-secondary); } ol { padding-left: 18px; margin: 4px 0; }
  .why { color: var(--text-secondary); font-size: 13px; max-width: 56ch; margin: 6px 0 0; }
</style>
