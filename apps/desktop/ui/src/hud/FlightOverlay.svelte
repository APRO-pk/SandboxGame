<!--
  Flight overlay (docs/art/HEAVY_HUD_PLAN.md): the HUD as the app really composes
  it — a 3D scene from the wgpu renderer with the HUD drawn over it in the
  transparent webview. The scene here is a frame from that renderer
  (crates/render, `hud_frames` example); in the app it is the live frame and the
  leader anchors come from the renderer's projected part positions (anchors.json).

  This is the reference look: a rendered 3D subject with leader-line callouts and
  edge instruments over it, at the game's stylised fidelity. Honest pre-launch
  telemetry; engine-style chamfered panels; crisp lines; no halos.
-->
<script lang="ts">
  import SegBar from './SegBar.svelte';
  import DotRow from './DotRow.svelte';
  import Dial from './Dial.svelte';
  import Leaders from './Leaders.svelte';
  import type { Leader } from './Leaders.svelte';
  import type { Dot } from './DotRow.svelte';

  let { scene = '/scenes/pad.png' }: { scene?: string } = $props();

  // Callouts on the craft. Anchors sit on the model; labels stand clear of it.
  const leaders: Leader[] = [
    { ax: 52, ay: 18, lx: 70, ly: 13, title: 'Payload', value: '250', unit: 'kg' },
    { ax: 51.5, ay: 26, lx: 70, ly: 25, title: 'Upper stage', value: 'LOX / RP-1' },
    { ax: 50.5, ay: 37, lx: 70, ly: 37, title: 'Interstage', value: 'Armed', status: 'good' },
    { ax: 51.5, ay: 54, lx: 70, ly: 54, title: 'Core tank', value: '96', unit: '%' },
    { ax: 51.5, ay: 64, lx: 70, ly: 66, title: 'Main engines', value: '4 × 148', unit: 'kN' },
    { ax: 44, ay: 22, lx: 27, ly: 17, title: 'Service tower', value: 'Retract T-30', align: 'end' },
    { ax: 49, ay: 70, lx: 27, ly: 74, title: 'Launch pad', value: 'Clamps locked', status: 'good', align: 'end' },
  ];

  const go: Dot[] = [
    { label: 'Guidance', status: 'good' }, { label: 'Propulsion', status: 'good' },
    { label: 'Range safety', status: 'good' }, { label: 'Telemetry', status: 'good' },
    { label: 'Pad power', status: 'good' }, { label: 'Pneumatics', status: 'warning' },
    { label: 'Weather', status: 'good' }, { label: 'Flight computer', status: 'good' },
  ];
</script>

<div class="overlay" aria-label="Launch overlay">
  <img class="scene" src={scene} alt="" />
  <div class="vignette" aria-hidden="true"></div>

  <svg class="brackets" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    <path d="M1 7 V1 H7 M93 1 H99 V7 M99 93 V99 H93 M7 99 H1 V93" />
  </svg>

  <header class="ident">
    <h2>ATLAS 01</h2>
    <div class="sub"><span>PRE-LAUNCH</span><span>PAD 39</span><span>T-00:04:10</span></div>
  </header>

  <Leaders items={leaders} />

  <aside class="panel">
    <div class="h"><i></i>LAUNCH</div>
    <div class="r"><span class="k">COUNTDOWN</span><span class="v"><b>T-04:10</b></span></div>
    <div class="bars">
      <SegBar label="Propellant load" value={96} max={100} unit="%" />
      <SegBar label="Pad power" value={88} max={100} unit="%" tone="bluish-green" />
      <SegBar label="Pneumatics" value={61} max={100} unit="%" tone="orange" status="warning" />
    </div>
    <DotRow label="Go / no-go" dots={go} />
  </aside>

  <div class="band">
    <div class="r sm"><span class="k">WIND</span><span class="v"><b>5</b><small>km/h</small></span></div>
    <div class="r sm"><span class="k">AIR TEMP</span><span class="v"><b>17</b><small>°C</small></span></div>
    <div class="r sm"><span class="k">LOX TEMP</span><span class="v"><b>-183</b><small>°C</small></span></div>
    <div class="r sm"><span class="k">TANK PRESS</span><span class="v"><b>3.1</b><small>bar</small></span></div>
    <div class="r sm"><span class="k">THRUST / W</span><span class="v"><b>1.32</b></span></div>
  </div>

  <div class="attitude">
    <Dial label="Propellant" value={96} max={100} unit="%" digits={0} size={120} />
  </div>
</div>

<style>
  .overlay { position: absolute; inset: 0; overflow: hidden; color: var(--text-primary); font-variant-numeric: tabular-nums; }
  .scene { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
  .vignette { position: absolute; inset: 0; background: radial-gradient(ellipse 85% 85% at 50% 45%, transparent 50%, rgba(0, 0, 0, 0.5)); pointer-events: none; }
  .brackets { position: absolute; inset: 0; width: 100%; height: 100%; }
  .brackets path { fill: none; stroke: color-mix(in srgb, var(--accent-sky-blue) 65%, transparent); stroke-width: 0.4; vector-effect: non-scaling-stroke; }

  .ident { position: absolute; inset-block-start: 6px; inset-inline-start: 8px; text-shadow: 0 1px 4px #05070b; }
  .ident h2 { margin: 0; font-size: 22px; font-weight: 500; letter-spacing: 0.06em; }
  .ident .sub { display: flex; gap: 18px; margin-block-start: 3px; font-size: 11px; letter-spacing: 0.1em; color: var(--text-secondary); }

  .panel {
    position: absolute; inset-block-start: 56px; inset-inline-end: 8px; inline-size: 240px;
    display: grid; gap: 11px; padding: 12px 14px; background: rgba(7, 12, 21, 0.82);
    clip-path: polygon(0 0, calc(100% - 14px) 0, 100% 14px, 100% 100%, 14px 100%, 0 calc(100% - 14px));
    outline: 1px solid rgba(120, 150, 190, 0.22); outline-offset: -1px;
  }
  .h { display: flex; align-items: center; gap: 8px; font-size: 11px; font-weight: 600; letter-spacing: 0.16em; color: var(--text-secondary); }
  .h i { inline-size: 16px; block-size: 2px; background: var(--accent-sky-blue); }
  .r { display: grid; gap: 1px; }
  .r .k { font-size: 10px; letter-spacing: 0.12em; color: var(--text-secondary); }
  .r .v { display: flex; align-items: baseline; gap: 4px; }
  .r b { font-size: 26px; font-weight: 300; line-height: 1; }
  .r small { font-size: 12px; color: var(--text-secondary); }
  .r.sm b { font-size: 19px; }
  .bars { display: grid; gap: 9px; }

  .band {
    position: absolute; inset-block-end: 10px; inset-inline-start: 8px;
    display: flex; gap: 24px; padding: 8px 2px; border-block-start: 1px solid rgba(120, 150, 190, 0.28);
    text-shadow: 0 1px 4px #05070b;
  }
  .attitude { position: absolute; inset-block-end: 8px; inset-inline-end: 10px; text-shadow: 0 1px 4px #05070b; }
</style>
