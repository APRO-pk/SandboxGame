<!--
  A row of status squares (heavy-HUD kit). The colour-coded indicator matrix
  from the control-deck references (board 1). Each square carries a word, so the
  state is readable without colour; the row announces how many are lit.
-->
<script lang="ts">
  type Status = 'good' | 'warning' | 'critical' | 'off';
  export type Dot = { label: string; status: Status };

  let { label, dots }: { label: string; dots: Dot[] } = $props();
  const lit = $derived(dots.filter((d) => d.status !== 'off').length);
  const word = { good: 'ok', warning: 'warn', critical: 'fault', off: 'off' } as const;
</script>

<div class="dots">
  <span class="label">{label}</span>
  <ul aria-label="{label}: {lit} of {dots.length} active">
    {#each dots as d, i (i)}
      <li class="dot" data-status={d.status} title="{d.label}: {word[d.status]}">
        <span class="sr">{d.label}: {word[d.status]}</span>
      </li>
    {/each}
  </ul>
</div>

<style>
  .dots { display: grid; gap: 4px; }
  .label { font-size: 11px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-secondary); }
  ul { display: flex; flex-wrap: wrap; gap: 3px; margin: 0; padding: 0; list-style: none; }
  .dot { inline-size: 11px; block-size: 11px; border-radius: 2px; background: rgba(255, 255, 255, 0.12); box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.06); }
  .dot[data-status='good'] { background: var(--status-good); box-shadow: 0 0 5px color-mix(in srgb, var(--status-good) 55%, transparent); }
  .dot[data-status='warning'] { background: var(--status-warning); box-shadow: 0 0 5px color-mix(in srgb, var(--status-warning) 55%, transparent); }
  .dot[data-status='critical'] { background: var(--status-critical); box-shadow: 0 0 6px color-mix(in srgb, var(--status-critical) 60%, transparent); animation: blink 1s step-end infinite; }
  @keyframes blink { 50% { opacity: 0.4; } }
  .sr { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; border: 0; }
</style>
