<!--
  The teacher's side, on solid glass.
  - Connect: the school server's address and the teacher key it printed.
  - Mission builder: a panel beside the launch pad, so the world the
    mission happens in stays in view. "Check it can be done" flies sample
    builds under the mission's rules and laws before anyone is set it.
  - Classes: make a class and read out its code; export its missions as a
    signed pack for a USB stick.
  - Results: a full-screen, nearly opaque dashboard per assignment, with the
    range of designs as small renders of the finished crafts, quiet flags on
    students who are stuck, a CSV export, and any run opened as a replay.
-->
<script lang="ts">
  import Panel from '../glass/Panel.svelte';
  import ClassControls from './ClassControls.svelte';
  import Button from '../glass/Button.svelte';
  import Results from './Results.svelte';
  import { t, tid } from '../i18n/lang.svelte';
  import {
    call,
    type AssignmentRow,
    type CheckResult,
    type Dashboard,
    type DashRow,
    type MissionForm,
    type ReplayInfo,
    type TeacherState,
  } from '../world/bridge';

  let {
    kit,
    propellants,
    propellantName,
    onreplay,
    onclose,
    connected = null,
  }: {
    /** Already connected (the visual tests draw the builder this way). */
    connected?: TeacherState | null;
    kit: { id: string; name: string }[];
    propellants: string[];
    propellantName: (id: string) => string;
    onreplay: (r: ReplayInfo) => void;
    onclose: () => void;
  } = $props();

  const blank = (): MissionForm => ({
    title: '',
    brief: '',
    goal: 'reach_orbit',
    altitude_km: 300,
    tolerance_km: 20,
    speed_m_s: 2000,
    payload_kg: 500,
    judge: 'pass_fail',
    seconds: 600,
    allowed_parts: [],
    allowed_propellants: [],
    mass_limit_t: null,
    budget: null,
    gravity: 1,
    air: 1,
    deadline: null,
    hints: [],
    autopilot: true,
  });

  let tab = $state<'missions' | 'classes' | 'results'>('missions');
  let controlsFor = $state<number | null>(null);
  let server = $state('localhost');
  let key = $state('');
  // svelte-ignore state_referenced_locally
  let teacher = $state<TeacherState | null>(connected);
  let form = $state<MissionForm>(blank());
  let hintsText = $state('');
  let editing = $state<number | null>(null);
  let check = $state<CheckResult | null>(null);
  let assignTo = $state<number | null>(null);
  let className = $state('');
  let classId = $state<number | null>(null);
  let assignments = $state<AssignmentRow[]>([]);
  let assignmentId = $state<number | null>(null);
  let dash = $state<Dashboard | null>(null);
  let thumbs = $state<Record<string, string>>({});
  let busy = $state(false);
  let message = $state('');
  /** Whether `message` reports success rather than an error. */
  let ok = $state(false);

  async function act<T>(what: () => Promise<T | null>, done?: (v: T) => void) {
    busy = true;
    message = '';
    ok = false;
    try {
      const v = await what();
      if (v !== null) done?.(v);
    } catch (e) {
      message = String(e);
    } finally {
      busy = false;
    }
  }

  const connect = () => act(() => call('teacher_connect', { server: server.trim(), key: key.trim() }), (ts) => (teacher = ts));
  const createClass = () =>
    act(() => call('create_class', { name: className.trim() }), (ts) => {
      teacher = ts;
      className = '';
    });

  function formNow(): MissionForm {
    return { ...form, hints: hintsText.split('\n').map((h) => h.trim()).filter(Boolean) };
  }

  function editMission(id: number | null) {
    editing = id;
    check = null;
    const m = teacher?.missions.find((x) => x.id === id);
    form = m ? { ...m.form } : blank();
    hintsText = form.hints.join('\n');
  }

  const checkIt = () => act(() => call('check_mission', formNow()), (c) => (check = c));

  const saveIt = () =>
    act(() => call('save_mission', { form: formNow(), class_id: assignTo }), async (s) => {
      message = s.assignment_id !== null ? t('teacher.saved_set') : t('teacher.saved');
      ok = true;
      editing = s.mission_id;
      const ts = await call('teacher_connect', { server: teacher?.server ?? server, key: key.trim() });
      if (ts) teacher = ts;
    });

  function toggle(list: string[], id: string): string[] {
    return list.includes(id) ? list.filter((x) => x !== id) : [...list, id];
  }

  async function openClass(id: number) {
    classId = id;
    assignmentId = null;
    dash = null;
    await act(() => call('class_assignments', { id }), (a) => (assignments = a));
  }

  async function openAssignment(id: number) {
    assignmentId = id;
    await act(() => call('dashboard', { id }), (d) => {
      dash = d;
      void loadThumbs(d.rows);
    });
  }

  async function loadThumbs(rows: DashRow[]) {
    const seen = new Set(Object.keys(thumbs));
    for (const r of rows) {
      if (!r.design || r.run === null || seen.has(r.design) || seen.size >= 24) continue;
      seen.add(r.design);
      try {
        const th = await call('thumbnail', { id: r.run });
        if (th) thumbs = { ...thumbs, [th.design]: th.png };
      } catch {
        // A design without a render still shows in the table.
      }
    }
  }

  const watch = (run: number) => act(() => call('view_run', { id: run }), (r) => onreplay(r));
  const exportCsv = (id: number) => act(() => call('export_csv', { id }), (w) => ((message = t('teacher.saved_file', { path: w.path })), (ok = true)));
  const exportPack = (id: number) => act(() => call('export_pack', { id }), (w) => ((message = t('teacher.saved_file', { path: w.path })), (ok = true)));
  const assign = (mission: number) =>
    classId === null
      ? Promise.resolve()
      : act(() => call('assign', { class_id: classId as number, mission_id: mission }), () => openClass(classId as number));

</script>

{#if !teacher}
  <div class="side">
    <Panel title={t('teacher.title')} solid>
      <p class="hint">{t('teacher.start_server')}</p>
      <label class="field"><span>{t('common.school_server')}</span><input bind:value={server} /></label>
      <label class="field"><span>{t('teacher.key')}</span><input bind:value={key} type="password" autocomplete="off" /></label>
      <div class="actions">
        <Button primary disabled={busy || !server.trim() || !key.trim()} onclick={connect}>{t('teacher.connect')}</Button>
        <Button onclick={onclose}>{t('common.close')}</Button>
      </div>
      {#if message}<p class="error" role="alert">{message}</p>{/if}
    </Panel>
  </div>
{:else}
  <div class={tab === 'missions' ? 'side' : 'full'}>
    <Panel title={t('teacher.title_at', { server: teacher.server })} solid>
      <div class="tabs" role="tablist" aria-label={t('teacher.screens')}>
        <Button pressed={tab === 'missions'} onclick={() => (tab = 'missions')}>{t('teacher.missions')}</Button>
        <Button pressed={tab === 'classes'} onclick={() => (tab = 'classes')}>{t('teacher.classes')}</Button>
        <Button pressed={tab === 'results'} onclick={() => (tab = 'results')}>{t('teacher.results')}</Button>
        <Button onclick={onclose}>{t('common.close')}</Button>
      </div>

      {#if tab === 'missions'}
        <label class="field">
          <span>{t('common.mission')}</span>
          <select value={editing ?? ''} onchange={(e) => editMission(Number((e.target as HTMLSelectElement).value) || null)}>
            <option value="">{t('teacher.new_mission')}</option>
            {#each teacher.missions as m (m.id)}<option value={m.id}>{m.title}</option>{/each}
          </select>
        </label>
        <label class="field"><span>{t('teacher.mission_title')}</span><input bind:value={form.title} maxlength="80" /></label>
        <label class="field"><span>{t('teacher.brief')}</span><textarea bind:value={form.brief} rows="2"></textarea></label>
        <div class="two">
          <label class="field">
            <span>{t('teacher.goal')}</span>
            <select bind:value={form.goal}>
              <option value="reach_altitude">{t('teacher.goal_altitude')}</option>
              <option value="reach_speed">{t('teacher.goal_speed')}</option>
              <option value="reach_orbit">{t('teacher.goal_orbit')}</option>
              <option value="carry_payload">{t('teacher.goal_payload')}</option>
            </select>
          </label>
          {#if form.goal === 'reach_speed'}
            <label class="field"><span>{t('teacher.speed')}</span><input type="number" min="1" bind:value={form.speed_m_s} /></label>
          {:else}
            <label class="field"><span>{t('teacher.height')}</span><input type="number" min="1" bind:value={form.altitude_km} /></label>
          {/if}
          {#if form.goal === 'reach_orbit' || form.goal === 'carry_payload'}
            <label class="field"><span>{t('teacher.tolerance')}</span><input type="number" min="1" bind:value={form.tolerance_km} /></label>
          {/if}
          {#if form.goal === 'carry_payload'}
            <label class="field"><span>{t('teacher.payload')}</span><input type="number" min="1" bind:value={form.payload_kg} /></label>
          {/if}
          <label class="field">
            <span>{t('teacher.marked_by')}</span>
            <select bind:value={form.judge}>
              <option value="pass_fail">{t('teacher.judge_pass')}</option>
              <option value="least_mass">{t('teacher.judge_mass')}</option>
              <option value="fewest_parts">{t('teacher.judge_parts')}</option>
              <option value="within_time">{t('teacher.judge_time')}</option>
            </select>
          </label>
          {#if form.judge === 'within_time'}
            <label class="field"><span>{t('teacher.time')}</span><input type="number" min="1" bind:value={form.seconds} /></label>
          {/if}
          <label class="field">
            <span>{t('teacher.mass_limit')}</span>
            <input type="number" min="0" placeholder={t('teacher.none')} value={form.mass_limit_t ?? ''} oninput={(e) => (form.mass_limit_t = (e.target as HTMLInputElement).value === '' ? null : Number((e.target as HTMLInputElement).value))} />
          </label>
          <label class="field">
            <span>{t('teacher.budget')}</span>
            <input type="number" min="0" placeholder={t('teacher.none')} value={form.budget ?? ''} oninput={(e) => (form.budget = (e.target as HTMLInputElement).value === '' ? null : Number((e.target as HTMLInputElement).value))} />
          </label>
          <label class="field"><span>{t('teacher.gravity')}</span><input type="number" min="0.1" max="3" step="0.1" bind:value={form.gravity} /></label>
          <label class="field"><span>{t('teacher.air')}</span><input type="number" min="0" max="3" step="0.1" bind:value={form.air} /></label>
          <label class="field">
            <span>{t('teacher.deadline')}</span>
            <input type="date" value={form.deadline ?? ''} oninput={(e) => (form.deadline = (e.target as HTMLInputElement).value || null)} />
          </label>
        </div>
        <fieldset>
          <legend>{t('teacher.parts_allowed')}</legend>
          {#each kit as k (k.id)}
            <label class="tick"><input type="checkbox" checked={form.allowed_parts.includes(k.id)} onchange={() => (form.allowed_parts = toggle(form.allowed_parts, k.id))} />{tid('kit', k.id)}</label>
          {/each}
        </fieldset>
        <fieldset>
          <legend>{t('teacher.props_allowed')}</legend>
          {#each propellants as p (p)}
            <label class="tick"><input type="checkbox" checked={form.allowed_propellants.includes(p)} onchange={() => (form.allowed_propellants = toggle(form.allowed_propellants, p))} />{propellantName(p)}</label>
          {/each}
        </fieldset>
        <label class="tick"><input type="checkbox" bind:checked={form.autopilot} />{t('teacher.autopilot')}</label>
        <label class="field"><span>{t('teacher.hints')}</span><textarea bind:value={hintsText} rows="3"></textarea></label>

        <div class="actions">
          <Button disabled={busy} onclick={checkIt}>{busy ? t('teacher.checking') : t('teacher.check')}</Button>
        </div>
        {#if check}
          <p class={check.reachable ? 'good' : 'warn'} role="status">{check.note}</p>
          {#if check.example.length}<p class="hint">{t(check.reachable ? 'teacher.for_example' : 'teacher.closest', { build: check.example.map((n) => n).join(t('results.list_sep')) })}</p>{/if}
          <p class="hint">{t('teacher.tried', { tried: check.tried, flown: check.flown })}</p>
        {/if}
        <label class="field">
          <span>{t('teacher.set_for')}</span>
          <select value={assignTo ?? ''} onchange={(e) => (assignTo = Number((e.target as HTMLSelectElement).value) || null)}>
            <option value="">{t('teacher.no_class')}</option>
            {#each teacher.classes as c (c.id)}<option value={c.id}>{c.name}</option>{/each}
          </select>
        </label>
        <div class="actions"><Button primary disabled={busy || !form.title.trim()} onclick={saveIt}>{t('teacher.save_mission')}</Button></div>
      {:else if tab === 'classes'}
        <div class="row">
          <label class="field grow"><span>{t('teacher.new_class')}</span><input bind:value={className} placeholder={t('teacher.class_example')} maxlength="60" /></label>
          <Button disabled={busy || !className.trim()} onclick={createClass}>{t('teacher.create')}</Button>
        </div>
        <table>
          <thead><tr><th>{t('common.class')}</th><th>{t('teacher.code')}</th><th>{t('teacher.students')}</th><th></th></tr></thead>
          <tbody>
            {#each teacher.classes as c (c.id)}
              <tr>
                <td>{c.name}</td>
                <td class="code">{c.code}</td>
                <td>{c.students}</td>
                <td class="actions-cell">
                  <Button onclick={() => { tab = 'results'; void openClass(c.id); }}>{t('teacher.results')}</Button>
                  <Button onclick={() => exportPack(c.id)}>{t('teacher.export_pack')}</Button>
                  <Button pressed={controlsFor === c.id} onclick={() => (controlsFor = controlsFor === c.id ? null : c.id)}>Controls</Button>
                </td>
              </tr>
              {#if controlsFor === c.id}
                <tr><td colspan="4"><ClassControls classId={c.id} onerror={(m) => (message = m)} /></td></tr>
              {/if}
            {:else}
              <tr><td colspan="4" class="hint">{t('teacher.no_classes')}</td></tr>
            {/each}
          </tbody>
        </table>
        <p class="hint">{t('teacher.join_note')}</p>
      {:else}
        <div class="row">
          <label class="field">
            <span>{t('common.class')}</span>
            <select value={classId ?? ''} onchange={(e) => openClass(Number((e.target as HTMLSelectElement).value))}>
              <option value="" disabled>{t('teacher.pick_class')}</option>
              {#each teacher.classes as c (c.id)}<option value={c.id}>{c.name}</option>{/each}
            </select>
          </label>
          <label class="field">
            <span>{t('common.mission')}</span>
            <select value={assignmentId ?? ''} disabled={classId === null} onchange={(e) => openAssignment(Number((e.target as HTMLSelectElement).value))}>
              <option value="" disabled>{t('teacher.pick_mission')}</option>
              {#each assignments as a (a.id)}<option value={a.id}>{a.title}</option>{/each}
            </select>
          </label>
          {#if classId !== null}
            <label class="field">
              <span>{t('teacher.set_another')}</span>
              <select value="" onchange={(e) => assign(Number((e.target as HTMLSelectElement).value))}>
                <option value="" disabled>{t('teacher.pick_mission')}</option>
                {#each teacher.missions as m (m.id)}<option value={m.id}>{m.title}</option>{/each}
              </select>
            </label>
          {/if}
          {#if dash}
            <Button onclick={() => openAssignment(dash!.assignment)}>{t('common.refresh')}</Button>
            <Button onclick={() => exportCsv(dash!.assignment)}>{t('teacher.export_csv')}</Button>
          {/if}
        </div>

        {#if dash}
          <Results {dash} {thumbs} onwatch={watch} />
        {:else}
          <p class="hint">{t('teacher.pick_both')}</p>
        {/if}
      {/if}
      {#if message}<p class={ok ? 'hint' : 'error'} role="status">{message}</p>{/if}
    </Panel>
  </div>
{/if}

<style>
  :global(:root) {
    /* An edge that shows on the light solid glass. */
    --solid-edge: rgba(20, 32, 46, 0.3);
  }
  .side {
    position: absolute;
    inset-block: 96px 16px;
    inset-inline-end: 16px;
    inline-size: 400px;
    overflow-y: auto;
  }
  .full {
    position: absolute;
    inset: 16px;
    overflow-y: auto;
  }
  .full > :global(.panel) {
    min-block-size: 100%;
    box-sizing: border-box;
  }
  .tabs,
  .actions,
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: flex-end;
    margin-block-start: 8px;
  }
  .grow {
    flex: 1;
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0 10px;
  }
  .field {
    display: grid;
    gap: 2px;
    margin-block-start: 8px;
    font-size: 13px;
  }
  .field span,
  legend,
  .hint,
  th {
    color: var(--text-solid-secondary);
  }
  fieldset {
    margin: 10px 0 0;
    border: 1px solid var(--solid-edge);
    border-radius: 6px;
    padding: 6px 8px;
    display: flex;
    flex-wrap: wrap;
    gap: 4px 12px;
    font-size: 13px;
  }
  .tick {
    display: inline-flex;
    gap: 6px;
    align-items: center;
    font-size: 13px;
    margin-block-start: 6px;
  }
  .hint,
  .error,
  .good,
  .warn {
    margin: 6px 0 0;
    font-size: 13px;
  }
  .good {
    color: var(--status-solid-good);
  }
  .warn {
    color: var(--status-solid-warning);
  }
  .error {
    color: var(--status-solid-critical);
  }
  table {
    inline-size: 100%;
    border-collapse: collapse;
    font-size: 13px;
    margin-block-start: 8px;
  }
  th {
    text-align: start;
    font-weight: 600;
    padding: 4px 6px;
    border-block-end: 1px solid var(--solid-edge);
  }
  td {
    padding: 4px 6px;
    border-block-end: 1px solid rgba(20, 32, 46, 0.1);
    vertical-align: middle;
  }
  td.code {
    font-family: ui-monospace, monospace;
    letter-spacing: 0.1em;
  }
  .actions-cell {
    display: flex;
    gap: 6px;
  }
  input,
  select,
  textarea {
    font: inherit;
    color: inherit;
    background: rgba(255, 255, 255, 0.85);
    border: 1px solid var(--solid-edge);
    border-radius: 6px;
    padding: 4px 8px;
    min-inline-size: 0;
  }
  input[type='checkbox'] {
    accent-color: var(--accent-blue);
  }
  input:focus-visible,
  select:focus-visible,
  textarea:focus-visible {
    outline: 2px solid var(--glass-focus);
    outline-offset: 2px;
  }
</style>
