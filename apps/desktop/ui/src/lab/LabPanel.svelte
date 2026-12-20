<!--
  The chemistry lab: pick an experiment, run it, read the instruments, and
  see each reaction's equation with its working. The bench itself is drawn
  by the app beside this column, in pixel art.
-->
<script lang="ts">
  import Panel from '../glass/Panel.svelte';
  import Button from '../glass/Button.svelte';
  import Toolbar from '../glass/Toolbar.svelte';
  import { call, on, type LabControl, type LabExperiment, type LabSummary } from '../world/bridge';
  import { t, tnum } from '../i18n/lang.svelte';

  let {
    initial,
    list = [],
    onerror,
    onwork = () => {},
  }: {
    initial: LabSummary | null;
    list?: LabExperiment[];
    onerror: (message: string) => void;
    onwork?: (equation: string) => void;
  } = $props();

  let experiments = $state<LabExperiment[]>([]);
  $effect(() => {
    if (list.length) experiments = list;
  });
  let lab = $state<LabSummary | null>(null);
  let showWorking = $state(false);
  // The list shows until an experiment is open, then folds away.
  let choosing = $state(false);
  const SPEEDS = [1, 4, 16];

  $effect(() => {
    lab = initial;
  });

  $effect(() => {
    void call('lab_list').then((l) => {
      if (l) experiments = l;
    });
    return on('lab', (s) => (lab = s));
  });

  async function open(id: string) {
    try {
      lab = (await call('lab_open', { id })) ?? lab;
      localStorage.setItem('lab', id);
      choosing = false;
    } catch (e) {
      onerror(String(e));
    }
  }

  async function control(c: LabControl) {
    try {
      lab = (await call('lab_control', c)) ?? lab;
    } catch (e) {
      onerror(String(e));
    }
  }

  const levelName = (n: number) => t(n >= 3 ? 'lab.level_model' : n === 2 ? 'lab.level_calculate' : 'lab.level_observe');
  const value = (v: number, digits: number) => tnum(v, digits);
  // Three significant figures, as the working shows them.
  const sig = (v: number) => {
    if (v === 0) return tnum(0, 0);
    const decimals = Math.max(0, 2 - Math.floor(Math.log10(Math.abs(v))));
    return tnum(Number(v.toPrecision(3)), decimals);
  };
</script>

<div class="column">
  <Panel title={t('lab.experiments')}>
    {#if lab && !choosing}
      <div class="current">
        <span>{lab.title}</span>
        <Button small onclick={() => (choosing = true)}>{t('lab.change')}</Button>
      </div>
    {:else}
      <ul class="experiments">
        {#each experiments as e (e.id)}
          <li>
            <Button small pressed={lab?.id === e.id} onclick={() => open(e.id)}>{e.title}</Button>
            <span class="level">{levelName(e.level)}</span>
          </li>
        {/each}
      </ul>
    {/if}
  </Panel>

  {#if lab}
    <Panel title={lab.title}>
      <p class="question">{lab.question}</p>
      <Toolbar label={t('lab.controls')}>
        <Button primary pressed={lab.running} onclick={() => control({ running: !lab!.running })}>
          {lab.running ? t('lab.pause') : t('lab.run')}
        </Button>
        {#each SPEEDS as s (s)}
          <Button pressed={lab.speed === s} onclick={() => control({ speed: s })}>{t('lab.speed', { n: s })}</Button>
        {/each}
        <Button onclick={() => control({ reset: true })}>{t('lab.reset')}</Button>
      </Toolbar>
      {#if lab.power !== null || lab.tap !== null}
        <div class="switches">
          {#if lab.power !== null}
            <Button pressed={lab.power} onclick={() => control({ power: !lab!.power })}>{lab.power ? t('lab.power_on') : t('lab.power_off')}</Button>
          {/if}
          {#if lab.tap !== null}
            <Button pressed={lab.tap} onclick={() => control({ tap: !lab!.tap })}>{lab.tap ? t('lab.tap_on') : t('lab.tap_off')}</Button>
          {/if}
        </div>
      {/if}
      <p class="figures">{t('lab.time', { s: value(lab.time_s, 1) })}</p>
    </Panel>

    <Panel title={t('lab.readings')}>
      <dl class="readings">
        {#each lab.readings as r, i (i)}
          <dt>{r.label}</dt>
          <dd class="figures">{value(r.value, r.digits)}{r.unit ? ` ${r.unit}` : ''}</dd>
        {/each}
      </dl>
    </Panel>

    <Panel title={t('lab.reacted')}>
      {#if lab.reactions.length === 0}
        <p class="hint">{t('lab.nothing_yet')}</p>
      {:else}
        <ul class="reactions">
          {#each lab.reactions as r (r.name)}
            <li>
              <div class="equation-row">
                <p class="equation">{r.equation}</p>
                <Button small onclick={() => onwork(r.equation)}>{t('lab.work_it_out')}</Button>
              </div>
              <p class="figures">
                {t('lab.reaction_line', { runs: r.runs, mol: sig(r.mol) })}{Math.abs(r.heat_kj) > 1e-9
                  ? `, ${t(r.heat_kj < 0 ? 'lab.heat_out' : 'lab.heat_in', { kj: sig(Math.abs(r.heat_kj)) })}`
                  : ''}
              </p>
            </li>
          {/each}
        </ul>
        <Button pressed={showWorking} onclick={() => (showWorking = !showWorking)}>{t('lab.working')}</Button>
        {#if showWorking}
          <pre class="working">{lab.working.join('\n')}</pre>
        {/if}
      {/if}
    </Panel>
  {/if}
</div>

<style>
  .column {
    display: flex;
    flex-direction: column;
    gap: 12px;
    max-block-size: calc(100vh - 112px);
    overflow-y: auto;
    pointer-events: auto;
  }
  .experiments,
  .reactions {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 6px;
  }
  .current {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .equation-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .experiments li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .level,
  .hint {
    color: var(--text-secondary);
    font-size: 13px;
  }
  .question {
    margin-block: 0 8px;
  }
  .switches {
    display: flex;
    gap: 8px;
    margin-block-start: 8px;
  }
  .readings {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 4px 12px;
    margin: 0;
  }
  .readings dd {
    margin: 0;
    text-align: end;
  }
  .equation {
    margin: 0;
    font-weight: 600;
  }
  .reactions p.figures {
    margin: 0;
    color: var(--text-secondary);
    font-size: 13px;
  }
  .working {
    white-space: pre-wrap;
    font: inherit;
    font-size: 13px;
    margin-block: 8px 0;
  }
</style>
