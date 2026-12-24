<!--
  The menu bar: File, View, Flight, Class, Help. Click or Enter opens a
  menu; arrows move, Left and Right switch menus, Escape closes.
-->
<script lang="ts">
  import type { Command, Menu } from './commands';

  let { menus, label }: { menus: Menu[]; label: string } = $props();
  let open = $state<string | null>(null);
  let bar: HTMLElement;


  function focusItem(menuId: string, which: 'first' | 'last' | number) {
    queueMicrotask(() => {
      const list = [...bar.querySelectorAll<HTMLButtonElement>(`[data-menu="${menuId}"] [role^="menuitem"]:not(:disabled)`)];
      if (!list.length) return;
      const i = which === 'first' ? 0 : which === 'last' ? list.length - 1 : which;
      list[(i + list.length) % list.length].focus();
    });
  }
  function openMenu(id: string, which: 'first' | 'last' = 'first') {
    open = id;
    focusItem(id, which);
  }
  function topKey(e: KeyboardEvent, i: number) {
    const tops = [...bar.querySelectorAll<HTMLButtonElement>('.top')];
    if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
      const j = (i + (e.key === 'ArrowRight' ? 1 : -1) + tops.length) % tops.length;
      tops[j].focus();
      if (open) openMenu(menus[j].id);
    } else if (e.key === 'ArrowDown' || e.key === 'Enter' || e.key === ' ') openMenu(menus[i].id);
    else if (e.key === 'ArrowUp') openMenu(menus[i].id, 'last');
    else return;
    e.preventDefault();
  }
  function itemKey(e: KeyboardEvent, i: number) {
    const list = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLButtonElement>('[role^="menuitem"]:not(:disabled)')];
    const at = list.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === 'ArrowDown') list[(at + 1) % list.length]?.focus();
    else if (e.key === 'ArrowUp') list[(at - 1 + list.length) % list.length]?.focus();
    else if (e.key === 'Home') list[0]?.focus();
    else if (e.key === 'End') list[list.length - 1]?.focus();
    else if (e.key === 'Escape') {
      close();
      bar.querySelectorAll<HTMLButtonElement>('.top')[i]?.focus();
      e.stopPropagation();
    } else if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
      const j = (i + (e.key === 'ArrowRight' ? 1 : -1) + menus.length) % menus.length;
      bar.querySelectorAll<HTMLButtonElement>('.top')[j]?.focus();
      openMenu(menus[j].id);
    } else if (e.key === 'Tab') close();
    else return;
    e.preventDefault();
  }
  function close() {
    open = null;
  }
  function pick(c: Command) {
    if (c.disabled) return;
    close();
    c.run();
  }

  $effect(() => {
    if (!open) return;
    const away = (e: PointerEvent) => {
      if (!bar.contains(e.target as Node)) close();
    };
    const esc = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return;
      e.stopPropagation();
      const at = menus.findIndex((m) => m.id === open);
      close();
      bar.querySelectorAll<HTMLButtonElement>('.top')[at]?.focus();
    };
    window.addEventListener('pointerdown', away, true);
    window.addEventListener('keydown', esc, true);
    return () => {
      window.removeEventListener('pointerdown', away, true);
      window.removeEventListener('keydown', esc, true);
    };
  });
</script>

<div bind:this={bar} class="menubar" role="menubar" aria-label={label}>
  {#each menus as m, i (m.id)}
    <div class="slot" data-menu={m.id}>
      <button
        type="button"
        class="top"
        role="menuitem"
        aria-haspopup="menu"
        aria-expanded={open === m.id}
        tabindex={i === 0 ? 0 : -1}
        onclick={() => (open === m.id ? close() : openMenu(m.id))}
        onpointerenter={() => open && open !== m.id && (open = m.id)}
        onkeydown={(e) => topKey(e, i)}>{m.label}</button
      >
      {#if open === m.id}
        <div class="menu panel" role="menu" aria-label={m.label} tabindex="-1" onkeydown={(e) => itemKey(e, i)}>
          {#each m.items as it, k (typeof it === 'string' ? `sep${k}` : it.id)}
            {#if it === 'sep'}
              <div class="sep" role="separator"></div>
            {:else}
              <button
                type="button"
                role={it.checked === undefined ? 'menuitem' : 'menuitemcheckbox'}
                aria-checked={it.checked}
                disabled={it.disabled}
                title={it.hint}
                tabindex="-1"
                onclick={() => pick(it)}
              >
                <span class="tick" aria-hidden="true">{it.checked ? '✓' : ''}</span>
                <span class="name">{it.label}</span>
                {#if it.keys}<kbd>{it.keys}</kbd>{/if}
              </button>
            {/if}
          {/each}
        </div>
      {/if}
    </div>
  {/each}
</div>
<svelte:window onblur={close} />


<style>
  .menubar { display: flex; gap: 2px; pointer-events: auto; }
  .slot { position: relative; }
  .top {
    font: inherit; font-size: 13px; color: var(--text-secondary); background: transparent; cursor: pointer;
    border: 0; border-radius: 6px; padding: 5px 10px;
  }
  .top:hover, .top[aria-expanded='true'] { background: var(--surface-hover); color: var(--text-primary); }
  .top:focus-visible, .menu button:focus-visible { outline: 2px solid var(--glass-focus); outline-offset: -2px; }
  .menu {
    position: absolute; inset-block-start: calc(100% + 4px); inset-inline-start: 0; z-index: 80;
    min-inline-size: 260px; padding: 4px; display: grid;
    background: linear-gradient(var(--glass-panel), var(--glass-panel)), var(--glass-panel); box-shadow: inset 0 0 0 1px var(--glass-edge); border-radius: 8px;
  }
  .menu button {
    display: grid; grid-template-columns: 16px 1fr auto; gap: 8px; align-items: center; text-align: start;
    font: inherit; font-size: 13px; color: var(--text-primary); background: transparent; border: 0; border-radius: 5px;
    padding: 5px 8px; cursor: pointer;
  }
  .menu button:hover:not(:disabled), .menu button:focus-visible { background: var(--surface-selected); }
  .menu button:disabled { color: var(--text-disabled); cursor: default; }
  kbd { font: inherit; font-size: 12px; color: var(--text-secondary); }
  .tick { color: var(--glass-focus); }
  .sep { block-size: 1px; margin: 4px 6px; background: var(--glass-edge); }
</style>
