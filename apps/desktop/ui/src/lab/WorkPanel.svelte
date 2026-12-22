<!--
  The lab's "Work it out" bench. Amounts (Calculate): balance an equation,
  give the reactants' masses, and see the limiting reactant, what is used,
  left over and made, the heat, gas volumes and the yield. Equilibrium and
  Cells (Model): a gas equilibrium at a temperature and pressure, and a cell
  from two half-cells. Every result shows its working.
-->
<script lang="ts">
  import Panel from '../glass/Panel.svelte';
  import Button from '../glass/Button.svelte';
  import Toolbar from '../glass/Toolbar.svelte';
  import {
    call,
    type AmountsResult,
    type BalanceResult,
    type CellResult,
    type EquilibriumResult,
    type HalfCellInfo,
  } from '../world/bridge';
  import { t, tnum } from '../i18n/lang.svelte';

  type Tab = 'amounts' | 'equilibrium' | 'cells';

  let {
    equation: given = '',
    initialTab = 'amounts',
    fixture = null,
    onerror,
  }: {
    equation?: string;
    initialTab?: Tab;
    /** Results to show without the app (the gallery). */
    fixture?: {
      read: BalanceResult;
      grams: number[];
      actual_g: number;
      amounts: AmountsResult;
      equilibrium: EquilibriumResult;
      cell: CellResult;
      halves: HalfCellInfo[];
    } | null;
    onerror: (message: string) => void;
  } = $props();

  let tab = $state<Tab>('amounts');
  let equation = $state('CH4 + O2 -> CO2 + H2O');
  let read = $state<BalanceResult | null>(null);
  let grams = $state<number[]>([]);
  let actual = $state<number | null>(null);
  let amounts = $state<AmountsResult | null>(null);

  let gasEquation = $state('N2O4(g) -> 2 NO2(g)');
  let initial = $state<number[]>([1, 0]);
  let temperature = $state(298);
  let pressureKpa = $state(101.3);
  let eqm = $state<EquilibriumResult | null>(null);

  let halves = $state<HalfCellInfo[]>([]);
  let cellA = $state('zn');
  let cellB = $state('cu');
  let q = $state(1);
  let cellResult = $state<CellResult | null>(null);

  let showWorking = $state(false);

  // What each tab has worked out once on opening (not state: an error must
  // not make the tab try again and again).
  const tried = { amounts: false, equilibrium: false, cells: false };

  $effect(() => {
    tab = initialTab;
    if (given) {
      equation = given;
      read = null;
      tried.amounts = false;
    }
  });

  $effect(() => {
    if (!fixture) return;
    read = fixture.read;
    grams = fixture.grams;
    actual = fixture.actual_g;
    amounts = fixture.amounts;
    eqm = fixture.equilibrium;
    cellResult = fixture.cell;
    halves = fixture.halves;
  });

  $effect(() => {
    void call('half_cells').then((h) => {
      if (h) halves = h;
    });
  });

  async function readEquation(fix: boolean) {
    try {
      const r = await call('balance_equation', { equation, fix });
      if (!r) return;
      read = r;
      if (fix) equation = r.text;
      if (grams.length !== r.reactants.length) grams = r.reactants.map(() => 10);
      amounts = null;
    } catch (e) {
      read = null;
      onerror(String(e));
    }
  }

  async function workAmounts() {
    try {
      amounts =
        (await call('work_amounts', {
          equation,
          grams: grams.map(Number),
          ...(actual ? { actual_g: Number(actual) } : {}),
        })) ?? amounts;
    } catch (e) {
      onerror(String(e));
    }
  }

  async function workEquilibrium() {
    try {
      eqm =
        (await call('work_equilibrium', {
          equation: gasEquation,
          initial: initial.map(Number),
          temperature_k: Number(temperature),
          pressure_pa: Number(pressureKpa) * 1000,
        })) ?? eqm;
    } catch (e) {
      onerror(String(e));
    }
  }

  async function readGas() {
    try {
      const r = await call('balance_equation', { equation: gasEquation });
      if (r && initial.length !== r.reactants.length + r.products.length) {
        initial = [...r.reactants.map(() => 1), ...r.products.map(() => 0)];
      }
      await workEquilibrium();
    } catch (e) {
      onerror(String(e));
    }
  }

  async function workCell() {
    try {
      cellResult = (await call('work_cell', { a: cellA, b: cellB, q: Number(q), temperature_k: 298.15 })) ?? cellResult;
    } catch (e) {
      onerror(String(e));
    }
  }

  // Read the equation when it arrives from the bench or the tab opens.
  $effect(() => {
    if (tried[tab]) return;
    tried[tab] = true;
    if (tab === 'amounts') void readEquation(false);
    if (tab === 'equilibrium') void readGas();
    if (tab === 'cells') void workCell();
  });

  const sig = (v: number) => {
    if (!Number.isFinite(v) || v === 0) return tnum(0, 0);
    const decimals = Math.max(0, 2 - Math.floor(Math.log10(Math.abs(v))));
    return tnum(Number(v.toPrecision(3)), Math.min(decimals, 6));
  };
  const symbol = (id: string) => id.charAt(0).toUpperCase() + id.slice(1);
  const k = (lnK: number) => (Math.abs(lnK) < 690 ? sig(Math.exp(lnK)) : `e^${tnum(lnK, 0)}`);
  const working = $derived(
    tab === 'amounts' ? amounts?.working : tab === 'equilibrium' ? eqm?.working : cellResult?.working,
  );
</script>

<div class="column">
  <Panel title={t('work.title')}>
    <Toolbar label={t('work.kinds')}>
      <Button small pressed={tab === 'amounts'} onclick={() => (tab = 'amounts')}>{t('work.amounts')}</Button>
      <Button small pressed={tab === 'equilibrium'} onclick={() => (tab = 'equilibrium')}>{t('work.equilibrium')}</Button>
      <Button small pressed={tab === 'cells'} onclick={() => (tab = 'cells')}>{t('work.cells')}</Button>
    </Toolbar>

    {#if tab === 'amounts'}
      <label class="field">
        <span>{t('work.equation')}</span>
        <input bind:value={equation} onchange={() => readEquation(false)} spellcheck="false" />
      </label>
      {#if read}
        <p class={['hint', { warn: !read.balanced }]}>
          {read.balanced ? t('work.balanced', { text: read.text }) : t('work.not_balanced', { why: read.imbalance.join('; ') })}
        </p>
        {#if !read.balanced}
          <div class="row"><Button onclick={() => readEquation(true)}>{t('work.balance')}</Button></div>
        {:else}
          {#each read.reactants as f, i (f + i)}
            <label class="field inline">
              <span>{t('work.mass_of', { formula: f })}</span>
              <input type="number" min="0" step="any" bind:value={grams[i]} />
            </label>
          {/each}
          <label class="field inline">
            <span>{t('work.actual', { formula: read.products[0] })}</span>
            <input type="number" min="0" step="any" bind:value={actual} placeholder={t('work.optional')} />
          </label>
          <div class="row"><Button primary onclick={workAmounts}>{t('work.go')}</Button></div>
        {/if}
      {/if}
    {:else if tab === 'equilibrium'}
      <label class="field">
        <span>{t('work.gas_equation')}</span>
        <input bind:value={gasEquation} onchange={readGas} spellcheck="false" />
      </label>
      {#each eqm?.names ?? [] as n, i (n + i)}
        <label class="field inline">
          <span>{t('work.start_mol', { formula: n })}</span>
          <input type="number" min="0" step="any" bind:value={initial[i]} onchange={workEquilibrium} />
        </label>
      {/each}
      <label class="field">
        <span>{t('work.temperature', { k: temperature, c: Math.round(temperature - 273.15) })}</span>
        <input type="range" min="200" max="1500" step="10" bind:value={temperature} onchange={workEquilibrium} />
      </label>
      <label class="field inline">
        <span>{t('work.pressure')}</span>
        <input type="number" min="1" step="any" bind:value={pressureKpa} onchange={workEquilibrium} />
      </label>
    {:else}
      <label class="field">
        <span>{t('work.half_a')}</span>
        <select bind:value={cellA} onchange={workCell}>
          {#each halves as h (h.id)}<option value={h.id}>{h.reaction} ({tnum(h.e0_v, 2)} V)</option>{/each}
        </select>
      </label>
      <label class="field">
        <span>{t('work.half_b')}</span>
        <select bind:value={cellB} onchange={workCell}>
          {#each halves as h (h.id)}<option value={h.id}>{h.reaction} ({tnum(h.e0_v, 2)} V)</option>{/each}
        </select>
      </label>
      <label class="field inline">
        <span>{t('work.quotient')}</span>
        <input type="number" min="0.000001" step="any" bind:value={q} onchange={workCell} />
      </label>
      <p class="hint">{t('work.quotient_hint')}</p>
    {/if}
  </Panel>
</div>

<div class="results">
  {#if tab === 'amounts' && amounts}
    <Panel title={amounts.equation}>
      <p class="lead">{t('work.limiting', { formula: amounts.limiting, runs: sig(amounts.extent_mol) })}</p>
      <table class="figures">
        <thead><tr><th></th><th>{t('work.mol')}</th><th>{t('work.grams')}</th><th>{t('work.litres')}</th></tr></thead>
        {#each [['work.used', amounts.used], ['work.left', amounts.left_over], ['work.made', amounts.made]] as const as [key, lines] (key)}
          {#if lines.length}
            <tbody>
              <tr class="group"><th colspan="4">{t(key)}</th></tr>
              {#each lines as l (l.formula)}
                <tr><th>{l.formula}</th><td>{sig(l.mol)}</td><td>{sig(l.grams)}</td><td>{l.litres === null ? '' : sig(l.litres)}</td></tr>
              {/each}
            </tbody>
          {/if}
        {/each}
      </table>
      {#if amounts.heat_kj !== null}
        <p>{t(amounts.heat_kj < 0 ? 'work.heat_out' : 'work.heat_in', { kj: sig(Math.abs(amounts.heat_kj)) })}</p>
      {/if}
      {#if amounts.yield_fraction !== null}
        <p>{t('work.yield', { pct: tnum(amounts.yield_fraction * 100, 1) })}</p>
      {/if}
    </Panel>
  {:else if tab === 'equilibrium' && eqm}
    <Panel title={eqm.equation}>
      <table class="figures pairs">
        <tbody>
          <tr><th>ΔH</th><td>{sig(eqm.dh_kj)} kJ</td><th>ΔS</th><td>{sig(eqm.ds_j_k)} J/K</td></tr>
          <tr><th>ΔG</th><td>{sig(eqm.dg_kj)} kJ</td><th>K</th><td>{k(eqm.ln_k)}</td></tr>
        </tbody>
      </table>
      <ul class="bars">
        {#each eqm.names as n, i (n + i)}
          <li>
            <span class="figures">{n}</span><span class="figures num">{sig(eqm.moles[i])} mol</span>
            <span class="track"><span class="bar" style:inline-size={`${Math.max(1, eqm.mole_fractions[i] * 100)}%`}></span></span>
          </li>
        {/each}
      </ul>
      <p>{t('work.hotter', { shift: eqm.hotter })}</p>
    </Panel>
  {:else if tab === 'cells' && cellResult}
    <Panel title={t('work.cell_title', { cathode: symbol(cellResult.cathode), anode: symbol(cellResult.anode) })}>
      <table class="figures pairs">
        <tbody>
          <tr><th>E°</th><td>{tnum(cellResult.e0_v, 2)} V</td><th>E</th><td>{tnum(cellResult.e_v, 3)} V</td></tr>
          <tr><th>{t('work.electrons')}</th><td>{cellResult.electrons}</td><th>ΔG</th><td>{sig(cellResult.dg_kj)} kJ</td></tr>
        </tbody>
      </table>
      <p>{cellResult.dg_kj < 0 ? t('work.cell_runs') : t('work.cell_needs')}</p>
    </Panel>
  {/if}
  {#if working?.length}
    <div class="working-panel">
      <Panel title={t('work.working_title')}>
        <Button pressed={showWorking} onclick={() => (showWorking = !showWorking)}>{t('lab.working')}</Button>
        {#if showWorking}<pre class="working">{working.join('\n')}</pre>{/if}
      </Panel>
    </div>
  {/if}
</div>

<style>
  .column {
    display: flex;
    flex-direction: column;
    gap: 12px;
    max-block-size: calc(100vh - 160px);
    overflow-y: auto;
    pointer-events: auto;
  }
  .results {
    position: fixed;
    top: 96px;
    left: 380px;
    right: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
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
  .field.inline {
    grid-template-columns: 1fr 7rem;
    align-items: center;
  }
  .field span,
  .hint {
    color: var(--text-secondary);
  }
  .hint {
    font-size: 13px;
    margin: 8px 0 0;
  }
  .hint.warn {
    color: var(--status-warning);
  }
  .lead {
    margin: 0 0 8px;
  }
  .row {
    display: flex;
    gap: 8px;
    margin-block-start: 10px;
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
    padding: 3px 8px;
  }
  tbody th {
    text-align: start;
    font-weight: 400;
    color: var(--text-secondary);
  }
  thead th {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-secondary);
  }
  table.pairs {
    inline-size: auto;
  }
  table.pairs td {
    padding-inline-end: 32px;
  }
  tr.group th {
    font-weight: 600;
    padding-block-start: 8px;
  }
  .figures {
    font-variant-numeric: tabular-nums;
  }
  .bars {
    list-style: none;
    margin: 12px 0;
    padding: 0;
    display: grid;
    gap: 4px;
  }
  .bars li {
    display: grid;
    grid-template-columns: 5rem 7rem 1fr;
    align-items: center;
    gap: 8px;
  }
  .num {
    text-align: end;
  }
  .bar {
    display: block;
    block-size: 8px;
    border-radius: 4px;
    background: var(--accent-sky-blue);
  }
  .working {
    white-space: pre-wrap;
    font-size: 13px;
    margin: 8px 0 0;
  }
</style>
