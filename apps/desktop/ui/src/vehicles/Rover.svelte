<!--
  Rover: the hill in profile with the rover on it, the slope against the
  angle where it tips or slips, the battery and the speed.
-->
<script lang="ts">
  import Frame from './Frame.svelte';
  import Readout from './Readout.svelte';
  import type { VehicleSummary } from '../world/bridge';
  import { num, lerp } from './fmt';

  let { v }: { v: VehicleSummary } = $props();
  const r = $derived(v.rover!);
  const W = 620, H = 240;
  const top = $derived(Math.max(10, ...v.profile.map((p) => p[1])));
  const px = (x: number) => lerp(x, 0, r.length_m, 20, W - 20);
  const py = (h: number) => lerp(h, 0, top * 1.3, H - 30, 20);
  const ground = $derived(v.profile.map((p, i) => `${i ? 'L' : 'M'}${px(p[0]).toFixed(1)},${py(p[1]).toFixed(1)}`).join('') + `L${W - 20},${H}L20,${H}Z`);
  // Screen tilt of the rover: the slope as drawn (the axes are not to scale).
  const drawn = $derived((Math.atan(Math.tan((r.slope_deg * Math.PI) / 180) * ((py(0) - py(1)) / (px(1) - px(0)))) * 180) / Math.PI);
  const grip = $derived((Math.atan(r.friction) * 180) / Math.PI);
  const limit = $derived(Math.min(r.tip_slope_deg, grip));
</script>

<div class="rover">
  <Frame label="Course · {r.world}, {r.surface}">
    <svg viewBox="0 0 {W} {H}" role="img" aria-label="The rover on the hill">
      <path class="ground" d={ground} />
      <g transform="translate({px(r.x_m)},{py(r.height_m)}) rotate({-drawn})">
        <rect class="body" x="-16" y="-18" width="32" height="10" />
        <circle class="wheel" cx="-11" cy="-4" r="4" /><circle class="wheel" cx="0" cy="-4" r="4" /><circle class="wheel" cx="11" cy="-4" r="4" />
      </g>
      <text class="lbl" x="20" y={H - 8}>0 m</text>
      <text class="lbl" x={W - 20} y={H - 8} text-anchor="end">{num(r.length_m, 0)} m · heights stretched to show the hill</text>
    </svg>
  </Frame>
  <Frame label="Rover">
    <div class="readouts">
      <Readout label="Slope" value={num(r.slope_deg, 0)} unit="°" status={r.slope_deg > limit ? 'critical' : r.slope_deg > limit * 0.8 ? 'warning' : 'normal'} note={r.slope_deg > limit ? 'Beyond its limit' : ''} />
      <Readout label="Tips over at" value={num(r.tip_slope_deg, 0)} unit="°" />
      <Readout label="Grip lost at" value={num(grip, 0)} unit="°" note={r.slipping ? 'Slipping now' : ''} status={r.slipping ? 'warning' : 'normal'} />
      <Readout label="Speed" value={num(r.speed_m_s, 2)} unit="m/s" />
      <Readout label="Battery" value={num(r.battery_pct, 0)} unit="%" status={r.battery_pct < 15 ? 'warning' : 'normal'} />
      <Readout label="Gravity" value={num(r.gravity_m_s2, 2)} unit="m/s²" />
    </div>
    <p class="why">Grip and the pull down the hill both scale with gravity, so the steepest hill it can climb is the same on the Moon as on Earth. What changes is how hard the motors must work.</p>
  </Frame>
</div>

<style>
  .rover { display: grid; grid-template-columns: minmax(380px, 680px) 1fr; gap: 16px; align-items: start; }
  svg { width: 100%; }
  .ground { fill: rgba(150, 140, 125, 0.35); stroke: rgba(230, 220, 200, 0.8); stroke-width: 1.5; }
  .body { fill: var(--accent-orange); }
  .wheel { fill: #0b0f16; stroke: #ddd; }
  .lbl { fill: var(--text-secondary); font-size: 11px; }
  .readouts { display: grid; grid-template-columns: 1fr 1fr; gap: 12px 20px; }
  .why { color: var(--text-secondary); font-size: 13px; max-width: 40ch; }
</style>
