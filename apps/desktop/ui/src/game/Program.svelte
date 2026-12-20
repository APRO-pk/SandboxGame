<!-- Block programs: a list of blocks that flies the rocket. Launch first, then run. -->
<script lang="ts">
  import Frame from '../vehicles/Frame.svelte';
  import Button from '../glass/Button.svelte';
  import type { ProgramBlock, ProgramView } from '../world/bridge';

  let { program, onset, onrun, onstop }:
    { program: ProgramView; onset: (b: ProgramBlock[], mode: string, text: string) => void; onrun: () => void; onstop: () => void } = $props();
  // svelte-ignore state_referenced_locally
  let blocks = $state<ProgramBlock[]>(structuredClone($state.snapshot(program.blocks)));
  let dirty = $state(false);
  // svelte-ignore state_referenced_locally
  let mode = $state(program.mode === 'text' ? 'text' : 'blocks');
  // svelte-ignore state_referenced_locally
  let text = $state(program.text);
  const builtins = 'altitude() km · speed() m/s · vertical_speed() · apoapsis() km · periapsis() km · thrust() kN · mass() t · time() s · throttle(percent) · pitch(degrees from up) · stage() · print(…) · abs min max sqrt floor round clamp random';

  const kinds: [string, string][] = [['throttle', 'Throttle'], ['pitch', 'Point'], ['pitch_over_height', 'Turn while climbing'], ['stage', 'Fire next stage'], ['wait', 'Wait'], ['wait_until', 'Wait until'], ['end', 'End']];
  const sensors: [string, string][] = [['time', 'time, s'], ['altitude_km', 'height, km'], ['speed_m_s', 'speed, m/s'], ['vertical_speed_m_s', 'climb rate, m/s'], ['apoapsis_km', 'orbit high point, km'], ['periapsis_km', 'orbit low point, km'], ['thrust_kn', 'thrust, kN']];
  const blank = (kind: string): ProgramBlock => ({ kind, a: kind === 'throttle' ? 100 : 0, b: 0, c: 0, d: 0, sensor: 'altitude_km', compare: 'above' });

  function change() { dirty = true; }
  function add(kind: string) { blocks.push(blank(kind)); change(); }
  function move(i: number, d: number) {
    const j = i + d;
    if (j < 0 || j >= blocks.length) return;
    [blocks[i], blocks[j]] = [blocks[j], blocks[i]];
    change();
  }
  function remove(i: number) { blocks.splice(i, 1); change(); }
  function save() { onset($state.snapshot(blocks), mode, text); dirty = false; }
  function pick(m: string) { if (m !== mode) { mode = m; dirty = true; } }
</script>

<div class="modes" role="group" aria-label="Program kind">
  <Button small pressed={mode === 'blocks'} onclick={() => pick('blocks')}>Blocks</Button>
  <Button small pressed={mode === 'text'} onclick={() => pick('text')}>Text</Button>
</div>
<div class="cols">
  {#if mode === 'text'}
  <Frame label="Program · text">
    <textarea aria-label="Program text" spellcheck="false" bind:value={text} oninput={change} rows="20"></textarea>
    <p class="why">The lines before <code>def tick():</code> run once at launch; <code>tick()</code> runs every frame. A script can only read the flight and set the controls: it has no way to open a file or reach the network.</p>
    <p class="why"><b>Built in:</b> {builtins}</p>
  </Frame>
  {:else}
  <Frame label={`Program · ${blocks.length} blocks`}>
    <ol>
      {#each blocks as b, i (i)}
        <li class={['blk', b.kind]}>
          <span class="n">{i + 1}</span>
          <select aria-label={`Block ${i + 1}`} bind:value={b.kind} onchange={change}>{#each kinds as [v, l] (v)}<option value={v}>{l}</option>{/each}</select>
          <span class="args">
            {#if b.kind === 'throttle'}to <input type="number" min="0" max="100" bind:value={b.a} oninput={change} /> %
            {:else if b.kind === 'pitch'}<input type="number" min="0" max="180" bind:value={b.a} oninput={change} />° from straight up
            {:else if b.kind === 'pitch_over_height'}from <input type="number" min="0" bind:value={b.a} oninput={change} /> km to <input type="number" min="0" bind:value={b.b} oninput={change} /> km, <input type="number" min="0" max="180" bind:value={b.c} oninput={change} />° → <input type="number" min="0" max="180" bind:value={b.d} oninput={change} />°
            {:else if b.kind === 'wait'}<input type="number" min="0" bind:value={b.a} oninput={change} /> s
            {:else if b.kind === 'wait_until'}
              <select aria-label="Reading" bind:value={b.sensor} onchange={change}>{#each sensors as [v, l] (v)}<option value={v}>{l}</option>{/each}</select>
              <select aria-label="Above or below" bind:value={b.compare} onchange={change}><option value="above">is above</option><option value="below">is below</option></select>
              <input type="number" bind:value={b.a} oninput={change} />
            {/if}
          </span>
          <span class="tools">
            <button type="button" aria-label="Move up" onclick={() => move(i, -1)}>↑</button>
            <button type="button" aria-label="Move down" onclick={() => move(i, 1)}>↓</button>
            <button type="button" aria-label="Remove" onclick={() => remove(i)}>×</button>
          </span>
        </li>
      {/each}
    </ol>
    <div class="add">
      {#each kinds as [v, l] (v)}<Button onclick={() => add(v)}>+ {l}</Button>{/each}
    </div>
  </Frame>
  {/if}
  <Frame label="Run">
    <p class="why">Build a rocket, press Launch, then come back and run the program: it flies the rocket instead of you. Time warp stays at 1× while it runs.</p>
    <div class="row">
      <Button onclick={save} disabled={!dirty}>Keep changes</Button>
      <Button onclick={onrun} disabled={dirty}>Run on the flight</Button>
      <Button onclick={onstop} disabled={!program.running}>Stop</Button>
    </div>
    <p class="state">{program.running ? (program.finished ? 'Program finished.' : 'Program flying.') : 'Not running.'}{dirty ? ' Keep your changes before running.' : ''}</p>
    {#if program.error}<p class="err" role="alert">Stopped: {program.error}</p>{/if}
    {#if program.log.length}
      <pre class="log" aria-label="Printed">{program.log.slice(-12).join('\n')}</pre>
    {/if}
  </Frame>
</div>

<style>
  .cols { display: grid; grid-template-columns: minmax(520px, 2fr) minmax(260px, 1fr); gap: 16px; align-items: start; }
  ol { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; max-height: 58vh; overflow: auto; }
  .blk { display: grid; grid-template-columns: 22px 170px 1fr auto; gap: 8px; align-items: center; padding: 4px 6px; border-left: 3px solid var(--accent-sky-blue); background: rgba(120, 170, 230, 0.06); font-size: 13px; }
  .blk.stage { border-left-color: var(--status-warning); }
  .blk.wait, .blk.wait_until { border-left-color: var(--text-secondary); }
  .blk.end { border-left-color: var(--status-critical); }
  .n { color: var(--text-secondary); font-variant-numeric: tabular-nums; }
  .args { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; color: var(--text-secondary); }
  input, select { font: inherit; color: var(--text-primary); background: rgba(4, 10, 20, 0.7); border: 1px solid rgba(140, 180, 230, 0.35); padding: 3px 6px; }
  input[type='number'] { width: 64px; }
  .tools button { all: unset; cursor: pointer; padding: 2px 6px; color: var(--text-secondary); }
  .tools button:hover, .tools button:focus-visible { color: var(--text-primary); }
  .add { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; }
  .row { display: flex; gap: 8px; flex-wrap: wrap; }
  .why { margin: 0 0 10px; color: var(--text-secondary); font-size: 13px; }
  .state { margin: 10px 0 0; font-size: 13px; }
  .modes { display: flex; gap: 6px; margin-bottom: 10px; }
  textarea { width: 100%; box-sizing: border-box; font: 13px/1.5 var(--font-mono, ui-monospace, monospace); color: var(--text-primary); background: rgba(4, 10, 20, 0.75); border: 1px solid rgba(140, 180, 230, 0.35); padding: 8px; tab-size: 4; resize: vertical; }
  code { font-family: var(--font-mono, ui-monospace, monospace); }
  .err { color: var(--status-critical); font-size: 13px; margin: 8px 0 0; }
  .log { margin: 8px 0 0; padding: 6px 8px; max-height: 160px; overflow: auto; font: 12px/1.4 var(--font-mono, ui-monospace, monospace); background: rgba(4, 10, 20, 0.6); color: var(--text-secondary); }
</style>
