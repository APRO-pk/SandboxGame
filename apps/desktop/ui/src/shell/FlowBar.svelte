<!--
  The four steps of the core loop, Build, Launch, Review and Improve, with
  where the player is now and the one thing to do next.
-->
<script lang="ts">
  import Button from '../glass/Button.svelte';
  import { t } from '../i18n/lang.svelte';

  export type Step = 'build' | 'launch' | 'review' | 'improve';
  export type StepInfo = { id: Step; label: string; done: boolean; reachable: boolean; run: () => void };

  let {
    steps,
    current,
    next,
    action,
    extra,
    compact = false,
  }: {
    steps: StepInfo[];
    current: Step;
    next: string;
    action?: { label: string; run: () => void; disabled?: boolean };
    extra?: { label: string; run: () => void };
    /** Narrow windows: numbers only, and just the main action (the rest is in the menus). */
    compact?: boolean;
  } = $props();
</script>

<div class={['flow', 'chrome', { compact }]} role="region" aria-label={t('flow.title')}>
  <ol class="steps">
    {#each steps as s, i (s.id)}
      <li>
        <button
          type="button"
          class={{ now: s.id === current, done: s.done && s.id !== current }}
          aria-current={s.id === current ? 'step' : undefined}
          disabled={!s.reachable}
          onclick={s.run}
        >
          <span class="n" aria-hidden="true">{s.done && s.id !== current ? '✓' : i + 1}</span>
          <span class="word">{s.label}</span>
        </button>
      </li>
    {/each}
  </ol>
  <p class="next" aria-live="polite"><span class="lead">{t('flow.next')}</span> {next}</p>
  <div class="acts">
    {#if extra && !compact}<Button small onclick={extra.run}>{extra.label}</Button>{/if}
    {#if action}<Button primary disabled={action.disabled} onclick={action.run}>{action.label}</Button>{/if}
  </div>
</div>

<style>
  .flow {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 6px 10px;
    border-radius: 10px;
    background: var(--glass-panel);
    box-shadow: inset 0 0 0 1px var(--glass-edge);
    min-inline-size: 0;
  }
  .steps { list-style: none; margin: 0; padding: 0; display: flex; gap: 2px; flex: none; }
  .steps li + li::before { content: ''; display: inline-block; inline-size: 12px; block-size: 1px; background: var(--glass-edge); vertical-align: middle; margin-inline: 2px; }
  .steps li { display: flex; align-items: center; }
  button {
    display: inline-flex; align-items: center; gap: 6px; font: inherit; font-size: 13px; color: var(--text-secondary);
    background: transparent; border: 0; border-radius: 6px; padding: 4px 8px; cursor: pointer;
  }
  button:hover:not(:disabled) { background: var(--surface-hover); color: var(--text-primary); }
  button:disabled { color: var(--text-disabled); cursor: default; }
  button:focus-visible { outline: 2px solid var(--glass-focus); outline-offset: -2px; }
  .n {
    display: inline-grid; place-items: center; inline-size: 20px; block-size: 20px; border-radius: 50%;
    font-size: 11px; font-weight: 600; border: 1px solid currentColor;
  }
  .now { color: var(--text-primary); background: var(--surface-selected); }
  .now .n { background: var(--glass-focus); border-color: var(--glass-focus); color: var(--text-solid-primary); }
  .done { color: var(--status-good); }
  .next {
    flex: 1; margin: 0; font-size: 13px; line-height: 1.3; min-inline-size: 8em; overflow: hidden;
    display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2;
  }
  .lead { font-weight: 600; color: var(--glass-focus); }
  .acts { display: flex; gap: 6px; flex: none; }
  .compact .word { display: none; }
  .compact .now .word { display: inline; }
  .compact .next { min-inline-size: 0; }
</style>
