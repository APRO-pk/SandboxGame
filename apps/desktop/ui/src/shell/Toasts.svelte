<!-- The toasts in the bottom corner. Polite for news, assertive for errors. -->
<script lang="ts">
  import { toasts, dismiss } from './notify.svelte';
  import { t } from '../i18n/lang.svelte';
</script>

<div class="toasts" aria-live="polite">
  {#each toasts as x (x.id)}
    <div class={['toast', 'panel', x.kind]} role={x.kind === 'error' ? 'alert' : 'status'}>
      <span class="word">{x.kind === 'error' ? t('shell.problem') : x.kind === 'good' ? t('shell.done') : t('shell.note')}</span>
      <p>{x.text}</p>
      <div class="tools">
        {#if x.action}
          <button type="button" onclick={() => { x.action?.run(); dismiss(x.id); }}>{x.action.label}</button>
        {/if}
        <button type="button" aria-label={t('shell.dismiss')} onclick={() => dismiss(x.id)}>✕</button>
      </div>
    </div>
  {/each}
</div>

<style>
  .toasts {
    position: absolute;
    inset-block-end: 16px;
    inset-inline-end: 16px;
    z-index: 60;
    display: grid;
    gap: 8px;
    inline-size: min(380px, calc(100% - 32px));
    pointer-events: none;
  }
  .toast {
    pointer-events: auto;
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: 4px 10px;
    align-items: start;
    padding: 10px 12px;
    border-radius: 8px;
    background: var(--glass-panel);
    box-shadow: inset 0 0 0 1px var(--glass-edge), inset 4px 0 0 0 var(--accent-sky-blue);
    font-size: 13px;
  }
  .toast.error { box-shadow: inset 0 0 0 1px var(--status-critical), inset 4px 0 0 0 var(--status-critical); }
  .toast.good { box-shadow: inset 0 0 0 1px var(--glass-edge), inset 4px 0 0 0 var(--status-good); }
  .word { font-weight: 600; color: var(--text-secondary); padding-inline-start: 4px; }
  .error .word { color: var(--status-critical); }
  .good .word { color: var(--status-good); }
  p { margin: 0; overflow-wrap: anywhere; }
  .tools { display: flex; gap: 4px; }
  button {
    font: inherit; font-size: 12px; color: inherit; cursor: pointer;
    background: var(--surface-inset); border: 1px solid var(--glass-edge); border-radius: 6px; padding: 2px 8px;
  }
  button:hover { background: var(--surface-hover); }
  button:focus-visible { outline: 2px solid var(--glass-focus); outline-offset: 2px; }
</style>
