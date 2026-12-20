<!--
  Docking: the chaser's path toward the target's port, seen from the side
  (along the orbit, and up), with the speed limits for a soft capture.
-->
<script lang="ts">
  import Frame from './Frame.svelte';
  import Readout from './Readout.svelte';
  import type { VehicleSummary } from '../world/bridge';
  import { num, lerp } from './fmt';

  let { v }: { v: VehicleSummary } = $props();
  const d = $derived(v.dock!);
  const W = 520, H = 320;
  const span = $derived(Math.max(4, Math.min(600, d.distance_m * 1.4)));
  const px = (along: number) => lerp(along, -span, span * 0.2, 20, W - 20);
  const py = (up: number) => lerp(up, -span * 0.4, span * 0.4, H - 20, 20);
  const trail = $derived(v.trail.map((p, i) => `${i ? 'L' : 'M'}${px(p[0]).toFixed(1)},${py(p[1]).toFixed(1)}`).join(''));
  const closingOk = $derived(d.closing_m_s <= d.soft_closing_m_s);
  const lateralOk = $derived(d.lateral_m_s <= d.soft_lateral_m_s);
</script>

<div class="dock">
  <Frame label="Approach, side view">
    <svg viewBox="0 0 {W} {H}" role="img" aria-label="The chaser's path to the docking port">
      <line class="axis" x1="20" x2={W - 20} y1={py(0)} y2={py(0)} />
      <line class="cone" x1={px(0)} y1={py(0)} x2={px(-span)} y2={py(span * 0.18)} />
      <line class="cone" x1={px(0)} y1={py(0)} x2={px(-span)} y2={py(-span * 0.18)} />
      <rect class="target" x={px(0)} y={py(0) - 14} width="26" height="28" />
      <text class="lbl" x={px(0) + 30} y={py(0) + 4}>Target port</text>
      <path class="trail" d={trail} />
      <circle class="chaser" cx={px(d.pos[1])} cy={py(d.pos[0])} r="6" />
      <text class="lbl" x="22" y={H - 6}>Behind ← along the orbit · {num(span, 0)} m across</text>
      <text class="lbl" x="22" y="16">Up (away from Earth)</text>
    </svg>
  </Frame>
  <Frame label="Closing">
    <div class="readouts">
      <Readout label="Distance" value={num(d.distance_m, d.distance_m < 10 ? 2 : 0)} unit="m" />
      <Readout label="Closing speed" value={num(d.closing_m_s, 2)} unit="m/s" status={closingOk ? 'good' : 'warning'} note={closingOk ? `Soft (under ${d.soft_closing_m_s})` : `Too fast for capture (${d.soft_closing_m_s} max)`} />
      <Readout label="Sideways drift" value={num(d.lateral_m_s, 2)} unit="m/s" status={lateralOk ? 'good' : 'warning'} note={lateralOk ? 'Lined up' : 'Drifting off the line'} />
      <Readout label="Fuel used" value={num(d.spent_m_s, 2)} unit="m/s Δv" />
    </div>
    <p class="why">Thrust toward the target and you rise into a higher, slower orbit and fall behind: in orbit you steer by changing height.</p>
  </Frame>
</div>

<style>
  .dock { display: grid; grid-template-columns: minmax(360px, 560px) 1fr; gap: 16px; align-items: start; }
  svg { width: 100%; }
  .axis { stroke: rgba(255, 255, 255, 0.12); }
  .cone { stroke: var(--accent-sky-blue); stroke-dasharray: 5 5; opacity: 0.6; }
  .target { fill: none; stroke: var(--text-primary); stroke-width: 1.5; }
  .trail { fill: none; stroke: var(--accent-sky-blue); stroke-width: 1.5; opacity: 0.8; }
  .chaser { fill: var(--accent-orange); }
  .lbl { fill: var(--text-secondary); font-size: 11px; }
  .readouts { display: grid; gap: 12px; }
  .why { color: var(--text-secondary); font-size: 13px; max-width: 34ch; }
</style>
