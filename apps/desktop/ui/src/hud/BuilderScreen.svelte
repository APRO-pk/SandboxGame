<!-- Builder (references 4, 7, 8): the craft on the pad, a part palette, round
     part hotspots, a stats panel and corner actions. -->
<script lang="ts">
  import Screen from './Screen.svelte';
  import Bezel from './Bezel.svelte';
  import Stat from './Stat.svelte';
  import SegBar from './SegBar.svelte';

  // Part palette glyphs (simple line shapes, not icons from a set).
  const parts = [
    { id: 'nose', d: 'M8 2 L13 13 H3 Z' },
    { id: 'tank', d: 'M3 2 H13 V14 H3 Z M3 6 H13 M3 10 H13' },
    { id: 'engine', d: 'M4 2 H12 L14 14 H2 Z' },
    { id: 'fin', d: 'M3 2 V14 L13 10 V6 Z' },
    { id: 'chute', d: 'M2 7 A6 6 0 0 1 14 7 Z M6 7 V13 M10 7 V13' },
    { id: 'decoupler', d: 'M3 5 H13 V7 H3 Z M3 9 H13 V11 H3 Z' },
    { id: 'tank2', d: 'M4 2 H12 V14 H4 Z M4 8 H12' },
    { id: 'probe', d: 'M8 2 V14 M3 5 H13 M5 8 H11' },
  ];
  // Round hotspots on the craft (percent of the layer).
  const spots = [
    { x: 46, y: 20, label: 'Payload' }, { x: 45, y: 34, label: 'Upper tank' },
    { x: 45, y: 52, label: 'Interstage' }, { x: 45, y: 68, label: 'Core tank' },
    { x: 45, y: 82, label: 'Engines' },
  ];
  let selected = $state(2);
</script>

<Screen title="ORBITER 01" sub={['BUILD', 'JAIUM-CLASS', 'MEDIUM LIFT']} backdrop="/scenes/busy.png">
  <!-- Part palette, top. -->
  <div class="palette" role="toolbar" aria-label="Parts">
    {#each parts as p, i (p.id)}
      <button class="part" aria-label={p.id} aria-pressed={selected === i} tabindex={i === 0 ? 0 : -1} onclick={() => (selected = i)}>
        <svg viewBox="0 0 16 16"><path d={p.d} /></svg>
      </button>
    {/each}
  </div>

  <!-- Round hotspots on the model. -->
  {#each spots as s, i (i)}
    <button class="spot" style:left="{s.x}%" style:top="{s.y}%" aria-label={s.label} tabindex="-1">
      <span></span>
    </button>
  {/each}

  <!-- Stats panel, right. -->
  <Bezel label="SHIP STATISTICS" style="position:absolute; top:84px; right:10px; width:236px;">
    <div class="stats">
      <Stat label="Mass" value="48.2" unit="t" />
      <Stat label="Thrust" value="592" unit="kN" />
      <Stat label="TWR" value="1.32" />
      <Stat label="Stages" value="2" />
    </div>
    <SegBar label="Delta-v" value={74} max={100} unit="%" />
    <SegBar label="Stability" value={88} max={100} unit="%" tone="bluish-green" />
    <SegBar label="Part stress" value={36} max={100} unit="%" tone="orange" />
    <div class="cost"><Stat label="Build cost" value="785" unit="cr" size="sm" /><Stat label="Parts" value="13" size="sm" /></div>
  </Bezel>

  <!-- Corner actions. -->
  <div class="actions">
    <button class="act">CLOSE</button>
    <button class="act ghost">BLUEPRINT</button>
    <button class="act primary">BUILD</button>
  </div>
</Screen>

<style>
  .palette { position: absolute; inset-block-start: 8px; inset-inline-start: 50%; transform: translateX(-50%); display: flex; gap: 4px; padding: 6px; background: rgba(7, 12, 21, 0.82); outline: 1px solid rgba(120, 150, 190, 0.22); outline-offset: -1px; }
  .part { pointer-events: auto; inline-size: 34px; block-size: 34px; display: grid; place-items: center; background: rgba(140, 160, 190, 0.06); border: 0; outline: 1px solid rgba(120, 150, 190, 0.18); outline-offset: -1px; cursor: pointer; }
  .part[aria-pressed='true'] { background: color-mix(in srgb, var(--accent-sky-blue) 24%, transparent); outline-color: var(--accent-sky-blue); }
  .part svg { inline-size: 18px; } .part path { fill: none; stroke: var(--text-primary); stroke-width: 1.2; }
  .part[aria-pressed='true'] path { stroke: var(--accent-sky-blue); }

  .spot { position: absolute; pointer-events: auto; inline-size: 26px; block-size: 26px; transform: translate(-50%, -50%); background: none; border: 0; cursor: pointer; display: grid; place-items: center; }
  .spot::before { content: ''; position: absolute; inset: 0; border: 1px solid color-mix(in srgb, var(--accent-sky-blue) 70%, transparent); border-radius: 50%; }
  .spot span { inline-size: 6px; block-size: 6px; border-radius: 50%; background: var(--accent-sky-blue); }
  .spot:hover::before, .spot:focus-visible::before { border-color: var(--accent-orange); }
  .spot:focus-visible { outline: none; }

  .stats { display: grid; grid-template-columns: 1fr 1fr; gap: 10px 14px; }
  .cost { display: flex; gap: 20px; }

  .actions { position: absolute; inset-block-end: 12px; inset-inline-start: 50%; transform: translateX(-50%); display: flex; gap: 10px; }
  .act { pointer-events: auto; font: inherit; font-size: 12px; letter-spacing: 0.1em; color: var(--text-primary); padding: 8px 18px; background: rgba(7, 12, 21, 0.8); border: 0; outline: 1px solid rgba(120, 150, 190, 0.3); outline-offset: -1px; cursor: pointer; clip-path: polygon(0 0, calc(100% - 9px) 0, 100% 9px, 100% 100%, 9px 100%, 0 calc(100% - 9px)); }
  .act.ghost { color: var(--text-secondary); }
  .act.primary { background: color-mix(in srgb, var(--accent-sky-blue) 26%, rgba(7,12,21,0.8)); outline-color: var(--accent-sky-blue); }
  .act:hover { background: rgba(10, 20, 34, 0.9); }
</style>
