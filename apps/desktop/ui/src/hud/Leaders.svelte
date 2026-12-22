<!--
  Leader-line annotation layer (heavy-HUD kit). Labels that call out parts of the
  3D subject with a thin line to a node on the model — the motif in nearly every
  reference (the campus energy tags, the rover readouts, the blueprint callouts).
  Coordinates are percentages of the layer, so labels track the model across any
  render size. Flat and crisp: a one-pixel line, a small node, a short underline.
-->
<script lang="ts">
  type Status = 'normal' | 'good' | 'warning' | 'critical';
  export type Leader = {
    /** Node on the model, in % of the layer. */
    ax: number; ay: number;
    /** Label position, in % of the layer. */
    lx: number; ly: number;
    title: string; value?: string; unit?: string; status?: Status;
    align?: 'start' | 'end';
  };
  let { items }: { items: Leader[] } = $props();
  const colour = (s: Status = 'normal') => (s === 'normal' ? 'var(--accent-sky-blue)' : `var(--status-${s})`);
</script>

<div class="leaders" aria-hidden="true">
  <svg viewBox="0 0 1000 1000" preserveAspectRatio="none">
    {#each items as d, i (i)}
      <line x1={d.ax * 10} y1={d.ay * 10} x2={d.lx * 10} y2={d.ly * 10} stroke={colour(d.status)} />
      <circle cx={d.ax * 10} cy={d.ay * 10} r="5" fill={colour(d.status)} />
      <circle cx={d.ax * 10} cy={d.ay * 10} r="12" fill="none" stroke={colour(d.status)} class="ring" />
    {/each}
  </svg>
  {#each items as d, i (i)}
    <div class="lab" style:left="{d.lx}%" style:top="{d.ly}%" style:--c={colour(d.status)} data-align={d.align ?? 'start'}>
      <span class="t">{d.title}</span>
      {#if d.value}<span class="v">{d.value}{#if d.unit}<small>{d.unit}</small>{/if}</span>{/if}
    </div>
  {/each}
</div>

<style>
  .leaders { position: absolute; inset: 0; pointer-events: none; }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; }
  svg line { stroke-width: 1; vector-effect: non-scaling-stroke; opacity: 0.85; }
  svg .ring { stroke-width: 1; vector-effect: non-scaling-stroke; opacity: 0.4; }
  .lab {
    position: absolute; display: grid; gap: 1px; transform: translateY(-50%);
    padding-inline: 2px; white-space: nowrap; text-shadow: 0 1px 3px #05070b, 0 0 3px #05070b;
  }
  .lab[data-align='end'] { transform: translate(-100%, -50%); text-align: end; }
  .t { font-size: 11px; letter-spacing: 0.08em; color: var(--text-secondary); text-transform: uppercase; }
  .v { font-size: 16px; font-weight: 300; font-variant-numeric: tabular-nums; color: var(--text-primary); }
  .v small { font-size: 10px; margin-inline-start: 2px; color: var(--text-secondary); }
</style>
