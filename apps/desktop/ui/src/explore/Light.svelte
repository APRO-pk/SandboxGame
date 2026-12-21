<!-- Light and radiation lab: spectra (with a mystery star), refraction, lenses and half-life. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '../glass/Button.svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Readout from '../vehicles/Readout.svelte';
  import Chart from './Chart.svelte';
  import Field from './Field.svelte';
  import { num, type Run } from './run';
  let { run, onerror }: { run: Run; onerror: (m: string) => void } = $props();

  type El = { id: string; name: string; lines: number[] };
  let els = $state<El[]>([]);
  let media = $state<[string, string, number][]>([]);
  let isotopes = $state<[string, string, number, string][]>([]);
  let seed = $state(7); let shift = $state(false);
  let myst = $state<{ lines: number[]; count: number } | null>(null);
  let guess = $state<string[]>([]);
  let verdict = $state<{ ok: boolean; words: string } | null>(null);
  let m1 = $state('air'); let m2 = $state('glass'); let angle = $state(40);
  let ref = $state<{ out_deg: number | null; critical_deg: number | null; working: string[] } | null>(null);
  let f = $state(10); let u = $state(30);
  let img = $state<{ image_cm: number; magnification: number; kind: string; upright: boolean; working: string[] } | null>(null);
  let iso = $state('i131'); let atoms = $state(1000);
  let dec = $state<{ points: [number, number, number][]; half_life_days: number } | null>(null);
  const err = (e: unknown) => onerror(String(e));
  const n = (id: string) => media.find((m) => m[0] === id)?.[2] ?? 1;

  async function newStar() { verdict = null; guess = []; try { myst = await run('mystery', { seed, shift }); } catch (e) { err(e); } }
  async function check() { try { verdict = await run('mystery_check', { seed, shift, guess }); } catch (e) { err(e); } }
  async function goRef() { try { ref = await run('refract', { n1: n(m1), n2: n(m2), in_deg: angle }); } catch (e) { err(e); } }
  async function goLens() { try { img = await run('lens', { f_cm: f, u_cm: u }); } catch (e) { err(e); } }
  async function goDecay() { const h = isotopes.find((i) => i[0] === iso)?.[2] ?? 8.02; try { dec = await run('decay', { half_life_days: h, atoms, half_lives: 5, seed }); } catch (e) { err(e); } }
  onMount(async () => {
    try { const l = await run('light_list'); els = l.elements; media = l.media; isotopes = l.isotopes; } catch (e) { err(e); }
    await Promise.all([newStar(), goRef(), goLens(), goDecay()]);
  });

  const W = 520;
  const X = (nm: number) => ((nm - 380) / (700 - 380)) * W;
  // Approximate colour of visible light by wavelength.
  function hue(nm: number) { const h = nm < 440 ? 270 : nm < 490 ? 240 - (nm - 440) * 1.2 : nm < 580 ? 180 - (nm - 490) * 1.6 : Math.max(0, 36 - (nm - 580) * 0.3); return `hsl(${h} 100% 60%)`; }
  const toggle = (id: string) => (guess = guess.includes(id) ? guess.filter((g) => g !== id) : [...guess, id]);
  const days = (d: number) => (d < 1 ? `${num(d * 24, 1)} hours` : d > 3650 ? `${num(d / 365.25)} years` : `${num(d, 1)} days`);
</script>

<div class="cols">
  <div class="main">
  <Frame label="Spectra: what is the star made of?">
    {#if myst}
      <svg width={W} height="44" role="img" aria-label="The mystery star's dark lines">
        {#each Array.from({ length: 64 }, (_, i) => 380 + i * 5) as nm (nm)}<rect x={X(nm)} y="0" width={W / 64 + 1} height="30" fill={hue(nm)} />{/each}
        {#each myst.lines as l (l)}<rect x={X(l) - 1} y="0" width="2.5" height="30" fill="black" />{/each}
        <text x="0" y="42">380 nm</text><text x={W} y="42" text-anchor="end">700 nm</text>
      </svg>
      <p class="why">This star has {myst.count} {myst.count === 1 ? 'element' : 'elements'} in it. Match their lines below.</p>
      {#each els as e (e.id)}
        <div class="el">
          <Button small pressed={guess.includes(e.id)} onclick={() => toggle(e.id)}>{e.name}</Button>
          <svg width={W} height="14" aria-hidden="true"><rect width={W} height="14" fill="rgba(0,0,0,0.5)" />{#each e.lines.filter((l) => l >= 380 && l <= 700) as l (l)}<rect x={X(l) - 1} y="0" width="2.5" height="14" fill={hue(l)} />{/each}</svg>
        </div>
      {/each}
      <div class="row">
        <Button primary disabled={!guess.length} onclick={check}>Check</Button>
        <Button small pressed={shift} onclick={() => { shift = !shift; newStar(); }}>Moving star</Button>
        <Button small onclick={() => { seed += 1; newStar(); }}>Another star</Button>
      </div>
      {#if verdict}<p class={verdict.ok ? 'good' : 'warn'}>{verdict.ok ? 'Right. ' : ''}{verdict.words}</p>{/if}
    {/if}
  </Frame>
    <Frame label="Half-life">
      <label class="pick">Isotope <select bind:value={iso} onchange={goDecay}>{#each isotopes as i (i[0])}<option value={i[0]}>{i[1]}, {i[3]}</option>{/each}</select></label>
      {#if dec}
        <Chart width={560} height={112} xLabel="Days" yLabel="Atoms left" xDigits={dec.half_life_days < 1 ? 1 : 0} series={[{ label: 'Formula', points: dec.points.map((p) => [p[0], p[1]]), dash: true, color: 'var(--accent-orange)' }, { label: 'Counted', points: dec.points.map((p) => [p[0], p[2]]) }]} />
        <p class="why">Half-life {days(dec.half_life_days)}. Each atom decays by chance; the count wobbles round the formula.</p>
      {/if}
    </Frame>
  </div>
  <div class="side">
    <Frame label="Refraction">
      <div class="two">
        <label class="pick">From <select bind:value={m1} onchange={goRef}>{#each media as m (m[0])}<option value={m[0]}>{m[1]}</option>{/each}</select></label>
        <label class="pick">Into <select bind:value={m2} onchange={goRef}>{#each media as m (m[0])}<option value={m[0]}>{m[1]}</option>{/each}</select></label>
      </div>
      <Field label="Angle in" bind:value={angle} unit="°" step={5} min={0} max={89} />
      <div class="row"><Button small primary onclick={goRef}>Bend it</Button></div>
      {#if ref}
        <div class="grid">
          <Readout label="Angle out" value={ref.out_deg === null ? '–' : num(ref.out_deg, 1)} unit="°" note={ref.out_deg === null ? 'All reflected' : ''} status={ref.out_deg === null ? 'warning' : 'normal'} />
          <Readout label="Critical angle" value={ref.critical_deg === null ? 'None' : num(ref.critical_deg, 1)} unit={ref.critical_deg === null ? '' : '°'} />
        </div>
      {/if}
    </Frame>
    <Frame label="Lens">
      <Field label="Focal length" bind:value={f} unit="cm" />
      <Field label="Object distance" bind:value={u} unit="cm" />
      <div class="row"><Button small primary onclick={goLens}>Find the image</Button></div>
      {#if img}
        <div class="grid">
          <Readout label="Image at" value={num(img.image_cm, 1)} unit="cm" />
          <Readout label="Size ×" value={num(Math.abs(img.magnification), 2)} />
          <Readout label="Image is" value={img.kind} note={img.upright ? 'Upright' : 'Upside down'} />
        </div>
      {/if}
    </Frame>
  </div>
</div>

<style>
  .cols { display: flex; gap: 14px; flex-wrap: wrap; align-items: flex-start; }
  .main { display: grid; gap: 12px; }
  .side { display: grid; gap: 12px; width: 400px; }
  .el { display: grid; grid-template-columns: 110px auto; align-items: center; gap: 8px; margin: 1px 0; }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .grid { display: flex; gap: 14px; margin: 6px 0; }
  .row { display: flex; gap: 6px; margin: 8px 0; flex-wrap: wrap; }
  .pick { display: grid; gap: 4px; font-size: 13px; color: var(--text-secondary); margin-bottom: 6px; }
  select { padding: 4px; background: rgba(255, 255, 255, 0.08); color: var(--text-primary); border: 1px solid rgba(255, 255, 255, 0.22); border-radius: 4px; font: inherit; }
  svg text { fill: var(--text-secondary); font-size: 10px; }
  .why { color: var(--text-secondary); font-size: 13px; max-width: 56ch; margin: 6px 0 0; }
  .good { color: var(--status-good); font-size: 14px; } .warn { color: var(--status-warning); font-size: 14px; }
</style>
