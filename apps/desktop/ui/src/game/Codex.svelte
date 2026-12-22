<!-- The codex (pages open as you do things) and badges. -->
<script lang="ts">
  import Frame from '../vehicles/Frame.svelte';
  import type { CodexView } from '../world/bridge';

  let { codex }: { codex: CodexView } = $props();
  // svelte-ignore state_referenced_locally
  let open = $state(codex.pages.find((p) => p.unlocked)?.id ?? codex.pages[0]?.id);
  const page = $derived(codex.pages.find((p) => p.id === open));
  const opened = $derived(codex.pages.filter((p) => p.unlocked).length);
  const earned = $derived(codex.badges.filter((b) => b.earned).length);
</script>

<div class="cols">
  <Frame label={`Codex · ${opened} of ${codex.pages.length} open`}>
    <ul class="pages">
      {#each codex.pages as p (p.id)}
        <li><button type="button" class={['pg', { on: open === p.id, locked: !p.unlocked }]} onclick={() => (open = p.id)}>
          {p.title}<span class="m">{p.topic}</span>
        </button></li>
      {/each}
    </ul>
  </Frame>
  <Frame label={page?.title ?? 'Page'}>
    {#if page?.unlocked}
      <p class="body">{page.body}</p>
      {#if page.formula}<p class="formula">{page.formula}</p>{/if}
    {:else if page}
      <p class="locked-note">Locked. To open it: {page.how}.</p>
    {/if}
  </Frame>
  <Frame label={`Badges · ${earned} of ${codex.badges.length}`}>
    <ul class="badges">
      {#each codex.badges as b (b.id)}
        <li class={{ earned: b.earned }}>
          <span class="mark" aria-hidden="true">{b.earned ? '◆' : '◇'}</span>
          <span class="bt">{b.title}</span>
          <span class="bd">{b.description}</span>
          {#if !b.earned && b.times > 1}<span class="bp">{b.progress} / {b.times}</span>{/if}
        </li>
      {/each}
    </ul>
  </Frame>
</div>

<style>
  .cols { display: grid; grid-template-columns: minmax(220px, 0.8fr) minmax(320px, 1.3fr) minmax(280px, 1fr); gap: 16px; align-items: start; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; max-height: 60vh; overflow: auto; }
  .pg { all: unset; cursor: pointer; display: flex; justify-content: space-between; gap: 8px; width: 100%; box-sizing: border-box; padding: 5px 8px; font-size: 14px; border-left: 2px solid transparent; }
  .pg:hover, .pg:focus-visible { background: var(--surface-row-hover); }
  .pg.on { border-left-color: var(--accent-sky-blue); background: rgba(120, 170, 230, 0.14); }
  .pg.locked { color: var(--text-secondary); }
  .m { font-size: 11px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-secondary); }
  .body { margin: 0; font-size: 14px; line-height: 1.55; max-width: 60ch; }
  .formula { margin: 12px 0 0; font-family: var(--font-mono, monospace); font-size: 14px; color: var(--accent-sky-blue); }
  .locked-note { margin: 0; color: var(--text-secondary); font-size: 14px; }
  .badges { gap: 8px; }
  .badges li { display: grid; grid-template-columns: 18px 1fr auto; column-gap: 8px; color: var(--text-secondary); }
  .badges li.earned { color: var(--text-primary); }
  .mark { grid-row: span 2; color: var(--text-secondary); }
  .earned .mark { color: var(--status-good); }
  .bt { font-weight: 600; font-size: 14px; }
  .bd { grid-column: 2; font-size: 12px; color: var(--text-secondary); }
  .bp { grid-row: 1; grid-column: 3; font-size: 12px; }
</style>
