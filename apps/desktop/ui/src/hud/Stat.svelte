<!-- A stacked readout: label over a big light numeral with a small unit. -->
<script lang="ts">
  let { label, value, unit = '', size = 'md', status = 'normal' }:
    { label: string; value: string; unit?: string; size?: 'sm' | 'md' | 'lg'; status?: 'normal' | 'good' | 'warning' | 'critical' } = $props();
</script>

<div class={['stat', size, status]}>
  <span class="k">{label}</span>
  <span class="v"><bdi dir="ltr"><b>{value}</b>{#if unit}<small>{unit}</small>{/if}</bdi></span>
</div>

<style>
  .stat { display: grid; gap: 1px; }
  .k { font-size: 10px; letter-spacing: 0.12em; text-transform: uppercase; color: var(--text-secondary); white-space: nowrap; }
  .v { display: flex; align-items: baseline; gap: 3px; }
  .v b { font-weight: 300; line-height: 1; }
  .sm .v b { font-size: 18px; }
  .md .v b { font-size: 26px; }
  .lg .v b { font-size: 34px; }
  .v small { font-size: 11px; color: var(--text-secondary); }
  .good .v b { color: var(--status-good); }
  .warning .v b { color: var(--status-warning); }
  .critical .v b { color: var(--status-critical); }
</style>
