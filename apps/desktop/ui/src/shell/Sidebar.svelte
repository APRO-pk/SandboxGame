<!--
  The sidebar: every place in the app, grouped by what you do there, with
  the one you are in marked. Folds to icons (Ctrl+B). A place the teacher
  switched off stays listed, disabled, and says why.
-->
<script lang="ts">
  import Icon from './Icon.svelte';
  import { t } from '../i18n/lang.svelte';

  export type NavItem = {
    id: string;
    label: string;
    icon: string;
    /** One line on what the place is for. */
    about: string;
    keys?: string;
    active: boolean;
    disabled?: boolean;
    why?: string;
    badge?: string;
    run: () => void;
  };

  let {
    groups,
    footer,
    collapsed,
    ontoggle,
  }: { groups: { label: string; items: NavItem[] }[]; footer: NavItem[]; collapsed: boolean; ontoggle: () => void } = $props();
</script>

{#snippet item(it: NavItem)}
  <li>
    <button
      type="button"
      class={['nav-item', { active: it.active }]}
      aria-current={it.active ? 'page' : undefined}
      aria-label={collapsed ? it.label : undefined}
      disabled={it.disabled}
      title={collapsed ? `${it.label}${it.keys ? ` (${it.keys})` : ''} — ${it.disabled && it.why ? it.why : it.about}` : it.disabled && it.why ? it.why : it.about}
      onclick={it.run}
    >
      <Icon name={it.icon} />
      {#if !collapsed}
        <span class="label">{it.label}</span>
        {#if it.badge}<span class="badge">{it.badge}</span>{:else if it.keys}<kbd>{it.keys}</kbd>{/if}
      {:else if it.badge}
        <span class="dot" aria-hidden="true"></span>
      {/if}
    </button>
  </li>
{/snippet}

<nav class={['sidebar', 'chrome', { collapsed }]} aria-label={t('shell.places')}>
  <div class="groups">
    {#each groups as g (g.label)}
      <section>
        {#if !collapsed}<h2>{g.label}</h2>{:else}<div class="rule" aria-hidden="true"></div>{/if}
        <ul>{#each g.items as it (it.id)}{@render item(it)}{/each}</ul>
      </section>
    {/each}
  </div>
  <ul class="foot">
    {#each footer as it (it.id)}{@render item(it)}{/each}
    <li>
      <button type="button" class="nav-item fold" aria-label={collapsed ? t('shell.expand_nav') : t('shell.collapse_nav')} aria-expanded={!collapsed} title="Ctrl+B" onclick={ontoggle}>
        <Icon name={collapsed ? 'expand' : 'collapse'} />
        {#if !collapsed}<span class="label">{t('shell.collapse_nav')}</span><kbd>Ctrl+B</kbd>{/if}
      </button>
    </li>
  </ul>
</nav>

<style>
  .sidebar {
    grid-area: nav;
    pointer-events: auto;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 8px;
    min-block-size: 0;
    padding: 8px;
    background: var(--glass-panel);
    box-shadow: inset -1px 0 0 0 var(--glass-edge);
    overflow-y: auto;
    overflow-x: hidden;
  }
  h2 {
    margin: 10px 8px 4px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text-secondary);
  }
  .rule { block-size: 1px; margin: 8px 6px; background: var(--glass-edge); }
  section:first-child .rule { display: none; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; }
  .nav-item {
    position: relative;
    inline-size: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 7px 8px;
    font: inherit;
    font-size: 14px;
    color: var(--text-secondary);
    background: transparent;
    border: 0;
    border-radius: 6px;
    cursor: pointer;
    text-align: start;
  }
  .collapsed .nav-item { justify-content: center; padding: 8px 0; }
  .nav-item:hover:not(:disabled) { background: var(--surface-hover); color: var(--text-primary); }
  .nav-item.active {
    background: var(--surface-selected);
    color: var(--text-primary);
    box-shadow: inset 3px 0 0 0 var(--glass-focus);
  }
  .nav-item:disabled { color: var(--text-disabled); cursor: default; }
  .nav-item:focus-visible { outline: 2px solid var(--glass-focus); outline-offset: -2px; }
  .label { flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  kbd { font: inherit; font-size: 11px; color: var(--text-disabled); }
  .badge {
    font-size: 11px; font-weight: 600; padding: 0 6px; border-radius: 8px;
    color: var(--text-solid-primary); background: var(--status-warning);
  }
  .dot { position: absolute; inset-block-start: 6px; inset-inline-end: 10px; inline-size: 7px; block-size: 7px; border-radius: 50%; background: var(--status-warning); }
  .foot { border-block-start: 1px solid var(--glass-edge); padding-block-start: 8px; }
  .fold { color: var(--text-disabled); }
</style>
