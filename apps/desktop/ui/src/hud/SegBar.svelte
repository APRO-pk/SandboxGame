<!--
  Segmented bar (heavy-HUD kit, docs/art/HEAVY_HUD_PLAN.md). A value shown as a
  row of lit dashes out of a total, with the number beside it. The status is
  also a word, so colour is never the only signal; the fill reads with blur off.
  SegBar is the dashed-bar motif from the control-deck references (board 1, 5, 9).
-->
<script lang="ts">
  type Status = 'normal' | 'good' | 'warning' | 'critical';
  type Tone = 'sky-blue' | 'orange' | 'bluish-green' | 'reddish-purple';

  let {
    label,
    value,
    min = 0,
    max,
    unit = '',
    digits = 0,
    segments = 16,
    status = 'normal',
    tone = 'sky-blue',
    word = '',
  }: {
    label: string;
    value: number | null;
    min?: number;
    max: number;
    unit?: string;
    digits?: number;
    segments?: number;
    status?: Status;
    /** Colour for a normal (non-status) bar; ignored when status is set. */
    tone?: Tone;
    /** A word shown after the value, so a state is never colour alone. */
    word?: string;
  } = $props();

  const ok = $derived(value !== null && Number.isFinite(value));
  const fraction = $derived(!ok || max <= min ? 0 : Math.min(1, Math.max(0, (value! - min) / (max - min))));
  const lit = $derived(Math.round(fraction * segments));
  const text = $derived(ok ? value!.toLocaleString('en-GB', { minimumFractionDigits: digits, maximumFractionDigits: digits }) : '—');
  const fill = $derived(status === 'normal' ? `var(--accent-${tone})` : `var(--status-${status})`);
</script>

<div class="seg" data-status={status} style:--fill={fill}>
  <div class="head">
    <span class="label">{label}</span>
    <span class="num"><bdi dir="ltr">{text}{#if unit && ok}<small>{unit}</small>{/if}</bdi>{#if word}<span class="word">{word}</span>{/if}</span>
  </div>
  <div class="track" role="meter" aria-label={label} aria-valuenow={value ?? undefined} aria-valuemin={min} aria-valuemax={max}>
    {#each { length: segments } as _, i (i)}
      <span class={['cell', { on: i < lit }]}></span>
    {/each}
  </div>
</div>

<style>
  .seg { display: grid; gap: 4px; min-inline-size: 150px; }
  .head { display: flex; justify-content: space-between; align-items: baseline; gap: 10px; }
  .label { font-size: 11px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-secondary); }
  .num { font-size: 14px; font-variant-numeric: tabular-nums; color: var(--text-primary); }
  .num small { font-size: 10px; margin-inline-start: 2px; color: var(--text-secondary); }
  .word { margin-inline-start: 6px; font-size: 11px; font-weight: 600; color: var(--fill); }
  .track { display: flex; gap: 2px; block-size: 10px; }
  .cell { flex: 1 1 0; border-radius: 1px; background: rgba(255, 255, 255, 0.1); box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.04); }
  .cell.on { background: var(--fill); box-shadow: 0 0 4px color-mix(in srgb, var(--fill) 60%, transparent); }
  /* The leading lit cell pulses, so a live reading looks alive. Reduced-motion
     is suppressed globally by base.css. */
  .cell.on:last-of-type, .cell.on + .cell:not(.on) { animation: edge 1.8s ease-in-out infinite; }
  @keyframes edge { 50% { opacity: 0.55; } }
</style>
