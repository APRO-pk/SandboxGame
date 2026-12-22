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
  /* Flat squares in a matrix: no rounding, no glow, no blink. State is the fill
     plus the word in the title and the row's screen-reader label. */
  .dot { inline-size: 12px; block-size: 12px; background: rgba(140, 160, 190, 0.14); box-shadow: inset 0 0 0 1px rgba(140, 160, 190, 0.18); }
  .dot[data-status='good'] { background: var(--status-good); box-shadow: none; }
  .dot[data-status='warning'] { background: var(--status-warning); box-shadow: none; }
  .dot[data-status='critical'] { background: var(--status-critical); box-shadow: inset 0 0 0 2px #05070b; }
  .sr { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; border: 0; }
</style>
