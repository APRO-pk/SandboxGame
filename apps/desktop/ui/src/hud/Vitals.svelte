<!--
  Mission-control HUD (docs/art/HEAVY_HUD_PLAN.md, reference B). A diegetic
  cockpit, not a dashboard: a central orbital view with instruments anchored to
  the screen edges, the way the reference flight and rover displays frame their
  subject. Sharp chamfered panels, crisp one-pixel lines, no halos, no card grid.

  Every figure is flight telemetry with honest physics (a vessel in a 302 km
  circular orbit: v = sqrt(GM/r) ≈ 7.73 km/s, period ≈ 90.5 min). In the app
  these come from the vehicle bridge; here they are one coherent snapshot. The
  same instruments serve a vessel in flight, a selected planet in Worlds, and a
  crew tile on the teacher screen.
-->
<script lang="ts">
  import SegBar from './SegBar.svelte';
  import DotRow from './DotRow.svelte';
  import Dial from './Dial.svelte';
  import Sparkline from './Sparkline.svelte';
  import type { Dot } from './DotRow.svelte';

  const v = {
    altitude: 302, velocity: 7726, period: 90.5, incl: 51.6,
    apoapsis: 318, periapsis: 296,
    propellant: 0.64, deltaV: 0.41, power: 0.78,
    pitch: -2.4, yaw: 7.1, gForce: 0.0, hullTemp: 6, oxygen: 21,
    orbitFrac: 0.62,
  };

  const systems: Dot[] = [
    { label: 'Guidance', status: 'good' }, { label: 'Navigation', status: 'good' },
    { label: 'Propulsion', status: 'good' }, { label: 'Reaction control', status: 'good' },
    { label: 'Power bus A', status: 'good' }, { label: 'Power bus B', status: 'warning' },
    { label: 'Thermal', status: 'good' }, { label: 'Life support', status: 'good' },
    { label: 'Comms uplink', status: 'good' }, { label: 'Comms downlink', status: 'good' },
    { label: 'Payload', status: 'good' }, { label: 'Reaction wheel 3', status: 'critical' },
  ];

  const hullTrend = [5.6, 5.8, 6.1, 6.3, 6.2, 6.0, 5.9, 6.1, 6.4, 6.5, 6.3, 6.0];
  const powerTrend = [0.72, 0.74, 0.79, 0.81, 0.78, 0.76, 0.77, 0.8, 0.82, 0.79, 0.78, 0.78];

  // Orbit marker on the ellipse.
  const rad = (f: number) => f * 2 * Math.PI;
  const ox = (f: number) => 150 + 96 * Math.cos(rad(f));
  const oy = (f: number) => 120 + 58 * Math.sin(rad(f));
</script>

<div class="hud" aria-label="Mission control">
  <!-- Viewport corner brackets around the whole frame. -->
  <svg class="brackets" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    <path d="M1 7 V1 H7 M93 1 H99 V7 M99 93 V99 H93 M7 99 H1 V93" />
  </svg>

  <!-- Central subject: the planet limb and the orbit. Its shading is the body's
       own surface, not a halo. -->
  <div class="stage" aria-hidden="true">
    <svg viewBox="0 0 300 240" preserveAspectRatio="xMidYMid meet">
      <defs>
        <linearGradient id="limb" x1="0" y1="0" x2="1" y2="0.7">
          <stop offset="0" stop-color="#2a5f93" /><stop offset="0.52" stop-color="#143050" />
          <stop offset="0.62" stop-color="#0a1726" /><stop offset="1" stop-color="#050b14" />
        </linearGradient>
      </defs>
      <clipPath id="globe"><circle cx="150" cy="120" r="70" /></clipPath>
      <circle class="atmo" cx="150" cy="120" r="74" />
      <circle class="planet" cx="150" cy="120" r="70" fill="url(#limb)" />
      <g clip-path="url(#globe)" class="grat">
        <ellipse cx="150" cy="120" rx="70" ry="22" /><ellipse cx="150" cy="120" rx="70" ry="46" />
        <ellipse cx="150" cy="120" rx="22" ry="70" /><ellipse cx="150" cy="120" rx="46" ry="70" />
        <line x1="80" y1="120" x2="220" y2="120" /><line x1="150" y1="50" x2="150" y2="190" />
      </g>
      <path class="limb" d="M150 50 A70 70 0 0 0 95 155" />
      <ellipse class="orbit" cx="150" cy="120" rx="96" ry="58" />
      <path class="track" d="M54 120 A96 58 0 0 1 246 120" />
      <g transform="translate({ox(v.orbitFrac)} {oy(v.orbitFrac)})">
        <path class="ship" d="M0 -6 L5 6 L0 2 L-5 6 Z" />
      </g>
    </svg>
    <span class="caption">302 KM CIRCULAR &nbsp; GROUND TRACK LIVE</span>
  </div>

  <!-- Identifier, top-left. No badge, no separators. -->
  <header class="ident">
    <h2>ORBITER 01</h2>
    <div class="sub"><span>LOW EARTH ORBIT</span><span>INCL {v.incl.toFixed(1)}°</span><span>T+00:14:22</span></div>
  </header>

  <!-- Left rail: primary flight instruments. -->
  <aside class="panel left">
    <div class="h"><i></i>FLIGHT</div>
    <div class="big">
      <div class="r"><span class="k">ALTITUDE</span><span class="v"><b>{v.altitude.toLocaleString('en-GB')}</b><small>km</small></span></div>
      <div class="r"><span class="k">VELOCITY</span><span class="v"><b>{v.velocity.toLocaleString('en-GB')}</b><small>m/s</small></span></div>
      <div class="r"><span class="k">PERIOD</span><span class="v"><b>{v.period.toFixed(1)}</b><small>min</small></span></div>
    </div>
    <div class="bars">
      <SegBar label="Propellant" value={v.propellant * 100} max={100} unit="%" />
      <SegBar label="Delta-v budget" value={v.deltaV * 100} max={100} unit="%" tone="orange" status={v.deltaV < 0.25 ? 'warning' : 'normal'} />
      <SegBar label="Main bus power" value={v.power * 100} max={100} unit="%" tone="bluish-green" />
    </div>
    <div class="pair">
      <div class="r sm"><span class="k">APOAPSIS</span><span class="v"><b>{v.apoapsis}</b><small>km</small></span></div>
      <div class="r sm"><span class="k">PERIAPSIS</span><span class="v"><b>{v.periapsis}</b><small>km</small></span></div>
    </div>
  </aside>

  <!-- Right rail: systems and trends. -->
  <aside class="panel right">
    <div class="h"><i></i>SYSTEMS</div>
    <DotRow label="Subsystem health" dots={systems} />
    <div class="trends">
      <Sparkline label="Hull temperature" values={hullTrend} unit="°C" digits={1} width={220} fill />
      <Sparkline label="Power draw" values={powerTrend} unit="kW" digits={2} width={220} status="good" />
    </div>
  </aside>

  <!-- Bottom band: secondary readouts, open (not boxed). -->
  <div class="band">
    <div class="r sm"><span class="k">PITCH</span><span class="v"><b>{v.pitch.toFixed(1)}</b><small>°</small></span></div>
    <div class="r sm"><span class="k">YAW</span><span class="v"><b>{v.yaw.toFixed(1)}</b><small>°</small></span></div>
    <div class="r sm"><span class="k">G-FORCE</span><span class="v"><b>{v.gForce.toFixed(1)}</b><small>g</small></span></div>
    <div class="r sm"><span class="k">HULL TEMP</span><span class="v"><b>{v.hullTemp}</b><small>°C</small></span></div>
    <div class="r sm"><span class="k">CABIN O2</span><span class="v"><b>{v.oxygen}</b><small>%</small></span></div>
  </div>

  <!-- Attitude dial, bottom-right. -->
  <div class="attitude">
    <Dial label="Attitude" value={v.orbitFrac * 360} min={0} max={360} unit="°" digits={0} size={128} sweep />
  </div>
</div>

<style>
  .hud {
    pointer-events: auto; position: absolute; inset: 0; color: var(--text-primary);
    font-variant-numeric: tabular-nums;
  }
  .brackets { position: absolute; inset: 0; width: 100%; height: 100%; }
  .brackets path { fill: none; stroke: color-mix(in srgb, var(--accent-sky-blue) 60%, transparent); stroke-width: 0.4; vector-effect: non-scaling-stroke; }

  .stage { position: absolute; inset: 7% 25% 15% 25%; display: grid; place-items: center; }
  .stage svg { width: 100%; height: 100%; }
  .atmo { fill: none; stroke: color-mix(in srgb, var(--accent-sky-blue) 40%, transparent); stroke-width: 1; }
  .grat ellipse, .grat line { fill: none; stroke: rgba(130, 170, 210, 0.16); stroke-width: 0.6; }
  .limb { fill: none; stroke: color-mix(in srgb, var(--accent-sky-blue) 55%, transparent); stroke-width: 1.4; }
  .orbit { fill: none; stroke: rgba(170, 190, 215, 0.3); stroke-width: 1; }
  .track { fill: none; stroke: color-mix(in srgb, var(--accent-sky-blue) 65%, transparent); stroke-width: 1.4; stroke-dasharray: 3 4; }
  .ship { fill: var(--accent-orange); stroke: #05070b; stroke-width: 0.6; }
  .caption { position: absolute; inset-block-end: -4px; font-size: 10px; letter-spacing: 0.14em; color: var(--text-secondary); }

  .ident { position: absolute; inset-block-start: 4px; inset-inline-start: 6px; }
  .ident h2 { margin: 0; font-size: 22px; font-weight: 500; letter-spacing: 0.06em; }
  .ident .sub { display: flex; gap: 18px; margin-block-start: 3px; font-size: 11px; letter-spacing: 0.1em; color: var(--text-secondary); }

  /* Chamfered engine panels: solid fill, one-pixel edge, clipped corners. */
  .panel {
    position: absolute; background: rgba(7, 12, 21, 0.9); padding: 12px 14px;
    clip-path: polygon(0 0, calc(100% - 14px) 0, 100% 14px, 100% 100%, 14px 100%, 0 calc(100% - 14px));
    outline: 1px solid rgba(120, 150, 190, 0.22); outline-offset: -1px;
  }
  .panel.left { inset-block-start: 58px; inset-inline-start: 6px; inline-size: 232px; display: grid; gap: 12px; }
  .panel.right { inset-block-start: 58px; inset-inline-end: 6px; inline-size: 252px; display: grid; gap: 12px; }
  .h { display: flex; align-items: center; gap: 8px; font-size: 11px; font-weight: 600; letter-spacing: 0.16em; color: var(--text-secondary); }
  .h i { inline-size: 16px; block-size: 2px; background: var(--accent-sky-blue); }

  .big { display: grid; gap: 7px; }
  .r { display: grid; gap: 1px; }
  .r .k { font-size: 10px; letter-spacing: 0.12em; color: var(--text-secondary); }
  .r .v { display: flex; align-items: baseline; gap: 4px; }
  .r b { font-size: 29px; font-weight: 300; line-height: 1; }
  .r small { font-size: 12px; color: var(--text-secondary); }
  .r.sm b { font-size: 19px; }
  .pair { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  .bars { display: grid; gap: 9px; }
  .trends { display: grid; gap: 10px; }

  .band {
    position: absolute; inset-block-end: 10px; inset-inline-start: 6px;
    display: flex; gap: 26px; padding: 8px 2px; border-block-start: 1px solid rgba(120, 150, 190, 0.22);
  }
  .attitude { position: absolute; inset-block-end: 8px; inset-inline-end: 10px; }
</style>
