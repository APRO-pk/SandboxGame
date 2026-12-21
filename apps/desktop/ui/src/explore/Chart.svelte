<!-- A small line chart. Every line is named at its right end, so colour is never the only key. -->
<script lang="ts">
  import { num } from './run';
  type Series = { label: string; points: [number, number][]; color?: string; dash?: boolean };
  let { series, xLabel, yLabel, width = 420, height = 170, yMin, yMax, xLog = false, yDigits = 0, xDigits = 0 }:
    { series: Series[]; xLabel: string; yLabel: string; width?: number; height?: number; yMin?: number; yMax?: number; xLog?: boolean; yDigits?: number; xDigits?: number } = $props();

  const L = 46, R = 92, T = 10, B = 30;
  const tx = (x: number) => (xLog ? Math.log10(Math.max(x, 1e-9)) : x);
  const all = $derived(series.flatMap((s) => s.points).filter((p) => Number.isFinite(p[0]) && Number.isFinite(p[1])));
  const x0 = $derived(Math.min(...all.map((p) => tx(p[0]))));
  const x1 = $derived(Math.max(...all.map((p) => tx(p[0]))));
  const y0 = $derived(yMin ?? Math.min(0, ...all.map((p) => p[1])));
  const y1 = $derived(yMax ?? (Math.max(...all.map((p) => p[1])) * 1.05 || 1));
  const X = (x: number) => L + ((tx(x) - x0) / (x1 - x0 || 1)) * (width - L - R);
  const Y = (y: number) => T + (1 - (Math.min(Math.max(y, y0), y1) - y0) / (y1 - y0 || 1)) * (height - T - B);
  const path = (pts: [number, number][]) => pts.filter((p) => Number.isFinite(p[1])).map((p, i) => `${i ? 'L' : 'M'}${X(p[0]).toFixed(1)},${Y(p[1]).toFixed(1)}`).join('');
  const xt = (v: number) => (xLog ? 10 ** v : v);
  // Line names at the right end, pushed apart so they never overlap.
  const labels = $derived.by(() => {
    const out = series.map((s, i) => {
      const last = s.points.filter((p) => Number.isFinite(p[1])).at(-1);
      return { i, x: last ? X(last[0]) + 6 : 0, y: last ? Y(last[1]) + 4 : -99, on: !!last };
    }).filter((l) => l.on).sort((a, b) => a.y - b.y);
    for (let k = 1; k < out.length; k++) if (out[k].y - out[k - 1].y < 13) out[k].y = out[k - 1].y + 13;
    return out;
  });
</script>

<svg {width} {height} role="img" aria-label={`${yLabel} against ${xLabel}`}>
  <line x1={L} y1={height - B} x2={width - R} y2={height - B} class="axis" />
  <line x1={L} y1={T} x2={L} y2={height - B} class="axis" />
  {#each [0, 0.5, 1] as f (f)}
    <text x={L - 6} y={Y(y0 + f * (y1 - y0)) + 4} text-anchor="end">{num(y0 + f * (y1 - y0), yDigits)}</text>
    <text x={L + f * (width - L - R)} y={height - B + 15} text-anchor="middle">{num(xt(x0 + f * (x1 - x0)), xDigits)}</text>
  {/each}
  <text x={L} y={height - 3} class="cap">{xLabel}</text>
  <text x={L + 4} y={T + 2} class="cap" dominant-baseline="hanging">{yLabel}</text>
  {#each series as s (s.label)}
    {@const c = s.color ?? 'var(--accent-sky-blue)'}
    <path d={path(s.points)} fill="none" stroke={c} stroke-width="1.8" stroke-dasharray={s.dash ? '5 4' : undefined} />
  {/each}
  {#each labels as l (l.i)}
    <text x={l.x} y={l.y} fill={series[l.i].color ?? 'var(--accent-sky-blue)'} class="lab">{series[l.i].label}</text>
  {/each}
</svg>

<style>
  svg { display: block; overflow: visible; }
  .axis { stroke: rgba(255, 255, 255, 0.35); }
  text { fill: var(--text-secondary); font-size: 11px; font-variant-numeric: tabular-nums; }
  .cap { font-size: 10px; letter-spacing: 0.06em; text-transform: uppercase; }
  .lab { font-size: 11px; font-weight: 600; }
</style>
