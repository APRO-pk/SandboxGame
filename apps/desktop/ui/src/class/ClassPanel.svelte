<!--
  The student's class panel.
  - Join: the school server's address, the class code and your name.
  - Mission cards from the server or from a pack on a USB stick, each with
    its pixel art, goal, marking, rules and deadline. Start opens the
    builder under the mission's rules.
  - A flight cut off by a crash or power cut can be resumed or discarded.
  - Runs that could not reach the server wait here and are sent later.
-->
<script lang="ts">
  import Panel from '../glass/Panel.svelte';
  import Button from '../glass/Button.svelte';
  import PixelLoop from '../learn/PixelLoop.svelte';
  import { call, type BuilderState, type ClassState, type MissionCard } from '../world/bridge';
  import { t, tn, tm } from '../i18n/lang.svelte';

  let {
    cls,
    onchange,
    onstart,
    onresume,
    onclose,
  }: {
    cls: ClassState | null;
    onchange: (c: ClassState) => void;
    onstart: (b: BuilderState) => void;
    onresume: () => void;
    onclose: () => void;
  } = $props();

  let server = $state('');
  let code = $state('');
  let name = $state('');
  let path = $state('');
  let busy = $state(false);
  let message = $state('');

  async function run(what: () => Promise<ClassState | null>) {
    busy = true;
    message = '';
    try {
      const next = await what();
      if (next) onchange(next);
    } catch (e) {
      message = tm(String(e));
    } finally {
      busy = false;
    }
  }

  const join = () => run(() => call('join_class', { server: server.trim(), code: code.trim(), name: name.trim() }));
  const refresh = () => run(() => call('refresh_missions'));
  const importPack = () => run(() => call('import_pack', { path }));
  const discard = () => run(() => call('discard_flight'));

  async function start(m: MissionCard) {
    try {
      const b = await call('start_mission', { id: m.id });
      if (b) onstart(b);
      const c = await call('class_state');
      if (c) onchange(c);
    } catch (e) {
      message = tm(String(e));
    }
  }

  async function resume() {
    try {
      await call('resume_flight');
      onresume();
    } catch (e) {
      message = tm(String(e));
    }
  }

  const sceneOf = (m: MissionCard) => (m.goal.toLowerCase().includes('orbit') ? 'orbit' : 'title');
</script>

<Panel title={t('common.class')}>
  {#if cls?.restorable}
    <div class="box" role="alert">
      <p class="figures">{t('class.cut_off', { name: cls.restorable })}</p>
      <div class="actions">
        <Button primary onclick={resume}>{t('class.resume')}</Button>
        <Button onclick={discard}>{t('class.discard')}</Button>
      </div>
    </div>
  {/if}

  {#if cls?.student}
    <p class="figures">{t('class.in', { student: cls.student, class: cls.class_name ?? '' })}</p>
    <div class="actions">
      <Button disabled={busy} onclick={refresh}>{t('class.refresh')}</Button>
    </div>
  {:else}
    <form
      class="join"
      onsubmit={(e) => {
        e.preventDefault();
        void join();
      }}
    >
      <label class="field"><span>{t('common.school_server')}</span><input bind:value={server} placeholder="192.168.1.10" required /></label>
      <label class="field"><span>{t('class.code')}</span><input bind:value={code} maxlength="12" autocapitalize="characters" required /></label>
      <label class="field"><span>{t('class.your_name')}</span><input bind:value={name} maxlength="60" required /></label>
      <div class="actions"><Button primary disabled={busy || !server.trim() || !code.trim() || !name.trim()} onclick={join}>{t('class.join')}</Button></div>
    </form>
  {/if}

  {#if cls && cls.queued > 0}
    <p class="hint" role="status">
      {tn('class.waiting', cls.queued)}
    </p>
  {/if}

  <ul class="cards" aria-label={t('class.missions')}>
    {#each cls?.missions ?? [] as m (m.id)}
      <li class={['card', { active: cls?.active?.id === m.id }]}>
        <PixelLoop scene={sceneOf(m)} width={48} height={27} scale={2} seed={m.art} label={t('mission.art', { title: m.title })} />
        <div>
          <p class="name">{m.title}</p>
          <p class="figures">{tm(m.goal)}. {tm(m.judge)}.</p>
          {#if m.rules.length}<ul class="rules">{#each m.rules as r (r)}<li>{tm(r)}</li>{/each}</ul>{/if}
          <p class="hint">
            {m.deadline ? t('class.by', { date: m.deadline }) : t('class.no_deadline')}
            {m.source === 'pack' ? t('class.from_pack') : ''}
            {m.autopilot ? '' : t('class.by_hand')}
          </p>
          <Button pressed={cls?.active?.id === m.id} onclick={() => start(m)}>
            {cls?.active?.id === m.id ? t('class.started') : t('class.start')}
          </Button>
        </div>
      </li>
    {:else}
      <li class="hint">{t('class.no_missions')}</li>
    {/each}
  </ul>

  <details>
    <summary>{t('class.import_pack')}</summary>
    <label class="field">
      <span>{t('class.pack_path')}</span>
      <input bind:value={path} placeholder="E:\class-9-missions.pack.json" />
    </label>
    <div class="actions"><Button disabled={busy || !path.trim()} onclick={importPack}>{t('common.import')}</Button></div>
    <p class="hint">{t('class.pack_note')}</p>
  </details>

  {#if message}<p class="error" role="alert">{message}</p>{/if}
  <div class="actions"><Button onclick={onclose}>{t('common.close')}</Button></div>
</Panel>

<style>
  .box {
    padding: 8px;
    border: 1px solid var(--status-warning);
    border-radius: 8px;
    margin-block-end: 8px;
  }
  .join {
    display: grid;
  }
  .cards {
    list-style: none;
    margin: 10px 0 0;
    padding: 0;
    display: grid;
    gap: 8px;
  }
  .card {
    display: flex;
    gap: 10px;
    align-items: flex-start;
    padding: 8px;
    border-radius: 8px;
    box-shadow: inset 0 0 0 1px var(--glass-edge);
  }
  .card.active {
    box-shadow: inset 0 0 0 2px var(--glass-focus);
  }
  .name {
    margin: 0;
    font-weight: 600;
  }
  .rules {
    margin: 4px 0 0;
    padding-inline-start: 18px;
    font-size: 13px;
  }
  .figures,
  .hint,
  .error {
    margin: 4px 0;
    font-size: 13px;
  }
  .hint {
    color: var(--text-secondary);
  }
  .error {
    color: var(--status-critical);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-block-start: 8px;
  }
  .field {
    display: grid;
    gap: 2px;
    margin-block-start: 8px;
    font-size: 13px;
  }
  .field span {
    color: var(--text-secondary);
  }
  details {
    margin-block-start: 10px;
    font-size: 13px;
  }
  summary {
    cursor: pointer;
  }
  input {
    font: inherit;
    color: inherit;
    background: rgba(0, 0, 0, 0.25);
    border: 1px solid var(--glass-edge);
    border-radius: 6px;
    padding: 4px 8px;
    min-inline-size: 0;
  }
  input:focus-visible,
  summary:focus-visible {
    outline: 2px solid var(--glass-focus);
    outline-offset: 2px;
  }
</style>
