<!-- System map (reference 3): orbits as thin ellipses, bodies on leader labels,
     a route list, a filter list and a timeline. -->
<script lang="ts">
  import Screen from './Screen.svelte';
  import Bezel from './Bezel.svelte';

  const sun = { x: 52, y: 40 };
  // Orbits (rx, ry) and the body on each (angle in turns).
  const bodies = [
    { rx: 16, ry: 9, a: 0.62, name: 'TERRA', note: 'Home, 302 km craft', r: 3.2, fill: 'var(--accent-sky-blue)' },
    { rx: 27, ry: 15, a: 0.15, name: 'GATEWAY', note: 'Station, docking', r: 2.2, fill: 'var(--text-secondary)' },
    { rx: 38, ry: 21, a: 0.80, name: 'AREA 18', note: 'Outpost, fuel', r: 2.6, fill: 'var(--accent-vermillion)' },
  ];
  const bx = (b: typeof bodies[number]) => sun.x + b.rx * Math.cos(b.a * 2 * Math.PI);
  const by = (b: typeof bodies[number]) => sun.y + b.ry * Math.sin(b.a * 2 * Math.PI);

  const filters = [['Labels', true], ['Orbits', true], ['Routes', true], ['Jump points', false]] as [string, boolean][];
  const route = [
    ['CURRENT', 'Terra, low orbit'], ['WAYPOINT', 'Gateway station'], ['WAYPOINT', 'Area 18 outpost'], ['ARRIVE', 'Terra landing'],
  ];
  const ticks = ['06:00', '09:00', '12:00', '15:00', '18:00'];
</script>

<Screen title="SYSTEM MAP" sub={['SOL SYSTEM', '3 BODIES', 'ROUTE #3 PLANNED']} grid>
  <svg class="map" viewBox="0 0 128 72" aria-hidden="true">
    {#each bodies as b (b.name)}<ellipse cx={sun.x} cy={sun.y} rx={b.rx} ry={b.ry} />{/each}
    <!-- planned route arc between bodies -->
    <path class="route" d="M{bx(bodies[0])} {by(bodies[0])} L{bx(bodies[1])} {by(bodies[1])} L{bx(bodies[2])} {by(bodies[2])}" />
    <circle class="sun" cx={sun.x} cy={sun.y} r="4.4" />
    {#each bodies as b (b.name)}
      <g>
        <line class="lead" x1={bx(b)} y1={by(b)} x2={bx(b) + 8} y2={by(b) - 5} />
        <circle cx={bx(b)} cy={by(b)} r={b.r} fill={b.fill} />
        <text class="bn" x={bx(b) + 9} y={by(b) - 5}>{b.name}</text>
        <text class="bnote" x={bx(b) + 9} y={by(b) - 1.5}>{b.note}</text>
      </g>
    {/each}
    <text class="sunlabel" x={sun.x} y={sun.y + 8}>SOL</text>
  </svg>

  <Bezel label="TRADE ROUTE #3" style="position:absolute; top:84px; left:10px; width:244px;">
    {#each route as [tag, name], i (i)}
      <div class={['wp', { now: i === 0 }]}>
        <span class="wtag">{tag}</span>
        <span class="wname">{name}</span>
      </div>
    {/each}
  </Bezel>

  <Bezel label="FILTER" style="position:absolute; top:84px; right:10px; width:180px;">
    {#each filters as [name, on], i (name)}
      <label class="flt"><input type="checkbox" checked={on} tabindex={i === 0 ? 0 : -1} /><span>{name}</span></label>
    {/each}
  </Bezel>

  <div class="timeline" aria-hidden="true">
    <div class="tl-line"></div>
    {#each ticks as t, i (t)}
      <div class="tick" style:left="{(i / (ticks.length - 1)) * 100}%"><span class={['dot', { on: i <= 2 }]}></span><span class="tl">{t}</span></div>
    {/each}
  </div>
</Screen>

<style>
  .map { position: absolute; inset: 40px 0 70px 0; width: 100%; height: calc(100% - 110px); }
  .map ellipse { fill: none; stroke: rgba(170, 190, 215, 0.26); stroke-width: 0.2; }
  .map .route { fill: none; stroke: color-mix(in srgb, var(--accent-sky-blue) 75%, transparent); stroke-width: 0.35; stroke-dasharray: 1.2 1; }
  .map .sun { fill: var(--accent-orange); }
  .map .lead { stroke: rgba(170, 190, 215, 0.5); stroke-width: 0.15; }
  .map .bn { fill: var(--text-primary); font-size: 2.2px; letter-spacing: 0.08em; }
  .map .bnote { fill: var(--text-secondary); font-size: 1.5px; }
  .map .sunlabel { fill: var(--text-secondary); font-size: 1.8px; text-anchor: middle; letter-spacing: 0.1em; }

  .wp { display: grid; gap: 1px; padding: 5px 0; border-block-end: 1px solid rgba(120, 150, 190, 0.14); }
  .wp.now .wname { color: var(--accent-sky-blue); }
  .wtag { font-size: 10px; letter-spacing: 0.12em; color: var(--text-secondary); }
  .wname { font-size: 14px; }
  .flt { display: flex; align-items: center; gap: 8px; font-size: 13px; color: var(--text-primary); }
  .flt input { accent-color: var(--accent-sky-blue); }

  .timeline { position: absolute; inset-block-end: 14px; inset-inline: 60px; height: 30px; }
  .tl-line { position: absolute; inset-block-start: 6px; inset-inline: 0; height: 1px; background: rgba(120, 150, 190, 0.3); }
  .tick { position: absolute; transform: translateX(-50%); display: grid; justify-items: center; }
  .dot { inline-size: 7px; block-size: 7px; background: rgba(140, 160, 190, 0.3); }
  .dot.on { background: var(--accent-sky-blue); }
  .tl { margin-block-start: 5px; font-size: 10px; letter-spacing: 0.08em; color: var(--text-secondary); }
</style>
