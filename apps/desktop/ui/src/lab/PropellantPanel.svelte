<!--
  The propellant workshop: pick a fuel and an oxidiser from the lab's
  shelves, set the mixture, and read what the test stand's estimate gives
  (flame temperature, exhaust, specific impulse), beside what the game's full
  tables say where it has them. A mix can be kept under a name and burned in
  the builder. The substance editor adds a fuel or oxidiser of your own.
-->
<script lang="ts">
  import Panel from '../glass/Panel.svelte';
  import Button from '../glass/Button.svelte';
  import { call, type LabPropellantInfo, type PropellantReport, type Shelf } from '../world/bridge';
  import { t, tnum } from '../i18n/lang.svelte';

  let {
    initialShelf = null,
    initialReport = null,
    onerror,
    onkept = () => {},
  }: {
    initialShelf?: Shelf | null;
    initialReport?: PropellantReport | null;
    onerror: (message: string) => void;
    onkept?: (list: LabPropellantInfo[]) => void;
  } = $props();

  let shelf = $state<Shelf | null>(null);
  let report = $state<PropellantReport | null>(null);
  let fuel = $state(localStorage.getItem('workshop.fuel') ?? 'ethanol');
  let oxidiser = $state(localStorage.getItem('workshop.oxidiser') ?? 'liquid_oxygen');
  let mixture = $state<number | null>(null);
  let name = $state('');
  let kept = $state('');
  let showWorking = $state(false);
  let editing = $state(false);
  let draft = $state({ name: '', formula: '', state: 'l', dhf_kj_mol: 0, density_kg_m3: 1000, role: 'fuel' });

  $effect(() => {
    if (initialShelf) shelf = initialShelf;
    if (initialReport) report = initialReport;
  });

  $effect(() => {
    void call('shelf').then((s) => {
      if (s) shelf = s;
    });
  });

  async function estimate(of: number | null) {
    try {
      const r = await call('propellant_estimate', { fuel, oxidiser, ...(of === null ? {} : { mixture_ratio: of }) });
      if (r) {
        report = r;
        mixture = r.mixture_ratio;
      }
      localStorage.setItem('workshop.fuel', fuel);
      localStorage.setItem('workshop.oxidiser', oxidiser);
    } catch (e) {
      report = null;
      onerror(String(e));
    }
  }

  // A new fuel or oxidiser starts again at its usual mixture.
  $effect(() => {
    void fuel;
    void oxidiser;
    if (shelf) void estimate(null);
  });

  async function keep() {
    if (!report || mixture === null) return;
    try {
      const list = await call('propellant_keep', { fuel, oxidiser, mixture_ratio: mixture, name });
      if (list) onkept(list);
      kept = name.trim();
      name = '';
    } catch (e) {
      onerror(String(e));
    }
  }

  async function addSubstance() {
    try {
      const s = await call('substance_add', { ...draft, dhf_kj_mol: Number(draft.dhf_kj_mol), density_kg_m3: Number(draft.density_kg_m3) });
      if (s) shelf = s;
      editing = false;
      draft = { name: '', formula: '', state: 'l', dhf_kj_mol: 0, density_kg_m3: 1000, role: draft.role };
    } catch (e) {
      onerror(String(e));
    }
  }

  const k = (v: number) => tnum(Math.round(v));
  const pct = (v: number) => `${tnum(v * 100, v < 0.1 ? 1 : 0)} %`;
  const label = (s: { name: string; formula: string; own: boolean; measured: boolean }) =>
    `${s.name} (${s.formula})${s.own ? ` · ${t('workshop.own')}` : !s.measured ? ` · ${t('workshop.approx')}` : ''}`;
</script>

<div class="column">
  <Panel title={t('workshop.title')}>
    <label class="field">
      <span>{t('workshop.fuel')}</span>
      <select bind:value={fuel}>
        {#each shelf?.fuels ?? [] as s (s.id)}<option value={s.id}>{label(s)}</option>{/each}
      </select>
    </label>
    <label class="field">
      <span>{t('workshop.oxidiser')}</span>
      <select bind:value={oxidiser}>
        {#each shelf?.oxidisers ?? [] as s (s.id)}<option value={s.id}>{label(s)}</option>{/each}
      </select>
    </label>
    {#if report}
      <label class="field">
        <span>{t('workshop.mixture', { of: tnum(report.mixture_ratio, 2), st: tnum(report.stoichiometric_ratio, 2) })}</span>
        <input
          type="range"
          min={report.min_ratio}
          max={report.max_ratio}
          step={(report.max_ratio - report.min_ratio) / 70}
          value={report.mixture_ratio}
          onchange={(e) => estimate(Number((e.target as HTMLInputElement).value))}
        />
      </label>
      <p class="hint">{t('workshop.mixture_hint')}</p>
    {/if}
  </Panel>

  <Panel title={t('workshop.keep')}>
    <label class="field">
      <span>{t('workshop.name')}</span>
      <input bind:value={name} maxlength="40" placeholder={report ? `${report.fuel} + ${report.oxidiser}` : ''} />
    </label>
    <div class="row">
      <Button primary disabled={!report || name.trim() === ''} onclick={keep}>{t('workshop.keep_button')}</Button>
    </div>
    {#if kept}<p class="hint">{t('workshop.kept', { name: kept })}</p>{/if}
  </Panel>

  <Panel title={t('workshop.editor')}>
    {#if !editing}
      <p class="hint">{t('workshop.editor_hint')}</p>
      <Button onclick={() => (editing = true)}>{t('workshop.add')}</Button>
    {:else}
      <label class="field"><span>{t('workshop.sub_name')}</span><input bind:value={draft.name} maxlength="40" /></label>
      <label class="field"><span>{t('workshop.formula')}</span><input bind:value={draft.formula} placeholder="C3H7OH" /></label>
      <div class="pair">
        <label class="field">
          <span>{t('workshop.state')}</span>
          <select bind:value={draft.state}>
            <option value="s">{t('workshop.solid')}</option>
            <option value="l">{t('workshop.liquid')}</option>
            <option value="g">{t('workshop.gas')}</option>
          </select>
        </label>
        <label class="field">
          <span>{t('workshop.role')}</span>
          <select bind:value={draft.role}>
            <option value="fuel">{t('workshop.fuel')}</option>
            <option value="oxidiser">{t('workshop.oxidiser')}</option>
          </select>
        </label>
      </div>
      <div class="pair">
        <label class="field"><span>{t('workshop.dhf')}</span><input type="number" step="0.1" bind:value={draft.dhf_kj_mol} /></label>
        <label class="field"><span>{t('workshop.density')}</span><input type="number" step="1" min="1" bind:value={draft.density_kg_m3} /></label>
      </div>
      <div class="row">
        <Button primary disabled={draft.name.trim() === '' || draft.formula.trim() === ''} onclick={addSubstance}>{t('workshop.add_button')}</Button>
        <Button onclick={() => (editing = false)}>{t('common.cancel')}</Button>
      </div>
    {/if}
  </Panel>
</div>

{#if report}
  <div class="results">
    <Panel title={t('workshop.stand', { fuel: report.fuel, oxidiser: report.oxidiser })}>
      <table class="figures">
        <thead>
          <tr><th></th><th>{t('workshop.estimate')}</th>{#if report.stand}<th>{t('workshop.tables')}</th>{/if}</tr>
        </thead>
        <tbody>
          <tr>
            <th>{t('workshop.flame')}</th><td>{k(report.flame_k)} K</td>
            {#if report.stand}<td>{k(report.stand.flame_k)} K</td>{/if}
          </tr>
          <tr>
            <th>{t('workshop.isp_vac')}</th><td>{k(report.isp_vacuum_s)} s</td>
            {#if report.stand}<td>{k(report.stand.isp_vacuum_s)} s</td>{/if}
          </tr>
          <tr>
            <th>{t('workshop.isp_sl')}</th><td>{k(report.isp_sea_level_s)} s</td>
            {#if report.stand}<td>{k(report.stand.isp_sea_level_s)} s</td>{/if}
          </tr>
          <tr><th>{t('workshop.molar_mass')}</th><td>{tnum(report.molar_mass, 1)} g/mol</td>{#if report.stand}<td></td>{/if}</tr>
        </tbody>
      </table>
      <p class="hint">
        {report.stand ? t('workshop.compare_hint') : t('workshop.no_tables')}
        {report.measured ? '' : ` ${t('workshop.not_measured')}`}
      </p>
      <h3>{t('workshop.exhaust')}</h3>
      <ul class="exhaust">
        {#each report.exhaust as x (x.formula)}
          <li><span class="figures">{x.formula}</span><span class="figures share">{pct(x.share)}</span><span class="track"><span class="bar" style:inline-size={`${Math.max(2, x.share * 100)}%`}></span></span></li>
        {/each}
      </ul>
      <Button pressed={showWorking} onclick={() => (showWorking = !showWorking)}>{t('lab.working')}</Button>
      {#if showWorking}
        <pre class="working">{report.working.join('\n')}</pre>
      {/if}
    </Panel>
  </div>
{/if}

<style>
  .column {
    display: flex;
    flex-direction: column;
    gap: 12px;
    max-block-size: calc(100vh - 112px);
    overflow-y: auto;
    pointer-events: auto;
  }
  .results {
    position: fixed;
    top: 96px;
    left: 380px;
    right: 16px;
    max-block-size: calc(100vh - 112px);
    overflow-y: auto;
    pointer-events: auto;
  }
  .field {
    display: grid;
    gap: 2px;
    margin-block-start: 8px;
    font-size: 13px;
  }
  .field span,
  .hint {
    color: var(--text-secondary);
  }
  .hint {
    font-size: 13px;
    margin: 8px 0 0;
  }
  .row {
    display: flex;
    gap: 8px;
    margin-block-start: 10px;
  }
  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  input,
  select {
    font: inherit;
    color: inherit;
    background: var(--surface-inset);
    border: 1px solid var(--glass-edge);
    border-radius: 6px;
    padding: 4px 8px;
    min-inline-size: 0;
  }
  select option {
    color: var(--text-solid-primary);
  }
  input[type='range'] {
    padding: 0;
    accent-color: var(--accent-sky-blue);
  }
  input:focus-visible,
  select:focus-visible {
    outline: 2px solid var(--glass-focus);
    outline-offset: 2px;
  }
  table {
    border-collapse: collapse;
    inline-size: 100%;
  }
  th,
  td {
    text-align: end;
    padding: 4px 8px;
  }
  tbody th,
  thead th:first-child {
    text-align: start;
    font-weight: 400;
    color: var(--text-secondary);
  }
  thead th {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-secondary);
  }
  h3 {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-secondary);
    margin: 14px 0 6px;
  }
  .exhaust {
    list-style: none;
    margin: 0 0 10px;
    padding: 0;
    display: grid;
    gap: 4px;
  }
  .exhaust li {
    display: grid;
    grid-template-columns: 4rem 4rem 1fr;
    align-items: center;
    gap: 8px;
  }
  .share {
    text-align: end;
  }
  .bar {
    display: block;
    block-size: 8px;
    border-radius: 4px;
    background: var(--accent-sky-blue);
  }
  .figures {
    font-variant-numeric: tabular-nums;
  }
  .working {
    white-space: pre-wrap;
    font-size: 13px;
    margin: 8px 0 0;
  }
</style>
