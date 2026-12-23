<!--
  Home: where every session starts. One obvious next step (Continue), three
  ways to start something new, the depth dial, and a map of the rest of the
  app with a line on what each place is for. It covers only the left of the
  window, so the craft on the pad stays in view.
-->
<script lang="ts">
  import Button from '../glass/Button.svelte';
  import Icon from './Icon.svelte';
  import { t, tid } from '../i18n/lang.svelte';
  import type { Depth } from '../learn/coach';
  import type { ClassState, MissionCard } from '../world/bridge';

  export type Place = { id: string; label: string; icon: string; about: string; disabled?: boolean; why?: string; run: () => void };

  let {
    cont,
    templates,
    crafts,
    cls,
    depth,
    firstTime,
    places,
    ondepth,
    onguided,
    onmission,
    onfree,
    onlab,
    onload,
    onclass,
  }: {
    /** What Continue does, in words, and doing it. */
    cont: { title: string; detail: string; run: () => void };
    templates: string[];
    crafts: string[];
    cls: ClassState | null;
    depth: Depth;
    firstTime: boolean;
    places: Place[];
    ondepth: (d: Depth) => void;
    onguided: () => void;
    onmission: (m: MissionCard) => void;
    onfree: (template: string | null) => void;
    onlab: () => void;
    onload: (craft: string) => void;
    onclass: () => void;
  } = $props();

  let open = $state<'missions' | 'free' | null>(null);
  const toggle = (w: 'missions' | 'free') => (open = open === w ? null : w);
</script>

<div class="home">
  <div class="column">
    <header>
      <h2 class="title">{t('app.name')}</h2>
      <p class="tagline">{t('title.tagline')}</p>
    </header>

    {#if firstTime}
      <div class="first panel" role="note">
        <p><strong>{t('home.first_title')}</strong> {t('home.first_body')}</p>
        <Button primary onclick={onguided}>{t('home.first_go')}</Button>
      </div>
    {/if}

    <button type="button" class="continue" onclick={cont.run}>
      <span class="kicker">{t('home.continue')}</span>
      <span class="what">{cont.title}</span>
      <span class="detail">{cont.detail}</span>
      <span class="go" aria-hidden="true">→</span>
    </button>

    <h2>{t('home.start_new')}</h2>
    <div class="starts">
      <button type="button" class={['start', { open: open === 'missions' }]} aria-expanded={open === 'missions'} onclick={() => toggle('missions')}>
        <Icon name="game" size={22} />
        <span class="name">{t('home.missions')}</span>
        <span class="about">{t('home.missions_about')}</span>
      </button>
      <button type="button" class={['start', { open: open === 'free' }]} aria-expanded={open === 'free'} onclick={() => toggle('free')}>
        <Icon name="build" size={22} />
        <span class="name">{t('home.free')}</span>
        <span class="about">{t('home.free_about')}</span>
      </button>
      <button type="button" class="start" onclick={onlab}>
        <Icon name="lab" size={22} />
        <span class="name">{t('home.lab')}</span>
        <span class="about">{t('home.lab_about')}</span>
      </button>
    </div>

    {#if open === 'missions'}
      <div class="drop panel">
        <ul class="missions">
          <li>
            <div>
              <p class="name">{t('coach.mission')} <span class="tag">{t('home.guided')}</span></p>
              <p class="about">{t('coach.goal')}</p>
            </div>
            <Button primary onclick={onguided}>{t('home.start')}</Button>
          </li>
          {#each cls?.missions ?? [] as m (m.id)}
            <li>
              <div>
                <p class="name">{m.title} <span class="tag">{m.source === 'pack' ? t('home.from_pack') : t('home.from_teacher')}</span></p>
                <p class="about">{m.goal}. {m.judge}.{m.deadline ? ` ${t('class.by', { date: m.deadline })}` : ''}</p>
              </div>
              <Button onclick={() => onmission(m)}>{cls?.active?.id === m.id ? t('home.resume') : t('home.start')}</Button>
            </li>
          {/each}
        </ul>
        {#if !cls?.student}
          <p class="hint">{t('home.join_hint')} <button type="button" class="link" onclick={onclass}>{t('home.join')}</button></p>
        {/if}
      </div>
    {:else if open === 'free'}
      <div class="drop panel">
        <p class="hint">{t('home.free_pick')}</p>
        <div class="row">
          {#each templates as id (id)}
            <Button onclick={() => onfree(id)}>{tid('template', id)}</Button>
          {/each}
          <Button onclick={() => onfree(null)}>{t('home.free_keep')}</Button>
        </div>
        {#if crafts.length}
          <p class="hint">{t('home.saved')}</p>
          <div class="row">
            {#each crafts.slice(0, 6) as c (c)}<Button small onclick={() => onload(c)}>{c}</Button>{/each}
          </div>
        {/if}
      </div>
    {/if}

    <h2>{t('title.depth')}</h2>
    <div class="depth" role="radiogroup" aria-label={t('title.depth')}>
      {#each [['explorer', t('home.depth_explorer'), t('home.depth_explorer_about')], ['standard', t('home.depth_standard'), t('home.depth_standard_about')]] as [id, name, about] (id)}
        <button type="button" role="radio" aria-checked={depth === id} class={{ on: depth === id }} onclick={() => ondepth(id as Depth)}>
          <span class="name">{#if depth === id}<span class="tick" aria-hidden="true">✓ </span>{/if}{name}</span>
          <span class="about">{about}</span>
        </button>
      {/each}
    </div>

    <h2>{t('home.more')}</h2>
    <ul class="places">
      {#each places as p (p.id)}
        <li>
          <button type="button" disabled={p.disabled} title={p.disabled ? p.why : undefined} onclick={p.run}>
            <Icon name={p.icon} />
            <span class="name">{p.label}</span>
            <span class="about">{p.disabled && p.why ? p.why : p.about}</span>
          </button>
        </li>
      {/each}
    </ul>
  </div>
</div>

<style>
  .home {
    position: absolute;
    inset: 0;
    overflow-y: auto;
    pointer-events: auto;
    background: linear-gradient(90deg, var(--surface-scrim-strong) 0%, var(--surface-scrim-strong) 46%, transparent 78%);
  }
  .column {
    box-sizing: border-box;
    inline-size: min(620px, 100%);
    padding: 28px 32px 40px;
    display: grid;
    gap: 12px;
    align-content: start;
  }
  .title { margin: 0; font-size: 34px; font-weight: 600; letter-spacing: 0.01em; text-transform: none; color: var(--text-primary); }
  .tagline { margin: 4px 0 0; color: var(--text-secondary); max-inline-size: 48ch; }
  h2 { margin: 14px 0 0; font-size: 12px; font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-secondary); }
  .first { display: flex; gap: 12px; align-items: center; justify-content: space-between; padding: 10px 14px; border-radius: 10px; background: var(--glass-panel); box-shadow: inset 0 0 0 1px var(--glass-focus); }
  .first p { margin: 0; font-size: 14px; }
  .first :global(button) { flex: none; white-space: nowrap; }
  button { font: inherit; color: inherit; cursor: pointer; }
  button:focus-visible { outline: 2px solid var(--glass-focus); outline-offset: 2px; }
  .continue {
    position: relative; display: grid; gap: 2px; text-align: start; padding: 16px 48px 16px 18px; border-radius: 10px;
    background: var(--surface-selected); border: 1px solid var(--glass-focus);
  }
  .continue:hover { background: color-mix(in srgb, var(--surface-selected) 100%, var(--surface-hover)); }
  .kicker { font-size: 12px; font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--glass-focus); }
  .what { font-size: 20px; font-weight: 600; }
  .detail { font-size: 13px; color: var(--text-secondary); }
  .go { position: absolute; inset-inline-end: 18px; inset-block-start: 50%; transform: translateY(-50%); font-size: 22px; }
  .starts { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
  .start, .depth button, .places button {
    display: grid; gap: 4px; align-content: start; text-align: start; padding: 12px; border-radius: 10px;
    background: var(--glass-panel); border: 1px solid var(--glass-edge);
  }
  .start:hover, .depth button:hover, .places button:hover:not(:disabled) { background: var(--surface-hover); border-color: var(--text-secondary); }
  .start.open { border-color: var(--glass-focus); }
  .name { font-weight: 600; font-size: 15px; }
  .about { font-size: 13px; color: var(--text-secondary); }
  .drop { padding: 12px 14px; border-radius: 10px; background: var(--glass-panel); box-shadow: inset 0 0 0 1px var(--glass-edge); }
  .missions { list-style: none; margin: 0; padding: 0; display: grid; gap: 10px; }
  .missions li { display: flex; gap: 12px; align-items: center; justify-content: space-between; }
  .missions p { margin: 0; }
  .tag { font-size: 11px; font-weight: 600; color: var(--text-secondary); border: 1px solid var(--glass-edge); border-radius: 4px; padding: 0 5px; margin-inline-start: 4px; }
  .hint { margin: 8px 0 0; font-size: 13px; color: var(--text-secondary); }
  .hint:first-child { margin-block-start: 0; }
  .link { background: none; border: 0; padding: 0; color: var(--glass-focus); text-decoration: underline; }
  .row { display: flex; flex-wrap: wrap; gap: 6px; margin-block-start: 8px; }
  .depth { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .depth button.on { border-color: var(--glass-focus); background: var(--surface-selected); }
  .tick { color: var(--glass-focus); }
  .places { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .places button { inline-size: 100%; grid-template-columns: auto 1fr; column-gap: 10px; }
  .places button :global(.icon) { grid-row: span 2; color: var(--text-secondary); }
  .places button:disabled { color: var(--text-disabled); cursor: default; }
  @media (max-width: 1100px) {
    .home { background: var(--surface-scrim-strong); }
  }
</style>
