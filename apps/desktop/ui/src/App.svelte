<!--
  The HUD over the native wgpu world, built from the glass kit.
  - Build: templates, the starter kit, the stack (bottom first in the craft,
    shown top first like the rocket), the selected row's material, tank and
    fins, and the craft's live figures.
  - Flight and Map: gauges, throttle and pitch, staging, the autopilot, time
    warp, the burn planner, the recorder with its graphs and scrubber, and
    the break-up card when a part fails.
  - Empty space belongs to the world: a click picks a part, a drag turns
    the view, the wheel zooms. Panel rectangles are reported so the world
    blurs under them.
  - Class (students): join, mission cards, hand in, resume a cut-off flight.
  - Teacher: the mission builder beside the pad, classes, and the results
    dashboard; a run opened from it plays as a replay with a banner.
  - Settings: text size, reduced motion, captions, updates.
  Keys in flight: Space stage, Z full throttle, X engines off, Shift and
  Ctrl throttle up and down, A and D pitch, M map, comma and full stop warp.
-->
<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Panel from './glass/Panel.svelte';
  import Button from './glass/Button.svelte';
  import Toolbar from './glass/Toolbar.svelte';
  import Gauge from './glass/Gauge.svelte';
  import List from './glass/List.svelte';
  import Tooltip from './glass/Tooltip.svelte';
  import TierRow from './glass/TierRow.svelte';
  import Inspector from './glass/Inspector.svelte';
  import Graph from './flight/Graph.svelte';
  import PixelLoop from './learn/PixelLoop.svelte';
  import { GLOSSARY } from './learn/glossary';
  import {
    GAUGES,
    MISSION,
    buildSituation,
    flightSituation,
    hintsFor,
    type Depth,
    type Mode,
    type Situation,
  } from './learn/coach';
  import { MATERIALS, materialIndex } from './materials';
  import ClassPanel from './class/ClassPanel.svelte';
  import Teacher from './class/Teacher.svelte';
  import Settings from './class/Settings.svelte';
  import { captionsBetween, type Moment } from './class/captions';
  import {
    call,
    inApp,
    on,
    reportPanels,
    type AccessSettings,
    type BuilderState,
    type ClassState,
    type FrameInfo,
    type HandInResult,
    type ReplayInfo,
    type PartInfo,
    type Screen,
    type StackRow,
    type Summary,
    type View,
  } from './world/bridge';

  const WARP_LEVELS = [1, 2, 3, 4, 10, 100, 1000, 10000, 100000];
  const GRAPHS: { id: string; label: string; unit: string; scale: number }[] = [
    { id: 'altitude', label: 'Altitude', unit: 'km', scale: 1 / 1000 },
    { id: 'speed', label: 'Speed', unit: 'm/s', scale: 1 },
    { id: 'dynamic_pressure', label: 'Air pressure on the nose', unit: 'kPa', scale: 1 / 1000 },
    { id: 'g_load', label: 'g-force', unit: 'g', scale: 1 },
    { id: 'load', label: 'Worst part load', unit: '× limit', scale: 1 },
    { id: 'angle_of_attack', label: 'Angle of attack', unit: '°', scale: 180 / Math.PI },
    { id: 'mass', label: 'Mass', unit: 't', scale: 1 / 1000 },
  ];
  const PROPELLANT_NAMES: Record<string, string> = {
    lox_kerosene: 'Oxygen and kerosene',
    lox_methane: 'Oxygen and methane',
    lox_lh2: 'Oxygen and hydrogen',
    n2o4_udmh: 'Hypergolic',
  };

  let started = $state(false);
  let mode = $state<Mode>((localStorage.getItem('mode') as Mode) ?? 'discovery');
  let depth = $state<Depth>((localStorage.getItem('depth') as Depth) ?? 'explorer');
  let showWords = $state(false);
  let hintStep = $state<Record<string, number>>({});
  let peak = $state(0);
  let screen = $state<Screen>('build');
  let frame = $state<FrameInfo | null>(null);
  let summary = $state<Summary | null>(null);
  let build = $state<BuilderState | null>(null);
  let picked = $state<PartInfo | null>(null);
  let rowIndex = $state<number | null>(null);
  let blur = $state(true);
  let lowDetail = $state(false);
  let forces = $state(false);
  let fps = $state(0);
  let crafts = $state<string[]>([]);
  let message = $state('');
  let throttle = $state(1);
  let pitch = $state(0);
  let warpNote = $state('');
  let burnAtHigh = $state(true);
  let prograde = $state(0);
  let radial = $state(0);
  let graph = $state('altitude');
  let graphPoints = $state<[number, number][]>([]);
  let viewport = $state({ width: window.innerWidth, height: window.innerHeight, rtl: false });
  let view: View = { yaw_deg: 30, pitch_deg: 12, distance_m: 70 };
  let cls = $state<ClassState | null>(null);
  let panel = $state<'none' | 'class' | 'teacher' | 'settings'>('none');
  let access = $state<AccessSettings>({ text_scale: 1, reduced_motion: false, captions: false, updates: false });
  let handed = $state<HandInResult | null>(null);
  let replay = $state<ReplayInfo | null>(null);
  let handing = $state(false);
  let captions = $state<{ id: number; text: string }[]>([]);
  let lastMoment: Moment | null = null;
  let captionId = 0;

  const flying = $derived(screen !== 'build');
  const phase = $derived(summary?.phase ?? 'ready');
  const ended = $derived(['landed', 'crashed', 'broke_up', 'failed'].includes(phase));
  const apsides = $derived(summary?.apsides_km ?? null);
  const graphInfo = $derived(GRAPHS.find((g) => g.id === graph) ?? GRAPHS[0]);
  const seconds = (t: number) => t / 60;

  // ---- Builder ----------------------------------------------------------

  async function refreshBuilder() {
    build = (await call('builder')) ?? build;
  }

  async function setStack(rows: StackRow[], keep: number | null = rowIndex, name = build?.name ?? 'My rocket') {
    try {
      const next = await call('set_stack', { name: name.trim() || 'My rocket', rows });
      if (next) build = next;
      rowIndex = keep !== null && keep < rows.length ? keep : null;
    } catch (e) {
      message = String(e);
    }
  }

  /** Part names from the app carry propellant ids: say them in words. */
  function pretty(name: string): string {
    return name.replace(/\(([a-z0-9_]+)\)/g, (_, id) => `(${(PROPELLANT_NAMES[id] ?? id).toLowerCase()})`);
  }

  function rows(): StackRow[] {
    return (build?.stack ?? []).map((r) => ({ ...r }));
  }

  function addPart(id: string) {
    const r = rows();
    const at = rowIndex === null ? r.length : rowIndex + 1;
    r.splice(at, 0, { id, name: '', material: 'aluminium', propellant: null, fill: 1, fins: 0, is_tank: false });
    void setStack(r, at);
  }

  function removeRow(i: number) {
    const r = rows();
    r.splice(i, 1);
    void setStack(r, null);
  }

  function moveRow(i: number, by: number) {
    const r = rows();
    const j = i + by;
    if (j < 0 || j >= r.length) return;
    [r[i], r[j]] = [r[j], r[i]];
    void setStack(r, j);
  }

  function editRow(i: number, change: Partial<StackRow>) {
    const r = rows();
    r[i] = { ...r[i], ...change };
    void setStack(r, i);
  }

  async function useTemplate(id: string) {
    build = (await call('use_template', { id })) ?? build;
    rowIndex = null;
  }

  async function refreshCrafts() {
    crafts = (await call('list_crafts')) ?? [];
  }

  async function save() {
    try {
      const info = await call('save_craft', { name: (build?.name ?? '').trim() || 'My rocket' });
      if (info) message = `Saved “${info.name}”.`;
      await refreshCrafts();
    } catch (e) {
      message = String(e);
    }
  }

  async function load(name: string) {
    try {
      build = (await call('load_craft', { name })) ?? build;
      rowIndex = null;
      message = `Loaded “${name}”.`;
    } catch (e) {
      message = String(e);
    }
  }

  // ---- Flight -----------------------------------------------------------

  async function launch() {
    try {
      await call('launch');
      screen = 'flight';
      handed = null;
      peak = 0;
      throttle = 1;
      pitch = 0;
      warpNote = '';
      view = (await call('set_view', { yaw_deg: 30, pitch_deg: 8, distance_m: 90 })) ?? view;
    } catch (e) {
      message = String(e);
    }
  }

  async function show(s: Screen) {
    try {
      await call('set_screen', { screen: s });
      screen = s;
      if (s === 'build') {
        summary = null;
        await refreshBuilder();
      }
    } catch (e) {
      message = String(e);
    }
  }

  function sendControls(stage = false) {
    void call('controls', { throttle, pitch_deg: pitch, stage });
  }

  async function warp(level: number) {
    try {
      await call('set_warp', { level });
      warpNote = '';
    } catch (e) {
      warpNote = String(e);
    }
  }

  function warpStep(by: number) {
    const now = WARP_LEVELS.indexOf(summary?.warp ?? 1);
    const next = WARP_LEVELS[Math.min(WARP_LEVELS.length - 1, Math.max(0, now + by))];
    void warp(next);
  }

  async function pilot(id: string) {
    try {
      await call('set_pilot', { id });
    } catch (e) {
      message = String(e);
    }
  }

  async function planBurn() {
    try {
      await call('plan_burn', { at_high: burnAtHigh, prograde_m_s: prograde, radial_m_s: radial });
    } catch (e) {
      message = String(e);
    }
  }

  async function circularise() {
    try {
      const p = await call('circularise');
      if (p) {
        prograde = Math.round(p.prograde_m_s);
        radial = 0;
        burnAtHigh = true;
      }
    } catch (e) {
      message = String(e);
    }
  }

  async function scrubTo(tickAt: number | null) {
    await call('scrub', { tick: tickAt === null ? null : Math.round(tickAt) });
  }

  async function refreshGraph() {
    if (!flying) return;
    try {
      const d = await call('series', { series: graph, points: 300 });
      if (d) graphPoints = d.points.map(([t, v]) => [t, v * graphInfo.scale] as [number, number]);
    } catch {
      graphPoints = [];
    }
  }

  function replayBreakUp() {
    const f = summary?.failure;
    if (f) void scrubTo(Math.max(0, f.tick - 5 * 60));
  }

  // ---- Class, teacher and settings ----------------------------------------

  async function refreshClass() {
    const c = await call('class_state');
    if (c) {
      cls = c;
      access = c.settings;
      if (c.restorable && started === false) panel = 'class';
    }
  }

  async function setAccess(a: AccessSettings) {
    try {
      access = (await call('set_settings', a)) ?? a;
    } catch (e) {
      message = String(e);
    }
  }

  async function handIn() {
    handing = true;
    try {
      handed = await call('hand_in');
      await refreshClass();
    } catch (e) {
      message = String(e);
    } finally {
      handing = false;
    }
  }

  async function leaveMission() {
    cls = (await call('leave_mission')) ?? cls;
  }

  function startedMission(b: BuilderState) {
    build = b;
    screen = 'build';
    summary = null;
    handed = null;
    rowIndex = null;
    panel = 'none';
    started = true;
  }

  async function resumed() {
    panel = 'none';
    started = true;
    screen = 'flight';
    handed = null;
    await refreshBuilder();
    await refreshClass();
  }

  function replayOpened(r: ReplayInfo) {
    replay = r;
    panel = 'none';
    started = true;
    screen = 'flight';
    void refreshBuilder();
  }

  async function backToDashboard() {
    replay = null;
    await show('build');
    panel = 'teacher';
  }

  function hear(s: Summary) {
    const now: Moment = {
      phase: s.phase,
      throttle: s.throttle,
      stages_left: s.stages_left,
      failed: !!s.failure,
      goal_met: !!s.goal?.met,
      scrubbing: s.scrubbing || s.replay,
    };
    const said = captionsBetween(lastMoment, now);
    lastMoment = now;
    if (!access.captions || said.length === 0) return;
    for (const text of said) {
      const id = ++captionId;
      captions = [...captions.slice(-3), { id, text }];
      setTimeout(() => (captions = captions.filter((c) => c.id !== id)), 4000);
    }
  }

  $effect(() => {
    document.documentElement.dataset.reducedMotion = String(access.reduced_motion);
  });

  // ---- Wiring -----------------------------------------------------------

  onMount(() => {
    let times: number[] = [];
    const stops = [
      on('frame', (f) => {
        frame = f;
        times.push(f.frame_ms);
        if (times.length > 30) times = times.slice(-30);
        fps = Math.round(1000 / (times.reduce((a, b) => a + b, 0) / times.length));
      }),
      on('summary', (s) => {
        summary = s;
        hear(s);
        if (!s.scrubbing) peak = Math.max(peak, s.altitude_m);
      }),
      on('autosaved', () => (message = 'Autosaved.')),
      on('class_changed', (c) => (cls = c)),
    ];
    void refreshBuilder();
    void refreshClass();
    void refreshCrafts();
    const graphTimer = setInterval(refreshGraph, 1000);

    const observer = new ResizeObserver(reportPanels);
    const watch = () => document.querySelectorAll('.panel').forEach((p) => observer.observe(p));
    watch();
    const mo = new MutationObserver(() => {
      watch();
      reportPanels();
    });
    mo.observe(document.body, { childList: true, subtree: true });
    const resize = () => {
      viewport = { ...viewport, width: window.innerWidth, height: window.innerHeight };
      reportPanels();
    };
    window.addEventListener('resize', resize);
    reportPanels();

    let drag: { x: number; y: number; moved: boolean } | null = null;
    const onWorld = (e: Event) => !(e.target as Element).closest('.panel');
    const down = (e: PointerEvent) => {
      if (onWorld(e)) drag = { x: e.clientX, y: e.clientY, moved: false };
    };
    const move = async (e: PointerEvent) => {
      if (!drag) return;
      const dx = e.clientX - drag.x;
      const dy = e.clientY - drag.y;
      if (!drag.moved && Math.hypot(dx, dy) < 4) return;
      drag = { x: e.clientX, y: e.clientY, moved: true };
      view = { ...view, yaw_deg: view.yaw_deg - dx * 0.4, pitch_deg: view.pitch_deg + dy * 0.3 };
      view = (await call('set_view', view)) ?? view;
    };
    const up = async (e: PointerEvent) => {
      if (drag && !drag.moved) picked = (await call('pick', { x: e.clientX, y: e.clientY })) ?? null;
      drag = null;
    };
    const wheel = async (e: WheelEvent) => {
      if (!onWorld(e)) return;
      view = { ...view, distance_m: view.distance_m * Math.exp(e.deltaY * 0.001) };
      view = (await call('set_view', view)) ?? view;
    };
    const key = (e: KeyboardEvent) => {
      if (!flying || summary?.replay || (e.target as Element).closest('input, select, textarea')) return;
      const k = e.key.toLowerCase();
      if (k === ' ') sendControls(true);
      else if (k === 'z') (throttle = 1), sendControls();
      else if (k === 'x') (throttle = 0), sendControls();
      else if (k === 'shift') (throttle = Math.min(1, throttle + 0.1)), sendControls();
      else if (k === 'control') (throttle = Math.max(0, throttle - 0.1)), sendControls();
      else if (k === 'a') (pitch = Math.max(-90, pitch - 1)), sendControls();
      else if (k === 'd') (pitch = Math.min(90, pitch + 1)), sendControls();
      else if (k === 'm') void show(screen === 'map' ? 'flight' : 'map');
      else if (k === '.') warpStep(1);
      else if (k === ',') warpStep(-1);
      else return;
      e.preventDefault();
    };
    window.addEventListener('pointerdown', down);
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
    window.addEventListener('wheel', wheel, { passive: true });
    window.addEventListener('keydown', key);
    return () => {
      stops.forEach((s) => s());
      clearInterval(graphTimer);
      observer.disconnect();
      mo.disconnect();
      window.removeEventListener('resize', resize);
      window.removeEventListener('pointerdown', down);
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
      window.removeEventListener('wheel', wheel);
      window.removeEventListener('keydown', key);
    };
  });

  $effect(() => {
    void frame?.anchor;
    void tick().then(reportPanels);
  });

  $effect(() => {
    void graph;
    void refreshGraph();
  });

  const row = $derived(rowIndex !== null ? (build?.stack[rowIndex] ?? null) : null);
  const stats = $derived(build?.stats ?? null);
  const stabilityStatus = $derived(
    !stats ? 'normal' : stats.stability_calibers < 0 ? 'warning' : stats.stability_calibers >= 1 ? 'good' : 'normal',
  );
  const rowI = $derived(rowIndex ?? 0);
  const mat = $derived(row ? materialIndex(row.material) : 0);
  const plan = $derived(summary?.plan ?? null);
  const failure = $derived(summary?.failure ?? null);
  const situation = $derived<Situation>(
    flying
      ? flightSituation(
          summary && {
            phase: summary.phase,
            altitude_m: summary.altitude_m,
            vertical_speed_m_s: summary.vertical_speed_m_s,
            apsides_km: summary.apsides_km,
            failure: summary.failure,
            peak_m: peak,
            throttle: summary.throttle,
            stages_left: summary.stages_left,
          },
        )
      : buildSituation(
          build && {
            thrust_to_weight: build.stats?.stages[0]?.thrust_to_weight ?? null,
            stability_calibers: build.stats?.stability_calibers ?? 0,
            delta_v_m_s: build.stats?.delta_v_m_s ?? 0,
            stages: build.stats?.stages.length ?? 0,
            error: build.error,
          },
        ),
  );
  const coach = $derived(hintsFor(situation));
  const shownHints = $derived(coach ? coach.hints.slice(0, hintStep[situation] ?? 0) : []);
  const gauge = (id: string) => GAUGES[depth].includes(id);

  function begin(m: Mode) {
    mode = m;
    localStorage.setItem('mode', m);
    localStorage.setItem('depth', depth);
    started = true;
  }

  function nextHint() {
    hintStep = { ...hintStep, [situation]: Math.min(3, (hintStep[situation] ?? 0) + 1) };
  }

  const twr = $derived(stats?.stages[0]?.thrust_to_weight ?? null);
  const replayLine = $derived(
    replay
      ? `${replay.student}, “${replay.title}”: ${replay.summary}${replay.verified ? '' : ' (not verified)'}`
      : 'A handed-in run.',
  );
</script>

<main style="zoom: {access.text_scale}">
  <div class="top">
    <Panel title="Sandbox">
      <Toolbar label="Screens and display">
        <Button pressed={screen === 'build'} onclick={() => show('build')}>Build</Button>
        <Button pressed={screen === 'flight'} disabled={!summary} onclick={() => show('flight')}>Flight</Button>
        <Button pressed={screen === 'map'} disabled={!summary} onclick={() => show('map')}>Map</Button>
        <Tooltip text="Blurs the world behind the panels. Off is faster on slow computers.">
          <Button pressed={blur} onclick={() => { blur = !blur; void call('set_blur', { on: blur }); }}>Blur</Button>
        </Tooltip>
        <Tooltip text="No shadows and no blur, for slow computers.">
          <Button pressed={lowDetail} onclick={() => { lowDetail = !lowDetail; void call('set_low_detail', { on: lowDetail }); }}>Low detail</Button>
        </Tooltip>
        <Tooltip text="Explorer shows the few readings that matter; Standard shows them all.">
          <Button pressed={depth === 'standard'} onclick={() => { depth = depth === 'standard' ? 'explorer' : 'standard'; localStorage.setItem('depth', depth); }}>
            {depth === 'standard' ? 'Standard' : 'Explorer'}
          </Button>
        </Tooltip>
        <Tooltip text="The words in English and Urdu.">
          <Button pressed={showWords} onclick={() => (showWords = !showWords)}>Words</Button>
        </Tooltip>
        <Tooltip text="Join your class, pick a mission and hand in runs.">
          <Button pressed={panel === 'class'} onclick={() => (panel = panel === 'class' ? 'none' : 'class')}>
            Class{cls && cls.queued > 0 ? ` (${cls.queued} waiting)` : ''}
          </Button>
        </Tooltip>
        <Tooltip text="Make missions, run classes and read the results.">
          <Button pressed={panel === 'teacher'} onclick={() => (panel = panel === 'teacher' ? 'none' : 'teacher')}>Teacher</Button>
        </Tooltip>
        <Button pressed={panel === 'settings'} onclick={() => (panel = panel === 'settings' ? 'none' : 'settings')}>Settings</Button>
        {#if flying}
          <Tooltip text="Thrust (orange), drag (blue), weight (yellow) and side force (purple) on the craft.">
            <Button pressed={forces} onclick={() => { forces = !forces; void call('set_arrows', { on: forces }); }}>Forces</Button>
          </Tooltip>
        {/if}
      </Toolbar>
    </Panel>
  </div>

  {#if !flying && build}
    <!-- ================= Build ================= -->
    <div class="left">
      <Panel title="Start from a template">
        <div class="actions">
          {#each build.templates as t (t.id)}
            <Tooltip text={t.about}><Button onclick={() => useTemplate(t.id)}>{t.name}</Button></Tooltip>
          {/each}
        </div>
      </Panel>
      <Panel title="Parts">
        <p class="hint">Click a part to add it above the selected row.</p>
        <List label="Starter kit" items={build.kit.map((k) => ({ id: k.id, label: k.name }))} onpick={(k) => addPart(k.id)} />
      </Panel>
    </div>

    <div class="right">
      <Panel title="Stack">
        <label class="field">
          <span>Name</span>
          <input
            value={build.name}
            maxlength="64"
            onchange={(e) => setStack(rows(), rowIndex, (e.target as HTMLInputElement).value)}
          />
        </label>
        <ol class="stack" aria-label="Stack, top first">
          {#each build.stack.map((r, i) => ({ r, i })).reverse() as { r, i } (i)}
            <li>
              <button class="row" aria-pressed={rowIndex === i} onclick={() => (rowIndex = rowIndex === i ? null : i)}>
                <span>{r.name}</span>
                {#if r.fins > 0}<span class="tag">{r.fins} fins</span>{/if}
              </button>
              <span class="row-tools">
                <button aria-label="Move {r.name} up" onclick={() => moveRow(i, 1)} disabled={i === build.stack.length - 1}>↑</button>
                <button aria-label="Move {r.name} down" onclick={() => moveRow(i, -1)} disabled={i === 0}>↓</button>
                <button aria-label="Remove {r.name}" onclick={() => removeRow(i)}>✕</button>
              </span>
            </li>
          {/each}
        </ol>
        {#if build.error}<p class="error" role="alert">{build.error}</p>{/if}
        <div class="actions">
          <Button primary disabled={!!build.error} onclick={launch}>Launch</Button>
          <Button disabled={!!build.error} onclick={save}>Save</Button>
        </div>
      </Panel>

      {#if row && rowIndex !== null}
        <Panel title={row.name}>
          <TierRow
            current={MATERIALS[mat]}
            next={MATERIALS[mat + 1] ?? null}
            onprev={mat > 0 ? () => editRow(rowI, { material: MATERIALS[mat - 1].id }) : undefined}
            onnext={mat + 1 < MATERIALS.length ? () => editRow(rowI, { material: MATERIALS[mat + 1].id }) : undefined}
          />
          {#if row.is_tank}
            <label class="field">
              <span>Propellant</span>
              <select value={row.propellant ?? ''} onchange={(e) => editRow(rowI, { propellant: (e.target as HTMLSelectElement).value || null })}>
                <option value="">As built</option>
                {#each build.propellants as p (p)}<option value={p}>{PROPELLANT_NAMES[p] ?? p}</option>{/each}
              </select>
            </label>
            <label class="field">
              <span>Fill {Math.round(row.fill * 100)} %</span>
              <input type="range" min="0" max="1" step="0.05" value={row.fill} onchange={(e) => editRow(rowI, { fill: Number((e.target as HTMLInputElement).value) })} />
            </label>
            <label class="field">
              <span>Fins</span>
              <select value={row.fins} onchange={(e) => editRow(rowI, { fins: Number((e.target as HTMLSelectElement).value) })}>
                {#each [0, 2, 3, 4, 6, 8] as n (n)}<option value={n}>{n === 0 ? 'None' : `${n}, evenly round`}</option>{/each}
              </select>
            </label>
          {/if}
        </Panel>
      {/if}

      <Panel title="Saved crafts">
        <List label="Saved crafts" items={crafts.map((c) => ({ id: c, label: c }))} onpick={(c) => load(c.id)} empty="No saved crafts yet." />
        {#if message}<p class="message" role="status">{message}</p>{/if}
      </Panel>
    </div>

    <div class="bottom-left">
      <Panel title="Craft">
        {#if stats}
          <Gauge label="Mass" value={stats.mass_kg / 1000} unit="t" digits={1} />
          <Gauge label="Height" value={stats.height_m} unit="m" digits={1} />
          <Gauge label="Δv in vacuum" value={stats.delta_v_m_s} unit="m/s" status={stats.delta_v_m_s >= 9400 ? 'good' : 'normal'} />
          <Gauge label="Thrust to weight at lift-off" value={twr} digits={2} status={twr !== null && twr < 1.2 ? 'warning' : 'normal'} />
          <Tooltip text="How far the centre of pressure sits behind the centre of mass, in body widths. Above 1 it flies straight by itself; from 0 to 1 the engine's steering keeps it straight; below 0 it tries to flip.">
            <Gauge label="Stability" value={stats.stability_calibers} unit="widths" digits={1} status={stabilityStatus} />
          </Tooltip>
          <p class="figures">
            Centre of mass {stats.com_m.toFixed(1)} m, centre of pressure {stats.cop_m.toFixed(1)} m above the bottom.
            {stats.stages.length} stage{stats.stages.length === 1 ? '' : 's'}, {stats.parts} parts, cost {Math.round(stats.cost).toLocaleString()}.
          </p>
        {:else}
          <p class="hint">{inApp ? 'Fix the stack to see its figures.' : 'Open in the app to build.'}</p>
        {/if}
      </Panel>
    </div>
  {/if}

  {#if flying}
    <!-- ================= Flight and map ================= -->
    <div class="bottom-left">
      <Panel title={screen === 'map' ? 'Map' : 'Flight'}>
        {#if summary}
          {#if gauge('status')}<p class="phase" data-bad={['crashed', 'broke_up', 'failed'].includes(phase)} data-good={phase === 'orbit'}>
            <span>Status</span><span>{phase.replace('_', ' ')}</span>
          </p>{/if}
          <Gauge label="Altitude" value={summary.altitude_m / 1000} unit="km" digits={1} min={0} max={400} />
          <Gauge label="Speed" value={summary.speed_m_s} unit="m/s" min={0} max={8000} />
          <Gauge label="Orbit low point" value={apsides && apsides[0] > 0 ? apsides[0] : null} unit="km" digits={0} status={phase === 'orbit' ? 'good' : 'normal'} />
          {#if apsides && apsides[0] <= 0 && summary.altitude_m > 1000}<p class="hint">The orbit's low point is under the ground: it will come back down.</p>{/if}
          {#if gauge('high_point')}<Gauge label="Orbit high point" value={apsides ? apsides[1] : null} unit="km" digits={0} />{/if}
          {#if gauge('q')}<Gauge label="Air pressure on the nose" value={summary.dynamic_pressure_pa / 1000} unit="kPa" digits={1} />{/if}
          {#if gauge('load')}<Gauge label="Worst part load" value={summary.worst_load * 100} unit="% of limit" digits={0} status={summary.worst_load > 0.8 ? 'critical' : summary.worst_load > 0.5 ? 'warning' : 'normal'} />{/if}
          {#if gauge('dv')}<Gauge label="Δv left" value={summary.delta_v_left_m_s} unit="m/s" />{/if}
          {#if gauge('fps')}<Gauge label="Frame rate" value={fps} unit="fps" status={fps > 0 && fps < 30 ? 'warning' : 'normal'} />{/if}
        {/if}
      </Panel>
    </div>

    {#if !summary?.replay}
    <div class="controls">
      <Panel title="Controls">
        <label class="field">
          <span>Throttle {Math.round(throttle * 100)} %</span>
          <input type="range" min="0" max="1" step="0.01" bind:value={throttle} oninput={() => sendControls()} disabled={ended} />
        </label>
        <label class="field">
          <span>Tilt east {pitch}°</span>
          <input type="range" min="-90" max="90" step="1" bind:value={pitch} oninput={() => sendControls()} disabled={ended} />
        </label>
        <div class="actions">
          <Button disabled={ended || (summary?.stages_left ?? 0) === 0} onclick={() => sendControls(true)}>
            Stage{summary ? ` (${summary.stages_left} left)` : ''}
          </Button>
          <Tooltip text="Flies a gravity turn to a 300 km orbit. Moving the throttle or staging takes the controls back.">
            <Button pressed={summary?.pilot === 'to_orbit'} disabled={ended || cls?.active?.autopilot === false} onclick={() => pilot(summary?.pilot === 'to_orbit' ? 'manual' : 'to_orbit')}>Autopilot to orbit</Button>
          </Tooltip>
        </div>
      </Panel>
    </div>
    {/if}

    <div class="right">
      <Panel title="Time warp">
        <Toolbar label="Warp levels">
          {#each WARP_LEVELS as w (w)}
            <Button pressed={summary?.warp === w} disabled={ended} onclick={() => warp(w)}>{w.toLocaleString()}×</Button>
          {/each}
        </Toolbar>
        <p class="hint">
          {#if warpNote}{warpNote}{:else if summary?.on_rails}On rails: the orbit is followed exactly; any burn drops back to 1×.{:else}Up to 4× runs the full physics. Faster needs 100 km and the engines off.{/if}
        </p>
      </Panel>

      {#if screen === 'map'}
        <Panel title="Burn planner">
          <div class="actions">
            <Button pressed={burnAtHigh} onclick={() => (burnAtHigh = true)}>At high point</Button>
            <Button pressed={!burnAtHigh} onclick={() => (burnAtHigh = false)}>At low point</Button>
          </div>
          <label class="field"><span>Prograde, m/s</span><input type="number" step="1" bind:value={prograde} /></label>
          <label class="field"><span>Radial out, m/s</span><input type="number" step="1" bind:value={radial} /></label>
          <div class="actions">
            <Button onclick={planBurn}>Plan</Button>
            <Tooltip text="Plans the burn at the high point that makes the orbit round, and flies it.">
              <Button onclick={circularise}>Circularise</Button>
            </Tooltip>
            <Button disabled={!summary?.plan} onclick={() => call('clear_plan')}>Clear</Button>
          </div>
          {#if plan}
                        <p class="figures">
              Burn in {Math.max(0, plan.in_s).toFixed(0)} s{plan.burn_s !== null ? `, lasting ${plan.burn_s.toFixed(0)} s` : ''}.
              New orbit: {plan.low_km?.toFixed(0) ?? '—'} × {plan.high_km?.toFixed(0) ?? '—'} km.
            </p>
            <Button pressed={summary?.pilot === 'plan'} onclick={() => pilot(summary?.pilot === 'plan' ? 'manual' : 'plan')}>Fly the burn</Button>
          {/if}
        </Panel>
      {/if}

      {#if failure}
        <Panel title="What broke">
          <p class="figures">
            <strong>{pretty(failure.part)}</strong> failed in {failure.kind} at {seconds(failure.tick).toFixed(1)} s:
            all its loads together reached {(failure.share * 100).toFixed(0)} % of what it could take.
          </p>
          <div class="bar" role="img" aria-label="Load {(failure.share * 100).toFixed(0)} percent of the limit">
            <span style="inline-size: {Math.min(100, (100 / Math.max(failure.share, 1)) * 1)}%"></span>
            <span class="over" style="inline-size: {Math.min(100, 100 - 100 / Math.max(failure.share, 1))}%"></span>
          </div>
          <p class="hint">
            {failure.kind[0].toUpperCase() + failure.kind.slice(1)} alone was {(failure.load / 1e6).toFixed(2)} of {(failure.limit / 1e6).toFixed(2)} {failure.kind === 'bending' ? 'MN·m' : 'MN'}{failure.share > failure.load / failure.limit + 0.01 ? '; the other loads on it took it over the limit' : ''}.
          </p>
          <Button onclick={replayBreakUp}>Replay the break-up</Button>
        </Panel>
      {/if}
    </div>

    <div class="recorder">
      <Panel title="Recorder">
        <div class="actions">
          <select aria-label="Graph" bind:value={graph}>
            {#each GRAPHS as g (g.id)}<option value={g.id}>{g.label}</option>{/each}
          </select>
          {#if summary?.scrubbing}<Button onclick={() => scrubTo(null)}>Back to live</Button>{/if}
        </div>
        <Graph
          points={graphPoints}
          label={graphInfo.label}
          unit={graphInfo.unit}
          at={summary ? seconds(summary.tick) : null}
        />
        {#if summary}
          <input
            class="scrubber"
            type="range"
            aria-label="Flight time"
            min="0"
            max={summary.last_tick}
            step="6"
            value={summary.tick}
            oninput={(e) => scrubTo(Number((e.target as HTMLInputElement).value))}
          />
          <p class="hint">{seconds(summary.tick).toFixed(1)} s of {seconds(summary.last_tick).toFixed(1)} s{summary.scrubbing ? ', replayed' : ''}.</p>
        {/if}
      </Panel>
    </div>
  {/if}

  {#if summary?.replay}
    <div class="banner">
      <Panel title="Replay">
        <p class="figures">{replayLine}</p>
        <div class="actions"><Button primary onclick={backToDashboard}>Back to the results</Button></div>
      </Panel>
    </div>
  {:else if cls?.active && panel === 'none'}
    <div class={["mission", { aside: flying }]}>
      <Panel title="Mission: {cls.active.title}">
        <div class="card">
          <PixelLoop scene={cls.active.goal.toLowerCase().includes('orbit') ? 'orbit' : 'title'} width={48} height={27} scale={2} seed={cls.active.art} label="Card art for {cls.active.title}" />
          <p class="figures">{cls.active.brief || cls.active.goal}</p>
        </div>
        <p class="figures">Goal: {cls.active.goal}. {cls.active.judge}.</p>
        {#if summary?.goal}
          <p class={['coach', { good: summary.goal.met }]} role="status">{summary.goal.met ? 'Goal reached: hand it in.' : `Not yet: ${summary.goal.text}.`}</p>
        {/if}
        {#if !flying && cls.active.rules.length}<ul class="hints">{#each cls.active.rules as r (r)}<li>{r}</li>{/each}</ul>{/if}
        {#if cls.active.hints.length}
          <ol class="hints">
            {#each cls.active.hints.slice(0, hintStep['class'] ?? 0) as h, i (i)}<li>{h}</li>{/each}
          </ol>
          {#if (hintStep['class'] ?? 0) < cls.active.hints.length}
            <Button onclick={() => (hintStep = { ...hintStep, class: (hintStep['class'] ?? 0) + 1 })}>{(hintStep['class'] ?? 0) === 0 ? 'Hint' : 'Another hint'}</Button>
          {/if}
        {/if}
        <div class="actions">
          {#if flying}<Button primary disabled={handing || !summary} onclick={handIn}>{handing ? 'Checking the run…' : 'Hand in this run'}</Button>{/if}
          <Button onclick={leaveMission}>Leave the mission</Button>
        </div>
        {#if handed}
          <p class={['coach', { good: handed.passed }]} role="status">{handed.summary}{handed.score !== null && handed.score_label ? ` ${handed.score_label}: ${handed.score.toLocaleString()}.` : ''}</p>
          <p class="hint">{handed.sent ? 'The school server has it.' : handed.queued ? 'The server could not be reached: it waits on this computer and is sent later.' : 'Not sent: join your class to send runs.'}</p>
        {/if}
      </Panel>
    </div>
  {:else if started && mode === 'discovery' && panel === 'none'}
    <div class={["mission", { aside: flying }]}>
      <Panel title="Mission: {MISSION.title}">
        <div class="card">
          <PixelLoop scene="orbit" width={48} height={27} scale={2} label="A craft going round the Earth" />
          <p class="figures">{situation === 'in_orbit' ? MISSION.done : MISSION.goal}</p>
        </div>
        {#if coach}
          <p class="coach">{coach.title}</p>
          <ol class="hints">
            {#each shownHints as h, i (i)}<li>{h}</li>{/each}
          </ol>
          {#if shownHints.length < 3}
            <Button onclick={nextHint}>{shownHints.length === 0 ? 'Hint' : 'Another hint'}</Button>
          {/if}
        {:else if situation === 'in_orbit'}
          <p class="coach good">Mission complete.</p>
        {/if}
      </Panel>
    </div>
  {/if}

  {#if showWords}
    <div class="words">
      <Panel title="Words">
        <dl>
          {#each GLOSSARY as t (t.en)}
            <dt><span>{t.en}</span> <span lang="ur" dir="rtl">{t.ur}</span></dt>
            <dd>{t.meaning}</dd>
          {/each}
        </dl>
      </Panel>
    </div>
  {/if}

  {#if !started}
    <div class="title">
      <Panel title="Sandbox" solid>
        <PixelLoop scene="title" width={96} height={54} scale={4} label="A rocket lifting off into space" />
        <p class="tagline">Build rockets from real parts and real chemistry. Fly them, break them, and find out why.</p>
        <div class="choose" role="group" aria-label="How much to show">
          <Button pressed={depth === 'explorer'} onclick={() => (depth = 'explorer')}>Explorer: the main readings</Button>
          <Button pressed={depth === 'standard'} onclick={() => (depth = 'standard')}>Standard: every reading</Button>
        </div>
        <div class="choose">
          <Button primary onclick={() => begin('discovery')}>Discovery: missions with hints</Button>
          <Button onclick={() => begin('sandbox')}>Sandbox: build anything</Button>
        </div>
      </Panel>
    </div>
  {/if}

  {#if panel === 'class'}
    <div class="classpanel">
      <ClassPanel {cls} onchange={(c) => (cls = c)} onstart={startedMission} onresume={resumed} onclose={() => (panel = 'none')} />
    </div>
  {:else if panel === 'teacher'}
    <Teacher
      kit={build?.kit ?? []}
      propellants={build?.propellants ?? []}
      propellantName={(p) => PROPELLANT_NAMES[p] ?? p}
      onreplay={replayOpened}
      onclose={() => (panel = 'none')}
    />
  {:else if panel === 'settings'}
    <div class="settings"><Settings settings={access} onchange={setAccess} onclose={() => (panel = 'none')} /></div>
  {/if}

  {#if captions.length}
    <div class="captions" aria-live="polite">
      {#each captions as c (c.id)}<p>{c.text}</p>{/each}
    </div>
  {/if}

  {#if frame?.selected && picked}
    <!-- The page is zoomed by the text size: world points are in screen pixels. -->
    <Inspector
      anchor={frame.anchor ? [frame.anchor[0] / access.text_scale, frame.anchor[1] / access.text_scale] : null}
      visible={frame.anchor_visible}
      title="Inspector"
      viewport={{ ...viewport, width: viewport.width / access.text_scale, height: viewport.height / access.text_scale }}
    >
      <p class="name">{pretty(picked.name)}</p>
      <p class="figures">
        {picked.material}, {Math.round(picked.mass_kg).toLocaleString()} kg{picked.propellant_kg > 0 ? `, of it ${Math.round(picked.propellant_kg).toLocaleString()} kg propellant` : ''}.
        {picked.attached ? '' : 'No longer attached.'}
      </p>
      <p class="hint">Takes {(picked.axial_strength_n / 1e6).toFixed(1)} MN along its axis and {(picked.bend_strength_nm / 1e6).toFixed(1)} MN·m in bending.</p>
    </Inspector>
  {/if}
</main>

<style>
  main {
    position: relative;
    height: 100%;
  }
  .top {
    position: absolute;
    inset-block-start: 16px;
    inset-inline-start: 16px;
  }
  .left,
  .right {
    position: absolute;
    inset-block-start: 96px;
    display: grid;
    gap: 8px;
    max-block-size: calc(100% - 112px);
    overflow-y: auto;
  }
  .left {
    inset-inline-start: 16px;
    inline-size: 260px;
    max-block-size: calc(100% - 420px);
  }
  .right {
    inset-inline-end: 16px;
    inline-size: 280px;
  }
  .bottom-left {
    position: absolute;
    inset-inline-start: 16px;
    inset-block-end: 16px;
    inline-size: 270px;
  }
  .bottom-left :global(.panel) {
    display: grid;
    gap: 6px;
  }
  .controls {
    position: absolute;
    inset-inline-start: 302px;
    inset-block-end: 16px;
    inline-size: 280px;
  }
  .recorder {
    position: absolute;
    inset-inline-start: 598px;
    inset-block-end: 16px;
    inline-size: 340px;
  }
  .title {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: rgba(3, 5, 10, 0.55);
  }
  .title :global(.panel) {
    display: grid;
    gap: 12px;
    justify-items: center;
    max-inline-size: 420px;
  }
  .tagline {
    margin: 0;
    text-align: center;
    color: var(--text-solid-secondary);
  }
  .choose {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    justify-content: center;
  }
  .mission {
    position: absolute;
    inset-block-start: 16px;
    inset-inline-start: 612px;
    inline-size: 356px;
  }
  .mission.aside {
    inset-block-start: 112px;
    inset-inline-start: 16px;
    inline-size: 270px;
  }
  .classpanel,
  .settings {
    position: absolute;
    inset-block-start: 96px;
    inset-inline-start: 50%;
    transform: translateX(-50%);
    inline-size: 440px;
    max-block-size: calc(100% - 120px);
    overflow-y: auto;
  }
  .banner {
    position: absolute;
    inset-block-start: 16px;
    inset-inline-start: 50%;
    transform: translateX(-50%);
    inline-size: 420px;
  }
  .captions {
    position: absolute;
    inset-block-end: 220px;
    inset-inline-start: 50%;
    transform: translateX(-50%);
    display: grid;
    gap: 4px;
    justify-items: center;
    pointer-events: none;
  }
  .captions p {
    margin: 0;
    padding: 4px 10px;
    border-radius: 6px;
    background: rgba(0, 0, 0, 0.75);
    color: #fff;
    font-size: 15px;
  }
  .card {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .card .figures {
    margin: 0;
  }
  .coach {
    margin: 8px 0 0;
    font-weight: 600;
  }
  .coach.good {
    color: var(--status-good);
  }
  .hints {
    margin: 4px 0 8px;
    padding-inline-start: 20px;
    font-size: 13px;
    display: grid;
    gap: 4px;
  }
  .words {
    position: absolute;
    inset-block-start: 96px;
    inset-inline-start: 50%;
    transform: translateX(-50%);
    inline-size: 420px;
    max-block-size: calc(100% - 200px);
    overflow-y: auto;
  }
  dl {
    margin: 0;
    display: grid;
    gap: 2px;
    font-size: 13px;
  }
  dt {
    display: flex;
    justify-content: space-between;
    font-weight: 600;
    margin-block-start: 6px;
  }
  dt [lang='ur'] {
    font-weight: 400;
    font-size: 15px;
  }
  dd {
    margin: 0;
    color: var(--text-secondary);
  }
  .phase {
    display: flex;
    justify-content: space-between;
    margin: 0;
  }
  .phase span:first-child {
    color: var(--text-secondary);
  }
  .phase span:last-child {
    text-transform: capitalize;
    font-weight: 600;
  }
  .phase[data-bad='true'] span:last-child {
    color: var(--status-critical);
  }
  .phase[data-good='true'] span:last-child {
    color: var(--status-good);
  }
  .name {
    margin: 0 0 6px;
    font-weight: 600;
  }
  .hint,
  .message,
  .figures {
    margin: 6px 0 0;
    font-size: 13px;
    color: var(--text-secondary);
  }
  .figures {
    color: var(--text-primary);
  }
  .error {
    margin: 6px 0 0;
    font-size: 13px;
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
  .stack {
    list-style: none;
    margin: 8px 0 0;
    padding: 0;
    display: grid;
    gap: 2px;
  }
  .stack li {
    display: flex;
    gap: 4px;
  }
  .row {
    flex: 1;
    display: flex;
    justify-content: space-between;
    text-align: start;
  }
  .row[aria-pressed='true'] {
    box-shadow: inset 0 0 0 2px var(--glass-focus);
  }
  .tag {
    color: var(--text-secondary);
    font-size: 12px;
  }
  .row-tools {
    display: flex;
    gap: 2px;
  }
  button.row,
  .row-tools button {
    font: inherit;
    font-size: 13px;
    color: inherit;
    background: rgba(0, 0, 0, 0.2);
    border: 1px solid var(--glass-edge);
    border-radius: 6px;
    padding: 3px 8px;
    cursor: pointer;
  }
  .row-tools button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  button:focus-visible {
    outline: 2px solid var(--glass-focus);
    outline-offset: 2px;
  }
  .bar {
    display: flex;
    block-size: 8px;
    margin-block-start: 6px;
    border-radius: 4px;
    overflow: hidden;
    background: rgba(0, 0, 0, 0.3);
  }
  .bar span {
    background: var(--status-warning);
  }
  .bar .over {
    background: var(--status-critical);
  }
  .scrubber {
    inline-size: 100%;
  }
  input,
  select {
    font: inherit;
    color: inherit;
    background: rgba(0, 0, 0, 0.25);
    border: 1px solid var(--glass-edge);
    border-radius: 6px;
    padding: 4px 8px;
    min-inline-size: 0;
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
</style>
