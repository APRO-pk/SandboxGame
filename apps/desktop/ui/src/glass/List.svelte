<!--
  A list to pick one item from (saved crafts, parts). One Tab stop; Up and
  Down move, Home and End jump, Enter or a click picks.
-->
<script lang="ts" generics="T extends { id: string; label: string; detail?: string; disabled?: boolean }">
  let {
    label,
    items,
    selected = $bindable(null),
    onpick,
    empty,
  }: {
    label: string;
    items: T[];
    selected?: string | null;
    onpick?: (item: T) => void;
    empty?: string;
  } = $props();

  import { t } from '../i18n/lang.svelte';
  const emptyText = $derived(empty ?? t('glass.empty'));
  const uid = Math.random().toString(36).slice(2, 8);
  let active = $state(0);

  function pick(i: number) {
    const item = items[i];
    if (!item || item.disabled) return;
    active = i;
    selected = item.id;
    onpick?.(item);
  }

  function keydown(e: KeyboardEvent) {
    const last = items.length - 1;
    if (e.key === 'ArrowDown') active = Math.min(last, active + 1);
    else if (e.key === 'ArrowUp') active = Math.max(0, active - 1);
    else if (e.key === 'Home') active = 0;
    else if (e.key === 'End') active = last;
    else if (e.key === 'Enter' || e.key === ' ') pick(active);
    else return;
    e.preventDefault();
  }
</script>

{#if items.length === 0}
  <p class="empty">{emptyText}</p>
{:else}
  <ul
    role="listbox"
    aria-label={label}
    tabindex="0"
    aria-activedescendant="{uid}-{active}"
    onkeydown={keydown}
  >
    {#each items as item, i (item.id)}
      <li
        id="{uid}-{i}"
        role="option"
        aria-selected={item.id === selected}
        aria-disabled={item.disabled}
        class={{ active: i === active }}
        onclick={() => pick(i)}
        onkeydown={() => {}}
      >
        <span>{item.label}</span>
        {#if item.detail}<span class="detail">{item.detail}</span>{/if}
      </li>
    {/each}
  </ul>
{/if}

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    max-block-size: 220px;
    overflow-y: auto;
    border-radius: 6px;
  }
  ul:focus-visible {
    outline: 2px solid var(--glass-focus);
    outline-offset: 2px;
  }
  li {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    padding: 6px 8px;
    border-radius: 4px;
    cursor: pointer;
  }
  ul:focus-visible li.active {
    box-shadow: inset 0 0 0 1px var(--glass-focus);
  }
  li[aria-selected='true'] {
    background: rgba(86, 180, 233, 0.22);
  }
  li[aria-selected='true'] span:first-child::before {
    content: '✓ ';
  }
  li[aria-disabled='true'] {
    color: var(--text-disabled);
    cursor: default;
  }
  .detail,
  .empty {
    color: var(--text-secondary);
    font-size: 13px;
  }
  .empty {
    margin: 0;
  }
</style>
