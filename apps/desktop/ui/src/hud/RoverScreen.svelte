<!-- Rover / ground view (references 2, 10): selection brackets and a context menu
     on the picked object, a mini-map, a camera dial, and a readout row. -->
<script lang="ts">
  import Screen from './Screen.svelte';
  import Dial from './Dial.svelte';
  import Stat from './Stat.svelte';

  const actions = [
    { id: 'lights', d: 'M8 1 A5 5 0 0 1 8 11 A5 5 0 0 1 8 1 M6 12 H10 M6 14 H10' },
    { id: 'camera', d: 'M2 4 H6 L7 2 H9 L10 4 H14 V13 H2 Z M8 6 A3 3 0 1 1 8 12 A3 3 0 0 1 8 6' },
    { id: 'voice', d: 'M8 2 A2 2 0 0 1 10 4 V8 A2 2 0 0 1 6 8 V4 A2 2 0 0 1 8 2 M4 8 A4 4 0 0 0 12 8 M8 12 V15' },
  ];
  const menu = ['GO HERE', 'ANALYSE', 'ZOOM', 'GRAB'];
  let active = $state(1);
</script>

<Screen title="DAEDALUS" sub={['ROVER', 'SECTOR 4', 'SOL 128']} backdrop="/scenes/pad_dusk.png">
  <!-- Left action rail. -->
  <div class="rail">
    {#each actions as a, i (a.id)}
      <button class="round" aria-label={a.id} tabindex={i === 0 ? 0 : -1}><svg viewBox="0 0 16 16"><path d={a.d} /></svg></button>
    {/each}
  </div>

  <!-- Selection brackets on the craft. -->
  <svg class="sel" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    <path d="M55 26 h-4 v4 M66 26 h4 v4 M55 82 h-4 v-4 M66 82 h4 v-4" />
  </svg>

  <!-- Context menu by the selection. -->
  <div class="ctx">
    <div class="ctitle">PROJECT DAEDALUS</div>
    {#each menu as m, i (m)}
      <button class={['mi', { on: active === i }]} tabindex={i === 0 ? 0 : -1} onclick={() => (active = i)}>{m}</button>
    {/each}
  </div>

  <!-- Mini-map, top-right. -->
  <div class="minimap">
    <svg viewBox="0 0 100 64" aria-hidden="true">
      <rect x="0" y="0" width="100" height="64" class="mm-bg" />
      <path class="mm-path" d="M20 54 Q40 40 55 30 T86 14" />
      <circle class="mm-you" cx="55" cy="30" r="3.2" />
    </svg>
    <div class="mm-lab">MAP YOUR JOURNEY</div>
  </div>

  <!-- Camera dial, bottom-right. -->
  <div class="cam"><Dial label="Camera heading" value={212} min={0} max={360} unit="°" digits={0} size={120} sweep /></div>

  <!-- Readout row, bottom. -->
  <div class="band">
    <Stat label="Energy" value="250" unit="km" size="sm" />
    <Stat label="Humidity" value="75" unit="%" size="sm" />
    <Stat label="Temp" value="17" unit="°C" size="sm" />
    <Stat label="Pressure" value="12.49" unit="kPa" size="sm" />
    <Stat label="Signal delay" value="4m 34s" size="sm" status="warning" />
  </div>
</Screen>

<style>
  .rail { position: absolute; inset-block-start: 40%; inset-inline-start: 12px; display: grid; gap: 8px; }
  .round { pointer-events: auto; inline-size: 34px; block-size: 34px; border-radius: 50%; display: grid; place-items: center; background: rgba(7, 12, 21, 0.5); border: 0; outline: 1px solid rgba(160, 180, 205, 0.4); outline-offset: -1px; cursor: pointer; }
  .round svg { inline-size: 16px; } .round path { fill: none; stroke: var(--text-primary); stroke-width: 1.1; }
  .round:hover { background: rgba(10, 20, 34, 0.8); }

  .sel { position: absolute; inset: 0; width: 100%; height: 100%; }
  .sel path { fill: none; stroke: var(--accent-sky-blue); stroke-width: 0.4; vector-effect: non-scaling-stroke; }

  .ctx { position: absolute; inset-block-start: 40%; inset-inline-start: 62%; min-inline-size: 150px; text-shadow: 0 1px 4px #05070b; }
  .ctitle { font-size: 15px; letter-spacing: 0.06em; margin-block-end: 8px; }
  .mi { pointer-events: auto; display: block; inline-size: 100%; text-align: start; font: inherit; font-size: 12px; letter-spacing: 0.1em; color: var(--text-primary); padding: 7px 12px; background: rgba(7, 12, 21, 0.6); border: 0; border-block-end: 1px solid rgba(120, 150, 190, 0.18); cursor: pointer; }
  .mi.on { background: rgba(230, 236, 245, 0.9); color: #0b1422; }
  .mi:hover:not(.on) { background: rgba(10, 20, 34, 0.85); }

  .minimap { position: absolute; inset-block-start: 10px; inset-inline-end: 10px; inline-size: 210px; background: rgba(7, 12, 21, 0.72); outline: 1px solid rgba(120, 150, 190, 0.3); outline-offset: -1px; padding: 4px; }
  .minimap svg { display: block; inline-size: 100%; }
  .mm-bg { fill: rgba(40, 54, 70, 0.5); } .mm-path { fill: none; stroke: var(--accent-sky-blue); stroke-width: 1.4; stroke-dasharray: 3 2; }
  .mm-you { fill: var(--accent-orange); }
  .mm-lab { text-align: center; font-size: 10px; letter-spacing: 0.12em; color: var(--text-secondary); padding: 4px 0 2px; }

  .cam { position: absolute; inset-block-end: 56px; inset-inline-end: 14px; text-shadow: 0 1px 4px #05070b; }
  .band { position: absolute; inset-block-end: 12px; inset-inline-start: 12px; display: flex; gap: 26px; padding-block-start: 8px; border-block-start: 1px solid rgba(120, 150, 190, 0.3); text-shadow: 0 1px 4px #05070b; }
</style>
