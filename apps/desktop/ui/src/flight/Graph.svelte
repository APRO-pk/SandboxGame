<!--
  One recorded quantity against flight time, with the scrubber's moment
  marked. Plain SVG; the line uses the accent colour and the marker the
  text colour, so it reads on any glass.
-->
<script lang="ts">
  let {
    points,
    label,
    unit = '',
    at = null,
  }: {
    points: [number, number][];
    label: string;
    unit?: string;
    /** Seconds to mark, or null. */
    at?: number | null;
  } = $props();

  const W = 320;
  const H = 96;
  const PAD = 4;

  const box = $derived.by(() => {
    if (points.length < 2) return null;
    let t0 = points[0][0];
    let t1 = points[points.length - 1][0];
    let lo = Infinity;
    let hi = -Infinity;
    for (const [, v] of points) {
      lo = Math.min(lo, v);
      hi = Math.max(hi, v);
    }
    if (hi - lo < 1e-9) hi = lo + 1;
    if (t1 - t0 < 1e-9) t1 = t0 + 1;
    return { t0, t1, lo, hi };
  });

  const x = (t: number) => (box ? PAD + ((t - box.t0) / (box.t1 - box.t0)) * (W - 2 * PAD) : 0);
  const y = (v: number) => (box ? H - PAD - ((v - box.lo) / (box.hi - box.lo)) * (H - 2 * PAD) : 0);
  const path = $derived(points.map(([t, v], i) => `${i ? 'L' : 'M'}${x(t).toFixed(1)},${y(v).toFixed(1)}`).join(''));
  const fmt = (v: number) => (Math.abs(v) >= 100 ? v.toFixed(0) : v.toFixed(2));

</script>

<figure class="graph">
  <figcaption>
    <span>{label}</span>
    {#if box}<span class="range">{fmt(box.lo)} to {fmt(box.hi)} {unit}</span>{/if}
  </figcaption>
  {#if box}
    <svg viewBox="0 0 {W} {H}" role="img" aria-label="{label} over time">
      <path d={path} fill="none" stroke="var(--accent-sky-blue)" stroke-width="1.5" />
      {#if at !== null}
        <line x1={x(at)} x2={x(at)} y1="0" y2={H} stroke="var(--text-primary)" stroke-width="1" />
      {/if}
    </svg>
  {:else}
    <p class="empty">Nothing recorded yet.</p>
  {/if}
</figure>

<style>
  .graph {
    margin: 0;
  }
  figcaption {
    display: flex;
    justify-content: space-between;
    font-size: 12px;
    color: var(--text-secondary);
  }
  svg {
    display: block;
    inline-size: 100%;
    block-size: 96px;
      }
  .empty {
    margin: 4px 0;
    font-size: 12px;
    color: var(--text-secondary);
  }
</style>
