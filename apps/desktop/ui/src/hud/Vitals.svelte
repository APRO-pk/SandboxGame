<!--
  Vitals / mission-control dashboard (docs/art/HEAVY_HUD_PLAN.md, reference B:
  the "Planet Earth Control Deck" infographic). It is pure composition of the
  heavy-HUD kit over the grid backdrop — Frame + Readout + SegBar + DotRow +
  Dial + Sparkline, plus a small orbit disc and moon phase. The same component
  serves a vessel's vitals in flight, a selected planet in Worlds, and a crew
  tile on the teacher dashboard; here it is filled with a sample vessel in orbit.

  Every number here is a stand-in for a real sim reading. Nothing animates on a
  timer that the simulation does not drive, except idle instrument shimmer, which
  base.css suppresses under prefers-reduced-motion.
-->
<script lang="ts">
  import Frame from '../vehicles/Frame.svelte';
  import Readout from '../vehicles/Readout.svelte';
  import SegBar from './SegBar.svelte';
  import DotRow from './DotRow.svelte';
  import Dial from './Dial.svelte';
  import Sparkline from './Sparkline.svelte';
  import type { Dot } from './DotRow.svelte';

  // Sample vessel state. In the app these come from the vehicle/world bridge.
  const v = {
    title: 'Vessel · low orbit',
    orbitFrac: 0.62, // where it is around the orbit, 0..1
    moonPhase: 0.35, // 0 new … 0.5 full … 1 new
    hullTemp: 6,
    humidity: 88,
    wind: 5,
    dayLength: 8.53,
    axialTilt: 23.4,
    gravity: 9.81,
    oxygen: 21,
    nitrogen: 78,
    altitude: 302,
    speed: 7726,
    distanceMoon: 363,
    crew: 6,
    core: 6000,
  };

  const bays: Dot[] = [
    { label: 'Bay 1 power', status: 'good' }, { label: 'Bay 2 power', status: 'good' },
    { label: 'Bay 3 power', status: 'warning' }, { label: 'Bay 4 power', status: 'good' },
    { label: 'Avionics A', status: 'good' }, { label: 'Avionics B', status: 'good' },
    { label: 'Thermal loop', status: 'good' }, { label: 'Reaction wheel', status: 'critical' },
    { label: 'Comms up', status: 'good' }, { label: 'Comms down', status: 'off' },
  ];
  const sats: Dot[] = [
    { label: 'Civil / commercial', status: 'good' }, { label: 'Government', status: 'good' }, { label: 'Military', status: 'warning' },
  ];

  // Two "sine strip" sparklines, as on the control deck.
  const sine = (phase: number, n = 48) => Array.from({ length: n }, (_, i) => Math.sin((i / n) * Math.PI * 4 + phase));
  const temps = [5.9, 6.0, 6.1, 6.0, 5.8, 5.7, 5.9, 6.2, 6.4, 6.3, 6.1, 6.0];

  // Orbit disc geometry (an ellipse with a marker at orbitFrac).
  const ox = (f: number) => 50 + 38 * Math.cos(f * 2 * Math.PI);
  const oy = (f: number) => 34 + 22 * Math.sin(f * 2 * Math.PI);
</script>

<section class="vitals" aria-label="Vessel vitals">
  <header><span class="tag">MISSION CONTROL</span><h2>{v.title}</h2><span class="coord">47.6097°N 122.3331°W · T+00:14:22</span></header>

  <div class="grid">
    <Frame label="Ship vitals">
      <div class="reads">
        <Readout label="Hull temp" value={String(v.hullTemp)} unit="°C" />
        <Readout label="Day length" value={v.dayLength.toFixed(2)} unit="hrs" />
        <Readout label="Crew" value={String(v.crew)} unit="" />
        <Readout label="Core temp" value={v.core.toLocaleString('en-GB')} unit="°C" status="warning" note="Nominal" />
      </div>
      <div class="bars">
        <SegBar label="Humidity" value={v.humidity} max={100} unit="%" />
        <SegBar label="Wind speed" value={v.wind} max={40} unit="km/h" tone="bluish-green" />
      </div>
    </Frame>

    <Frame label="Atmosphere & spin">
      <div class="bars">
        <SegBar label="Atmospheric oxygen" value={v.oxygen} max={100} unit="%" tone="sky-blue" />
        <SegBar label="Atmospheric nitrogen" value={v.nitrogen} max={100} unit="%" tone="bluish-green" />
        <SegBar label="Axial tilt" value={v.axialTilt} max={45} unit="°" digits={1} tone="orange" />
        <SegBar label="Surface gravity" value={v.gravity} max={12} unit="m/s²" digits={2} tone="reddish-purple" />
      </div>
    </Frame>

    <Frame label="Current position">
      <div class="pos">
        <Dial label="Orbit phase" value={v.orbitFrac * 100} max={100} unit="%" sweep />
        <svg class="orbit" viewBox="0 0 100 70" role="img" aria-label="Current orbital position">
          <ellipse cx="50" cy="34" rx="38" ry="22" />
          <circle class="sun" cx="50" cy="34" r="7" />
          <circle class="body" cx={ox(v.orbitFrac)} cy={oy(v.orbitFrac)} r="3.4" />
        </svg>
      </div>
      <div class="reads">
        <Readout label="Altitude" value={v.altitude.toLocaleString('en-GB')} unit="km" />
        <Readout label="Orbit velocity" value={v.speed.toLocaleString('en-GB')} unit="m/s" />
      </div>
    </Frame>

    <Frame label="Satellites · one moon">
      <div class="moonrow">
        <svg class="moon" viewBox="0 0 48 48" role="img" aria-label="Moon phase {Math.round(v.moonPhase * 100)} percent">
          <circle class="disc dark" cx="24" cy="24" r="20" />
          <clipPath id="lit"><rect x={v.moonPhase < 0.5 ? 24 : 4} y="4" width="20" height="40" /></clipPath>
          <circle class="disc" cx="24" cy="24" r="20" clip-path="url(#lit)" />
          <ellipse class="disc" cx="24" cy="24" rx={Math.abs(0.5 - v.moonPhase) * 40} ry="20" />
        </svg>
        <div class="reads">
          <Readout label="Distance" value={String(v.distanceMoon)} unit="k km" />
          <Readout label="Gravity" value="1.62" unit="m/s²" />
        </div>
      </div>
      <DotRow label="Manmade · by purpose" dots={sats} />
    </Frame>

    <Frame label="Systems">
      <DotRow label="Subsystem status" dots={bays} />
      <div class="strips">
        <Sparkline label="Hull temp trend" values={temps} unit="°C" digits={1} fill />
        <Sparkline label="Signal A" values={sine(0)} />
        <Sparkline label="Signal B" values={sine(1.3)} status="good" />
      </div>
    </Frame>
  </div>
</section>

<style>
  .vitals { pointer-events: auto; color: var(--text-primary); display: grid; gap: 14px; padding: 4px; }
  header { display: flex; align-items: baseline; gap: 14px; }
  .tag { font-size: 11px; letter-spacing: 0.18em; color: var(--accent-sky-blue); border: 1px solid color-mix(in srgb, var(--accent-sky-blue) 50%, transparent); padding: 2px 8px; border-radius: 2px; }
  header h2 { margin: 0; font-size: 18px; font-weight: 400; letter-spacing: 0.02em; }
  .coord { margin-inline-start: auto; font-size: 12px; font-variant-numeric: tabular-nums; color: var(--text-secondary); }
  .grid { display: grid; grid-template-columns: repeat(3, minmax(220px, 1fr)); gap: 14px; align-items: start; }
  .reads { display: flex; flex-wrap: wrap; gap: 12px 18px; margin-block-end: 10px; }
  .bars { display: grid; gap: 10px; }
  .pos { display: grid; grid-template-columns: auto 1fr; gap: 10px; align-items: center; margin-block-end: 10px; }
  .orbit { inline-size: 100%; max-inline-size: 180px; }
  .orbit ellipse { fill: none; stroke: rgba(255, 255, 255, 0.22); stroke-width: 0.8; }
  .orbit .sun { fill: var(--accent-orange); filter: drop-shadow(0 0 4px color-mix(in srgb, var(--accent-orange) 70%, transparent)); }
  .orbit .body { fill: var(--accent-sky-blue); filter: drop-shadow(0 0 3px color-mix(in srgb, var(--accent-sky-blue) 70%, transparent)); }
  .moonrow { display: grid; grid-template-columns: auto 1fr; gap: 12px; align-items: center; margin-block-end: 10px; }
  .moon { inline-size: 56px; }
  .moon .disc { fill: var(--text-secondary); }
  .moon .disc.dark { fill: #0b1422; }
  .strips { display: grid; gap: 8px; margin-block-start: 10px; }
  @media (max-width: 900px) { .grid { grid-template-columns: 1fr; } }
</style>
