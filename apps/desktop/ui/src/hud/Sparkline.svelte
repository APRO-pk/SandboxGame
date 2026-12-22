<!--
  A tiny line chart (heavy-HUD kit). The sparkline under a reading from boards 1,
  5 and 9, and the sine-wave strips on the control deck. The latest value is
  stated and dotted, so it reads without parsing the curve.
-->
<script lang="ts">
  type Status = 'normal' | 'good' | 'warning' | 'critical';
  let {
    label,
    values,
    unit = '',
    digits = 0,
    width = 160,
    height = 38,
    status = 'normal',
    fill = false,
  }: {
    label: string;
    values: number[];
    unit?: string;
    digits?: number;
    width?: number;
    height?: number;
    status?: Status;
    /** Shade under the line. */
    fill?: boolean;
  } = $props();

  const W = 100, H = 24, pad = 2;
  const clean = $derived(values.filter((v) => Number.isFinite(v)));
  const lo = $derived(clean.length ? Math.min(...clean) : 0);
  const hi = $derived(clean.length ? Math.max(...clean) : 1);
  const x = (i: number) => (values.length < 2 ? 0 : pad + (i * (W - 2 * pad)) / (values.length - 1));
  const y = (v: number) => (hi <= lo ? H / 2 : H - pad - ((v - lo) / (hi - lo)) * (H - 2 * pad));
  const line = $derived(values.map((v, i) => `${i ? 'L' : 'M'} ${x(i).toFixed(1)} ${y(v).toFixed(1)}`).join(' '));
  const area = $derived(`${line} L ${x(values.length - 1).toFixed(1)} ${H} L ${x(0).toFixed(1)} ${H} Z`);
  const last = $derived(clean.length ? clean[clean.length - 1] : null);
  const stroke = $derived(status === 'normal' ? 'var(--accent-sky-blue)' : `var(--status-${status})`);
  const text = $derived(last === null ? '—' : (last + 0).toLocaleString('en-GB', { minimumFractionDigits: digits, maximumFractionDigits: digits }).replace(/^-0$/, '0'));
</script>

<div class="spark" style:inline-size="{width}px" style:--stroke={stroke}>
  <div class="head"><span class="label">{label}</span><span class="now"><bdi dir="ltr">{text}{#if unit && last !== null}<small>{unit}</small>{/if}</bdi></span></div>
  <svg viewBox="0 0 {W} {H}" style:block-size="{height}px" preserveAspectRatio="none" role="img" aria-label="{label}: latest {text} {unit}">
    {#if fill}<path class="area" d={area} />{/if}
    <path class="curve" d={line} />
    {#if values.length}<circle class="tip" cx={x(values.length - 1)} cy={y(values[values.length - 1])} r="1.8" vector-effect="non-scaling-stroke" />{/if}
  </svg>
</div>

<style>
  .spark { display: grid; gap: 2px; }
  .head { display: flex; justify-content: space-between; align-items: baseline; gap: 8px; }
  .label { font-size: 11px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-secondary); }
  .now { font-size: 13px; font-variant-numeric: tabular-nums; color: var(--text-primary); }
  .now small { font-size: 10px; margin-inline-start: 2px; color: var(--text-secondary); }
  svg { inline-size: 100%; display: block; }
  .area { fill: color-mix(in srgb, var(--stroke) 18%, transparent); stroke: none; }
  .curve { fill: none; stroke: var(--stroke); stroke-width: 1.4; stroke-linejoin: round; vector-effect: non-scaling-stroke; }
  .tip { fill: var(--stroke); stroke: #05070b; stroke-width: 0.6; }
</style>
