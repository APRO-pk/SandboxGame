<!--
  A modal dialog: focus moves in and stays in, Escape or the scrim closes
  it, and focus goes back where it was.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import { t } from '../i18n/lang.svelte';

  let { title, onclose, wide = false, children }: { title: string; onclose: () => void; wide?: boolean; children: Snippet } = $props();
  let box: HTMLElement;
  const id = `dlg-${Math.random().toString(36).slice(2, 8)}`;

  $effect(() => {
    const before = document.activeElement as HTMLElement | null;
    const first = box.querySelector<HTMLElement>('[autofocus], input, select, textarea, button:not(.x)');
    (first ?? box).focus();
    return () => before?.focus?.();
  });

  function key(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.stopPropagation();
      e.preventDefault();
      onclose();
      return;
    }
    if (e.key !== 'Tab') return;
    const all = [...box.querySelectorAll<HTMLElement>('button, input, select, textarea, [tabindex="0"]')].filter((x) => !x.hasAttribute('disabled'));
    if (all.length === 0) return;
    const [a, z] = [all[0], all[all.length - 1]];
    if (e.shiftKey && document.activeElement === a) (z.focus(), e.preventDefault());
    else if (!e.shiftKey && document.activeElement === z) (a.focus(), e.preventDefault());
  }
</script>

<div class="scrim" role="presentation" onpointerdown={(e) => e.target === e.currentTarget && onclose()}>
  <div bind:this={box} class={['dialog', 'panel', 'solid', { wide }]} role="dialog" aria-modal="true" aria-labelledby={id} tabindex="-1" onkeydown={key}>
    <header>
      <h2 {id}>{title}</h2>
      <button type="button" class="x" aria-label={t('common.close')} onclick={onclose}>✕</button>
    </header>
    {@render children()}
  </div>
</div>

<style>
  .scrim {
    position: absolute;
    inset: 0;
    z-index: 70;
    display: grid;
    place-items: center;
    background: var(--surface-scrim);
    pointer-events: auto;
  }
  .dialog {
    inline-size: min(460px, calc(100% - 48px));
    max-block-size: calc(100% - 64px);
    overflow-y: auto;
    padding: 16px 20px;
    border-radius: 10px;
    background: var(--glass-panel-solid);
    color: var(--text-solid-primary);
    box-shadow: inset 0 0 0 1px var(--surface-solid-edge);
  }
  .dialog.wide { inline-size: min(720px, calc(100% - 48px)); }
  .dialog:focus { outline: none; }
  header { display: flex; justify-content: space-between; align-items: center; gap: 12px; margin-block-end: 8px; }
  h2 { margin: 0; font-size: 17px; font-weight: 600; }
  .x {
    font: inherit; color: inherit; background: transparent; cursor: pointer;
    border: 1px solid var(--surface-solid-edge); border-radius: 6px; inline-size: 28px; block-size: 28px;
  }
  .x:focus-visible { outline: 2px solid var(--glass-focus); outline-offset: 2px; }
</style>
