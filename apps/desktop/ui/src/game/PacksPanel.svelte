<!-- Data packs on this computer: install one from a file, see what it holds,
     add its challenges to your own, load a script or fly from its planet,
     and try a plug-in's reading. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Button from '../glass/Button.svelte';
  import { call, type PackRow, type PackContents } from '../world/bridge';

  let { fixture = null, onerror }: { fixture?: { packs: PackRow[]; contents: PackContents } | null; onerror: (m: string) => void } = $props();

  // svelte-ignore state_referenced_locally
  let packs = $state<PackRow[]>(fixture?.packs ?? []);
  // svelte-ignore state_referenced_locally
  let open = $state<PackContents | null>(fixture?.contents ?? null);
  let path = $state('');
  let note = $state('');
  let tryIn = $state({ speed: 1000, mass: 2000, alt: 0 });
  let reading = $state<Record<number, string>>({});

  async function run<T>(p: Promise<T | null>): Promise<T | null> {
    try { return await p; } catch (e) { onerror(String(e)); return null; }
  }
  onMount(async () => { if (!fixture) packs = (await run(call('pack_list'))) ?? []; });

  const trustWord: Record<string, string> = { school: 'From your school', signed: 'Signed, not by your school', unsigned: 'Unsigned' };
  const counts = (p: PackRow) =>
    [[p.challenges, 'challenge'], [p.planets, 'planet'], [p.scripts, 'script'], [p.plugins, 'plug-in']]
      .filter(([n]) => (n as number) > 0).map(([n, w]) => `${n} ${w}${n === 1 ? '' : 's'}`).join(' · ');

  async function install() {
    const r = await run(call('pack_install', { path }));
    if (r) { packs = r; note = 'Installed.'; path = ''; }
  }
  async function show(id: string) { open = await run(call('pack_open', { name: id })); reading = {}; }
  async function remove(id: string) {
    const r = await run(call('pack_remove', { name: id }));
    if (r) { packs = r; if (open?.row.id === id) open = null; }
  }
  async function addChallenges() {
    if (!open) return;
    const n = await run(call('pack_add_challenges', { name: open.row.id }));
    if (n !== null) note = `${n} challenge${n === 1 ? '' : 's'} added to your own challenges.`;
  }
  async function loadScript(text: string) {
    const g = await run(call('game_state'));
    if (g) { const r = await run(call('program_set', { ...g.program, mode: 'text', text })); if (r) note = 'Loaded into the Program tab.'; }
  }
  async function fly(i: number) {
    if (!open) return;
    const r = await run(call('planet_fly', open.planets[i]));
    if (r) note = `The next launch is from ${open.planets[i].name}.`;
  }
  async function tryPlugin(i: number) {
    if (!open) return;
    const v = await run(call('plugin_try', { pack: open.row.id, index: i, time_s: 0, altitude_m: tryIn.alt, speed_m_s: tryIn.speed, vertical_m_s: 0, mass_kg: tryIn.mass, thrust_n: 0 }));
    if (v !== null) reading = { ...reading, [i]: Number(v).toPrecision(4) };
  }
</script>

<div class="packs">
  <div class="col">
    <Frame label="Installed packs">
      {#if packs.length === 0}<p class="quiet">No packs yet. A pack is one .datapack.json file from a friend, your teacher or the library.</p>{/if}
      <ul>
        {#each packs as p (p.id)}
          <li class={{ on: open?.row.id === p.id }}>
            <button class="name" onclick={() => show(p.id)}>{p.name}</button>
            <span class="by">by {p.author}</span>
            <span class={['trust', p.trust]}>{trustWord[p.trust] ?? p.trust}</span>
            <span class="what">{counts(p)}</span>
          </li>
        {/each}
      </ul>
      <div class="row">
        <label class="grow">Install from a file <input bind:value={path} placeholder="D:\packs\starter.datapack.json" /></label>
        <Button disabled={!path.trim()} onclick={install}>Install</Button>
      </div>
      <p class="quiet small">Every pack is checked before it is kept. Plug-ins cannot read files, the clock or the network, and a signed pack that was changed is refused.</p>
    </Frame>
  </div>

  {#if open}
    <div class="col">
      <Frame label={open.row.name}>
        {#if open.row.about}<p class="about">{open.row.about}</p>{/if}
        {#if open.row.credits.length}<p class="quiet small">Remixed from {open.row.credits.join(', then ')}</p>{/if}
        {#if note}<p class="note" role="status">{note}</p>{/if}

        {#if open.challenges.length}
          <h3>Challenges</h3>
          <ul class="items">{#each open.challenges as c (c.name)}<li><b>{c.name}</b> <span class="quiet">{c.text}</span></li>{/each}</ul>
          <Button small onclick={addChallenges}>Add to my challenges</Button>
          <p class="quiet small">Pack challenges are practice: they are never marked.</p>
        {/if}
        {#if open.planets.length}
          <h3>Planets</h3>
          <ul class="items">{#each open.planets as p, i (i)}<li><b>{p.name}</b> <span class="quiet">{p.layers.length} layer{p.layers.length === 1 ? '' : 's'} · {p.air_bar} bar of {p.air.replace('_', ' ')} · day {p.day_hours} h</span> <Button small onclick={() => fly(i)}>Fly from here</Button></li>{/each}</ul>
        {/if}
        {#if open.scripts.length}
          <h3>Scripts</h3>
          <ul class="items">{#each open.scripts as s (s.name)}<li><b>{s.name}</b> <span class="quiet">{s.text.split('\n').length} lines</span> <Button small onclick={() => loadScript(s.text)}>Load into Program</Button></li>{/each}</ul>
        {/if}
        {#if open.plugins.length}
          <h3>Plug-ins</h3>
          <div class="try">
            <label>Speed (m/s) <input type="number" bind:value={tryIn.speed} /></label>
            <label>Mass (kg) <input type="number" bind:value={tryIn.mass} /></label>
            <label>Height (m) <input type="number" bind:value={tryIn.alt} /></label>
          </div>
          <ul class="items">{#each open.plugins as p, i (p.name)}<li><b>{p.name}</b> <span class="quiet">{p.text}</span> <Button small onclick={() => tryPlugin(i)}>Read</Button>{#if reading[i]}<span class="val">{reading[i]}</span>{/if}</li>{/each}</ul>
        {/if}
        <div class="row end"><Button small onclick={() => open && remove(open.row.id)}>Remove pack</Button></div>
      </Frame>
    </div>
  {/if}
</div>

<style>
  .packs { display: grid; grid-template-columns: minmax(320px, 440px) minmax(360px, 1fr); gap: 16px; align-items: start; color: var(--text-primary); }
  .col { display: grid; gap: 16px; }
  ul { list-style: none; padding: 0; margin: 0 0 10px; display: grid; gap: 6px; }
  li { display: flex; flex-wrap: wrap; align-items: baseline; gap: 2px 10px; padding: 6px 8px; border-radius: 6px; }
  li.on { background: rgba(86, 180, 233, 0.12); }
  .name { all: unset; cursor: pointer; font-weight: 600; text-decoration: underline; text-underline-offset: 3px; }
  .name:focus-visible { outline: 2px solid var(--focus-ring, #56b4e9); }
  .by, .what { color: var(--text-secondary); font-size: 13px; }
  .trust { font-size: 12px; font-weight: 600; margin-left: auto; }
  .trust.school { color: var(--status-good); }
  .trust.signed { color: var(--text-secondary); }
  .trust.unsigned { color: var(--status-warning); }
  .what { flex-basis: 100%; }
  .items li { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 4px 0; }
  .row { display: flex; gap: 8px; align-items: end; }
  .row.end { justify-content: end; margin-top: 8px; }
  .grow { flex: 1; }
  label { display: grid; gap: 3px; font-size: 12px; color: var(--text-secondary); }
  input { font: inherit; font-size: 14px; color: var(--text-primary); background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.18); border-radius: 6px; padding: 4px 6px; min-width: 0; }
  .try { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; margin-bottom: 6px; }
  h3 { font-size: 12px; letter-spacing: 0.08em; text-transform: uppercase; color: var(--text-secondary); margin: 14px 0 6px; font-weight: 600; }
  .about { margin: 0 0 6px; max-width: 60ch; }
  .quiet { color: var(--text-secondary); }
  .small { font-size: 12px; }
  .note { color: var(--status-good); font-weight: 600; margin: 6px 0; }
  .val { font-size: 18px; font-weight: 300; font-variant-numeric: tabular-nums; }
</style>
