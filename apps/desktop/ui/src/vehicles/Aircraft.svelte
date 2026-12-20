<!--
  Aircraft: attitude with a pitch ladder, speed and height tapes, the angle
  of attack against the stall, and the four forces.
-->
<script lang="ts">
  import Frame from './Frame.svelte';
  import Readout from './Readout.svelte';
  import type { VehicleSummary } from '../world/bridge';
  import { num } from './fmt';

  let { v }: { v: VehicleSummary } = $props();
  const a = $derived(v.air!);
  const W = 420, H = 300, cx = W / 2, cy = H / 2, PX = 4; // pixels per degree of pitch
  const horizon = $derived(cy + a.pitch_deg * PX);
  const rungs = [-20, -15, -10, -5, 5, 10, 15, 20];
  const tape = (value: number, step: number, unitPx: number) => {
    const base = Math.floor(value / step) * step;
    return Array.from({ length: 9 }, (_, i) => base + (i - 4) * step).map((n) => ({ n, y: cy - (n - value) * unitPx }));
  };
  const speedTape = $derived(tape(a.speed_m_s, 10, 4));
  const altStep = $derived(a.altitude_m > 3000 ? 500 : 100);
  const altTape = $derived(tape(a.altitude_m, altStep, 40 / altStep));
  const maxF = $derived(Math.max(a.weight_n, a.lift_n, a.thrust_n, a.drag_n, 1));
  const forces = $derived([
    ['Lift', a.lift_n], ['Weight', a.weight_n], ['Thrust', a.thrust_n], ['Drag', a.drag_n],
  ] as [string, number][]);
  const aoaPct = $derived(Math.max(0, Math.min(1, a.alpha_deg / a.stall_alpha_deg)));
</script>

<div class="air">
  <Frame label="Attitude">
    <svg viewBox="0 0 {W} {H}" role="img" aria-label="Attitude: pitch {num(a.pitch_deg, 0)} degrees">
      <defs><clipPath id="adi"><rect x="60" y="20" width={W - 120} height={H - 40} /></clipPath></defs>
      <g clip-path="url(#adi)">
        <rect class="sky" x="0" y={horizon - 600} width={W} height="600" />
        <rect class="ground" x="0" y={horizon} width={W} height="600" />
        <line class="hz" x1="0" x2={W} y1={horizon} y2={horizon} />
        {#each rungs as r (r)}
          <line class="rung" x1={cx - (r % 10 ? 18 : 34)} x2={cx + (r % 10 ? 18 : 34)} y1={horizon - r * PX} y2={horizon - r * PX} />
          {#if r % 10 === 0}<text class="rl" x={cx + 40} y={horizon - r * PX + 4}>{r}</text>{/if}
        {/each}
      </g>
      <path class="plane" d="M{cx - 50},{cy} L{cx - 14},{cy} L{cx},{cy + 10} L{cx + 14},{cy} L{cx + 50},{cy}" />
      <!-- speed tape (left) and height tape (right) -->
      <g class="tape">
        <rect x="4" y="20" width="52" height={H - 40} />
        {#each speedTape as s (s.n)}{#if s.y > 24 && s.y < H - 24 && s.n >= 0}<text x="50" y={s.y + 4} text-anchor="end">{s.n}</text>{/if}{/each}
        <rect class="box" x="2" y={cy - 12} width="56" height="24" /><text class="now" x="52" y={cy + 5} text-anchor="end">{num(a.speed_m_s, 0)}</text>
        <rect x={W - 56} y="20" width="52" height={H - 40} />
        {#each altTape as s (s.n)}{#if s.y > 24 && s.y < H - 24 && s.n >= 0}<text x={W - 8} y={s.y + 4} text-anchor="end">{s.n}</text>{/if}{/each}
        <rect class="box" x={W - 58} y={cy - 12} width="56" height="24" /><text class="now" x={W - 6} y={cy + 5} text-anchor="end">{num(a.altitude_m, 0)}</text>
      </g>
      <text class="lbl" x="6" y="14">SPEED m/s</text>
      <text class="lbl" x={W - 6} y="14" text-anchor="end">HEIGHT m</text>
    </svg>
  </Frame>
  <div class="side">
    <Frame label="Wing">
      <div class="readouts">
        <Readout label="Climb" value={num(a.vertical_speed_m_s, 1)} unit="m/s" />
        <Readout label="Stall speed" value={num(a.stall_speed_m_s, 0)} unit="m/s" status={a.speed_m_s < a.stall_speed_m_s * 1.1 && !a.on_ground ? 'warning' : 'normal'} note={a.speed_m_s < a.stall_speed_m_s * 1.1 && !a.on_ground ? 'Too slow' : ''} />
        <Readout label="Fuel" value={num(a.fuel_kg, 0)} unit="kg" />
      </div>
      <p class="aoa-l">Angle of attack {num(a.alpha_deg, 1)}° of {num(a.stall_alpha_deg, 1)}° stall{#if a.stalled} · <strong class="bad">STALLED</strong>{:else if a.stall_warning} · <strong class="warn">Stall warning</strong>{/if}</p>
      <div class="aoa" role="meter" aria-label="Angle of attack" aria-valuenow={a.alpha_deg} aria-valuemax={a.stall_alpha_deg}><span style="width:{aoaPct * 100}%" class={{ warn: a.stall_warning }}></span></div>
    </Frame>
    <Frame label="Forces">
      {#each forces as [name, f] (name)}
        <div class="force"><span>{name}</span><div class="bar"><span style="width:{(100 * f) / maxF}%"></span></div><span class="n">{num(f / 1000, 1)} kN</span></div>
      {/each}
      <p class="why">Level flight: lift equals weight and thrust equals drag.</p>
    </Frame>
  </div>
</div>

<style>
  .air { display: grid; grid-template-columns: minmax(340px, 480px) 1fr; gap: 16px; align-items: start; }
  .side { display: grid; gap: 16px; }
  svg { width: 100%; }
  .sky { fill: #1d4f7a; }
  .ground { fill: #5a3d22; }
  .hz { stroke: #fff; stroke-width: 1.5; }
  .rung { stroke: rgba(255, 255, 255, 0.85); }
  .rl { fill: #fff; font-size: 11px; }
  .plane { fill: none; stroke: var(--accent-yellow); stroke-width: 3; }
  .tape rect { fill: rgba(8, 16, 28, 0.7); stroke: rgba(255, 255, 255, 0.2); }
  .tape text { fill: var(--text-secondary); font-size: 11px; }
  .tape .box { fill: #05070b; stroke: var(--accent-sky-blue); }
  .tape .now { fill: #fff; font-size: 14px; }
  .lbl { fill: var(--text-secondary); font-size: 10px; letter-spacing: 0.08em; }
  .readouts { display: flex; flex-wrap: wrap; gap: 12px 20px; }
  .aoa-l { font-size: 13px; margin: 10px 0 4px; }
  .aoa { height: 8px; background: rgba(255, 255, 255, 0.08); }
  .aoa span { display: block; height: 100%; background: var(--status-good); }
  .aoa span.warn { background: var(--status-warning); }
  .bad { color: var(--status-critical); }
  .warn { color: var(--status-warning); }
  .force { display: grid; grid-template-columns: 60px 1fr 64px; gap: 8px; align-items: center; font-size: 13px; margin: 4px 0; }
  .bar { height: 6px; background: rgba(255, 255, 255, 0.08); }
  .bar span { display: block; height: 100%; background: var(--accent-sky-blue); }
  .n { text-align: right; font-variant-numeric: tabular-nums; }
  .why { color: var(--text-secondary); font-size: 13px; }
</style>
