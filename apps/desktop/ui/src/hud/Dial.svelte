<!--
  A radial gauge (heavy-HUD kit). The camera dial and compass from boards 2 and
  11, and the orbit-clock disc from the control deck. Draws an arc filled to the
  value, a needle, a ticked ring and a sweep line; the value and unit sit in the
  centre. role=meter, so the reading is announced, not only drawn.
-->
<script lang="ts">
  type Status = 'normal' | 'good' | 'warning' | 'critical';
  let {
    label,
    value,
    min = 0,
    max = 100,
    unit = '',
    digits = 0,
    size = 110,
    status = 'normal',
    sweep = false,
  }: {
    label: string;
    value: number | null;
    min?: number;
    max?: number;
    unit?: string;
    digits?: number;
    size?: number;
    status?: Status;
    /** A slow radar sweep, for an idle/scanning instrument. */
    sweep?: boolean;
  } = $props();

  const R = 46, C = 50; // view units; the ring runs 270° from -225° to +45°
  const A0 = -225, A1 = 45;
  const ok = $derived(value !== null && Number.isFinite(value));
  const frac = $derived(!ok || max <= min ? 0 : Math.min(1, Math.max(0, (value! - min) / (max - min))));
  const stroke = $derived(status === 'normal' ? 'var(--accent-sky-blue)' : `var(--status-${status})`);
  const rad = (a: number) => (a * Math.PI) / 180;
  const pt = (a: number, r = R) => `${C + r * Math.cos(rad(a))} ${C + r * Math.sin(rad(a))}`;
  const arc = (a: number) => {
    const end = A0 + (A1 - A0) * (a < 0 ? 0 : a);
    const large = end - A0 > 180 ? 1 : 0;
    return `M ${pt(A0)} A ${R} ${R} 0 ${large} 1 ${pt(end)}`;
  };
  const needle = $derived(A0 + (A1 - A0) * frac);
  const text = $derived(ok ? value!.toLocaleString('en-GB', { minimumFractionDigits: digits, maximumFractionDigits: digits }) : '—');
  const ticks = Array.from({ length: 10 }, (_, i) => A0 + ((A1 - A0) * i) / 9);
</script>

<div class="dial" style:inline-size="{size}px" style:--stroke={stroke}>
  <svg viewBox="0 0 100 100" role="meter" aria-label={label} aria-valuenow={value ?? undefined} aria-valuemin={min} aria-valuemax={max}>
    <path class="bg" d={arc(1)} />
    <path class="fill" d={arc(frac)} />
    {#each ticks as a (a)}<line class="tick" x1={pt(a, 40).split(' ')[0]} y1={pt(a, 40).split(' ')[1]} x2={pt(a, R).split(' ')[0]} y2={pt(a, R).split(' ')[1]} />{/each}
    {#if sweep}<line class="sweep" x1="50" y1="50" x2={pt(A0, R).split(' ')[0]} y2={pt(A0, R).split(' ')[1]} />{/if}
    {#if ok}<line class="needle" x1="50" y1="50" x2={pt(needle, 38).split(' ')[0]} y2={pt(needle, 38).split(' ')[1]} />{/if}
    <circle class="hub" cx="50" cy="50" r="3" />
  </svg>
  <div class="centre"><span class="v"><bdi dir="ltr">{text}</bdi></span>{#if unit}<span class="u">{unit}</span>{/if}</div>
  <span class="label">{label}</span>
</div>

<style>
  .dial { position: relative; display: grid; justify-items: center; }
  svg { inline-size: 100%; display: block; overflow: visible; }
  .bg { fill: none; stroke: rgba(255, 255, 255, 0.1); stroke-width: 5; stroke-linecap: round; }
  .fill { fill: none; stroke: var(--stroke); stroke-width: 5; stroke-linecap: round; filter: drop-shadow(0 0 2px color-mix(in srgb, var(--stroke) 55%, transparent)); transition: d 0.3s ease; }
  .tick { stroke: rgba(255, 255, 255, 0.22); stroke-width: 1; }
  .needle { stroke: var(--stroke); stroke-width: 1.6; stroke-linecap: round; }
  .hub { fill: var(--stroke); }
  .sweep { stroke: color-mix(in srgb, var(--accent-sky-blue) 70%, transparent); stroke-width: 1.4; transform-origin: 50px 50px; animation: spin 3.2s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  .centre { position: absolute; inset-block-start: 52%; inline-size: 100%; text-align: center; pointer-events: none; }
  .v { font-size: 20px; font-weight: 300; font-variant-numeric: tabular-nums; color: var(--text-primary); }
  .u { display: block; font-size: 10px; color: var(--text-secondary); margin-block-start: -2px; }
  .label { font-size: 11px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-secondary); margin-block-start: 2px; }
</style>
