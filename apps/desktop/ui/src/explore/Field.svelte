<!-- A labelled number box. -->
<script lang="ts">
  let { label, value = $bindable(), unit = '', step = 1, min, max }:
    { label: string; value: number; unit?: string; step?: number; min?: number; max?: number } = $props();
</script>

<label class="field"><span>{label}</span><input type="number" bind:value {step} {min} {max} /><small>{unit}</small></label>

<style>
  .field { display: grid; grid-template-columns: 1fr 78px 40px; align-items: center; gap: 6px; font-size: 13px; color: var(--text-secondary); }
  input { box-sizing: border-box; width: 100%; padding: 4px 6px; background: rgba(255, 255, 255, 0.08); border: 1px solid rgba(255, 255, 255, 0.22); border-radius: 4px; color: var(--text-primary); font: inherit; font-variant-numeric: tabular-nums; }
  small { font-size: 12px; }
</style>
