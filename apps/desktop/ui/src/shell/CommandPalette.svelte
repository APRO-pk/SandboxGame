<!-- Ctrl+K: find anything the app can do by typing a few letters of it. -->
<script lang="ts">
  import { matches, type Command } from './commands';
  import { t } from '../i18n/lang.svelte';

  let { commands, onclose, initial = '' }: { commands: Command[]; onclose: () => void; initial?: string } = $props();
  // svelte-ignore state_referenced_locally
  let query = $state(initial);
  let active = $state(0);
  let input: HTMLInputElement;
  const uid = Math.random().toString(36).slice(2, 8);

  const found = $derived(
    commands
      .map((c) => ({ c, score: matches(c, query) }))
      .filter((x) => x.score > 0)
      .sort((a, b) => b.score - a.score || Number(!!a.c.disabled) - Number(!!b.c.disabled))
      .slice(0, 12)
      .map((x) => x.c),
  );
  $effect(() => {
    void query;
    active = 0;
  });
  $effect(() => {
    input.focus();
    input.select();
  });

  function run(c: Command | undefined) {
    if (!c || c.disabled) return;
    onclose();
    c.run();
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') active = Math.min(found.length - 1, active + 1);
    else if (e.key === 'ArrowUp') active = Math.max(0, active - 1);
    else if (e.key === 'Enter') run(found[active]);
    else if (e.key === 'Escape') {
      e.stopPropagation();
      onclose();
    } else return;
    e.preventDefault();
  }
</script>

<div class="scrim" role="presentation" onpointerdown={(e) => e.target === e.currentTarget && onclose()}>
  <div class="palette panel" role="dialog" aria-modal="true" aria-label={t('shell.palette')}>
    <input
      bind:this={input}
      bind:value={query}
      role="combobox"
      aria-expanded="true"
      aria-controls="{uid}-list"
      aria-activedescendant={found[active] ? `${uid}-${active}` : undefined}
      aria-label={t('shell.palette')}
      placeholder={t('shell.palette_hint')}
      onkeydown={key}
    />
    <ul id="{uid}-list" role="listbox" aria-label={t('shell.palette')}>
      {#each found as c, i (c.id)}
        <li
          id="{uid}-{i}"
          role="option"
          aria-selected={i === active}
          aria-disabled={c.disabled}
          class={{ active: i === active }}
          onpointermove={() => (active = i)}
          onclick={() => run(c)}
          onkeydown={() => {}}
        >
          <span class="group">{c.group}</span>
          <span class="name">{c.checked ? '✓ ' : ''}{c.label}{#if c.disabled && c.hint}<span class="why"> — {c.hint}</span>{/if}</span>
          {#if c.keys}<kbd>{c.keys}</kbd>{/if}
        </li>
      {:else}
        <li class="none">{t('shell.palette_none')}</li>
      {/each}
    </ul>
  </div>
</div>

<style>
  .scrim { position: absolute; inset: 0; z-index: 75; background: var(--surface-scrim); pointer-events: auto; display: grid; justify-items: center; align-items: start; padding-block-start: 12vh; }
  .palette { inline-size: min(560px, calc(100% - 48px)); padding: 8px; border-radius: 10px; background: linear-gradient(var(--glass-panel), var(--glass-panel)), var(--glass-panel); box-shadow: inset 0 0 0 1px var(--glass-edge); }
  input {
    box-sizing: border-box; inline-size: 100%; font: inherit; font-size: 16px; color: var(--text-primary);
    background: var(--surface-inset); border: 1px solid var(--glass-edge); border-radius: 6px; padding: 8px 10px;
  }
  input:focus-visible { outline: 2px solid var(--glass-focus); outline-offset: 1px; }
  ul { list-style: none; margin: 6px 0 0; padding: 0; max-block-size: 50vh; overflow-y: auto; }
  li { display: grid; grid-template-columns: 70px 1fr auto; gap: 10px; align-items: center; padding: 6px 8px; border-radius: 6px; cursor: pointer; font-size: 14px; }
  li.active { background: var(--surface-selected); }
  li[aria-disabled='true'] { color: var(--text-disabled); }
  .group, kbd, .why { font: inherit; font-size: 12px; color: var(--text-secondary); }
  .none { display: block; color: var(--text-secondary); cursor: default; }
</style>
