<!--
  The material picker row (design-glass-game-hud skill): the current choice,
  the next one, and how mass, strength and cost change. Every change is said
  in words and with a sign, not by colour alone; colour only says whether the
  change helps.
-->
<script lang="ts">
  import type { Tier } from './tier';
  import { t } from '../i18n/lang.svelte';

  let {
    current,
    next,
    onprev,
    onnext,
    labels: givenLabels,
    words: givenWords,
  }: {
    current: Tier;
    next: Tier | null;
    onprev?: () => void;
    onnext?: () => void;
    labels?: Record<'mass_kg' | 'strength_mpa' | 'cost', string>;
    words?: { better: string; worse: string; previous: string; next: string };
  } = $props();

  const labels = $derived(givenLabels ?? { mass_kg: t('glass.mass'), strength_mpa: t('glass.strength'), cost: t('glass.cost') });
  const words = $derived(
    givenWords ?? { better: t('glass.better'), worse: t('glass.worse'), previous: t('glass.prev_material'), next: t('glass.next_material') },
  );

  // For each property: which direction is better.
  const rows = [
    { key: 'mass_kg', label: 'Mass', unit: 'kg', better: -1 },
    { key: 'strength_mpa', label: 'Strength', unit: 'MPa', better: 1 },
    { key: 'cost', label: 'Cost', unit: '', better: -1 },
  ] as const;

  function change(key: (typeof rows)[number]['key'], better: number) {
    if (!next) return null;
    const d = next[key] - current[key];
    if (d === 0) return { text: '=', tone: 'same' };
    const pct = Math.round((d / current[key]) * 100);
    const text = `${d > 0 ? '+' : '−'}${Math.abs(pct)}%`;
    return { text, tone: Math.sign(d) === better ? 'better' : 'worse' };
  }

  const changes = $derived(rows.map((r) => ({ ...r, c: change(r.key, r.better) })));
</script>

<div class="tier">
  <div class="names">
    <button type="button" aria-label={words.previous} disabled={!onprev} onclick={onprev}>‹</button>
    <span class="current">{current.name}</span>
    {#if next}
      <span class="arrow" aria-hidden="true">→</span>
      <span class="next">{next.name}</span>
    {/if}
    <button type="button" aria-label={words.next} disabled={!onnext || !next} onclick={onnext}>›</button>
  </div>
  {#if next}
    <dl>
      {#each changes as { c, ...p } (p.key)}
        <dt>{labels[p.key]}</dt>
        <dd><bdi dir="ltr">{current[p.key]}{p.unit ? `\u00a0${p.unit}` : ''}</bdi></dd>
        <dd class={c?.tone}>
          <bdi dir="ltr">{c?.text}</bdi>
          {#if c?.tone === 'better'}<span class="word">{words.better}</span>{:else if c?.tone === 'worse'}<span class="word">{words.worse}</span>{/if}
        </dd>
      {/each}
    </dl>
  {/if}
</div>

<style>
  .names {
    display: grid;
    grid-template-columns: auto minmax(0, auto) auto minmax(0, 1fr) auto;
    align-items: center;
    gap: 6px;
    margin-block-end: 6px;
  }
  .current,
  .next {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .current {
    font-weight: 600;
  }
  .next,
  .arrow {
    color: var(--text-secondary);
  }
  /* The arrows point the reading direction. */
  :global([dir='rtl']) .arrow,
  :global([dir='rtl']) .names button {
    transform: scaleX(-1);
  }
  button {
    font: inherit;
    color: inherit;
    background: transparent;
    border: 1px solid var(--glass-edge);
    border-radius: 6px;
    inline-size: 26px;
    block-size: 26px;
    padding: 0;
    cursor: pointer;
  }
  button:disabled {
    color: var(--text-disabled);
    border-style: dashed;
    cursor: default;
  }
  button:focus-visible {
    outline: 2px solid var(--glass-focus);
    outline-offset: 2px;
  }
  dl {
    display: grid;
    grid-template-columns: auto auto auto;
    gap: 2px 12px;
    margin: 0;
  }
  dt {
    color: var(--text-secondary);
  }
  dd {
    margin: 0;
    text-align: end;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .better {
    color: var(--status-good);
  }
  .worse {
    color: var(--status-critical);
  }
  .same {
    color: var(--text-secondary);
  }
  .word {
    font-size: 12px;
    margin-inline-start: 4px;
  }
</style>
