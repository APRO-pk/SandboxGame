<!-- A big light numeral with label and unit; status adds a word, never colour alone. -->
<script lang="ts">
  let { label, value, unit = '', status = 'normal', note = '' }:
    { label: string; value: string; unit?: string; status?: 'normal' | 'good' | 'warning' | 'critical'; note?: string } = $props();
</script>

<div class={['readout', status]}>
  <span class="label">{label}</span>
  <span class="value">{value}<small>{unit}</small></span>
  {#if note}<span class="note">{note}</span>{/if}
</div>

<style>
  .readout { display: grid; gap: 1px; min-width: 92px; }
  .label { font-size: 11px; letter-spacing: 0.08em; text-transform: uppercase; color: var(--text-secondary); }
  .value { font-size: 26px; font-weight: 300; font-variant-numeric: tabular-nums; line-height: 1.1; }
  small { font-size: 13px; margin-left: 3px; color: var(--text-secondary); }
  .note { font-size: 12px; font-weight: 600; }
  .good .note { color: var(--status-good); }
  .warning .note, .warning .value { color: var(--status-warning); }
  .critical .note, .critical .value { color: var(--status-critical); }
</style>
