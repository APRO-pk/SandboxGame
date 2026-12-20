<!--
  A labelled reading. The status is shown as a word as well as a colour, and
  with `min`/`max` a bar shows where the value sits.
-->
<script lang="ts">
  import { t } from '../i18n/lang.svelte';

  type Status = 'normal' | 'good' | 'warning' | 'critical';

  let {
    label,
    value,
    unit = '',
    digits = 0,
    status = 'normal',
    min,
    max,
    words: given,
  }: {
    label: string;
    value: number | null;
    unit?: string;
    digits?: number;
    status?: Status;
    min?: number;
    max?: number;
    /** The status in words, so colour is never the only signal. */
    words?: Record<Status, string>;
  } = $props();
  const words = $derived(given ?? { normal: '', good: t('glass.good'), warning: t('glass.warning'), critical: t('glass.critical') });
  const text = $derived(value === null || !Number.isFinite(value) ? '—' : value.toFixed(digits));
  const fraction = $derived(
    value === null || min === undefined || max === undefined || max <= min
      ? null
      : Math.min(1, Math.max(0, (value - min) / (max - min))),
  );
</script>

<div class="gauge" data-status={status}>
  <span class="label">{label}</span>
  <span class="value">
    <bdi dir="ltr">{text}{#if unit && value !== null}<span class={["unit", { tight: unit === "%" }]}>{unit}</span>{/if}</bdi>
    {#if words[status]}<span class="word">{words[status]}</span>{/if}
  </span>
  {#if fraction !== null}
    <div
      class="bar"
      role="meter"
      aria-label={label}
      aria-valuenow={value ?? undefined}
      aria-valuemin={min}
      aria-valuemax={max}
    >
      <div class="fill" style:inline-size="{fraction * 100}%"></div>
    </div>
  {/if}
</div>

<style>
  .gauge {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 2px 16px;
    align-items: baseline;
  }
  .label {
    color: var(--text-secondary);
  }
  .value {
    text-align: end;
    font-variant-numeric: tabular-nums;
  }
  .unit {
    color: var(--text-secondary);
    margin-inline-start: 0.3em;
  }
  .unit.tight {
    margin-inline-start: 0;
  }
  .word {
    margin-inline-start: 6px;
    font-size: 12px;
    font-weight: 600;
  }
  [data-status='good'] .word {
    color: var(--status-good);
  }
  [data-status='warning'] .word {
    color: var(--status-warning);
  }
  [data-status='critical'] .word {
    color: var(--status-critical);
  }
  .bar {
    grid-column: 1 / -1;
    block-size: 4px;
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.16);
    overflow: hidden;
  }
  .fill {
    block-size: 100%;
    background: var(--accent-sky-blue);
  }
  [data-status='warning'] .fill {
    background: var(--status-warning);
  }
  [data-status='critical'] .fill {
    background: var(--status-critical);
  }
</style>
