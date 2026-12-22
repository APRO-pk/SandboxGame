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
  import { GLOSSARY, meaningOf } from './learn/glossary';
  import { t, tn, tb, tid, tnum } from './i18n/lang.svelte';
  import { en as TABLE } from './i18n/en';
  import {
    GAUGES,
    missionIn,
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
  import LabPanel from './lab/LabPanel.svelte';
  import PropellantPanel from './lab/PropellantPanel.svelte';
  import WorkPanel from './lab/WorkPanel.svelte';
  import VehiclesScreen from './vehicles/VehiclesScreen.svelte';
  import ExploreScreen from './explore/ExploreScreen.svelte';
  import WorldsScreen from './worlds/WorldsScreen.svelte';
  import GameScreen from './game/GameScreen.svelte';
  import LessonsScreen from './lessons/LessonsScreen.svelte';
  import { captionsBetween, type Moment } from './class/captions';
  import {
    call,
    inApp,
    on,
    reportPanels,
    type AccessSettings,
    type LabSummary,
    type BuilderState,
    type ClassState,
    type FrameInfo,
    type HandInResult,
    type ReplayInfo,
    type PartInfo,
    type Screen,
    type Subassembly,
    type Overlay,
    type StackRow,
    type Summary,
    type View,
  } from './world/bridge';

  const WARP_LEVELS = [1, 2, 3, 4, 10, 100, 1000, 10000, 100000];
  const GRAPHS: { id: string; unit: string; scale: number }[] = [
    { id: 'altitude', unit: 'km', scale: 1 / 1000 },
    { id: 'speed', unit: 'm/s', scale: 1 },
    { id: 'dynamic_pressure', unit: 'kPa', scale: 1 / 1000 },
    { id: 'g_load', unit: 'g', scale: 1 },
    { id: 'load', unit: 'limit', scale: 1 },
    { id: 'angle_of_attack', unit: '°', scale: 180 / Math.PI },
    { id: 'mass', unit: 't', scale: 1 / 1000 },
  ];
  const graphLabel = (id: string) => t(`graph.${id}` as Parameters<typeof t>[0]);
  const graphUnit = (u: string) => (u === 'limit' ? t('unit.limit') : u);
  /** A built-in pair's name, or a lab propellant's own name. */
  const propName = (id: string) => build?.lab_propellants.find((p) => p.id === id)?.name ?? tid('prop', id);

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
  // Undo for build edits: pre-change snapshots of the stack, newest last.
  let history = $state<{ rows: StackRow[]; name: string }[]>([]);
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
  let viewport = $state({ width: window.innerWidth, height: window.innerHeight });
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

  const flying = $derived(screen === 'flight' || screen === 'map');
  const inLab = $derived(screen === 'lab');
  /** The current screen's name, to root the heading outline for screen readers. */
  const screenTitle = $derived(
    `top.${screen}` in TABLE ? t(`top.${screen}` as Parameters<typeof t>[0]) : screen,
  );
  let labOpened = $state<LabSummary | null>(null);
  // The lab's two benches: the experiments, and the propellant workshop.
  type LabMode = 'bench' | 'work' | 'propellants';
  let labMode = $state<LabMode>((localStorage.getItem('labMode') as LabMode) ?? 'bench');
  /** An equation sent from the bench to "Work it out". */
  let workEquation = $state('');
  function setLabMode(m: LabMode) {
    labMode = m;
    localStorage.setItem('labMode', m);
  }
  const phase = $derived(summary?.phase ?? 'ready');
  const ended = $derived(['landed', 'crashed', 'broke_up', 'failed'].includes(phase));
  const apsides = $derived(summary?.apsides_km ?? null);
  const graphInfo = $derived(GRAPHS.find((g) => g.id === graph) ?? GRAPHS[0]);
  const seconds = (t: number) => t / 60;

  // ---- Builder ----------------------------------------------------------

  async function refreshBuilder() {
    build = (await call('builder')) ?? build;
  }

  async function setStack(rows: StackRow[], keep: number | null = rowIndex, name = build?.name ?? t('build.default_name')) {
    const before = build ? { rows: build.stack.map((r) => ({ ...r })), name: build.name } : null;
    try {
      const next = await call('set_stack', { name: name.trim() || t('build.default_name'), rows });
      if (next) {
        if (before) {
          history.push(before);
          if (history.length > 50) history.shift();
        }
        build = next;
      }
      rowIndex = keep !== null && keep < rows.length ? keep : null;
    } catch (e) {
      message = said(e);
    }
  }

  /** Step the stack back to the snapshot before the last edit. */
  async function undoBuild() {
    const prev = history.pop();
    if (!prev) return;
    try {
      const next = await call('set_stack', { name: prev.name, rows: prev.rows });
      if (next) build = next;
      rowIndex = null;
    } catch (e) {
      message = said(e);
    }
  }

  /** Part names from the app carry propellant ids: say them in words. */
  const pretty = (name: string) => tb(name);
  /** A stack row's name: the kit part's. */
  const rowName = (r: StackRow) => (r.id ? tid('kit', r.id) : r.name);
  /** An error or sentence from the app. */
  const said = (e: unknown) => String(e);
  const capital = (w: string) => w.charAt(0).toUpperCase() + w.slice(1);
  /** The judge's score label ("launch mass, t"). */
  const scoreLabel = (l: string) => (`score.${l}` in TABLE ? t(`score.${l}` as Parameters<typeof t>[0]) : capital(l));

  function rows(): StackRow[] {
    return (build?.stack ?? []).map((r) => ({ ...r }));
  }

  function addPart(id: string) {
    const r = rows();
    const at = rowIndex === null ? r.length : rowIndex + 1;
    r.splice(at, 0, { id, name: '', material: 'aluminium', propellant: null, fill: 1, fins: 0, is_tank: false, is_engine: false });
    void setStack(r, at);
  }

  // ---- Subassemblies: saved groups of rows ----
  let groups = $state<Subassembly[]>([]);
  let groupName = $state('');
  async function loadGroups() {
    try { groups = (await call('subassemblies')) ?? []; } catch { groups = []; }
  }
  async function saveGroup() {
    if (rowIndex === null) return;
    try {
      groups = (await call('subassembly_save', { name: groupName.trim(), rows: rows().slice(0, rowIndex + 1) })) ?? groups;
      groupName = '';
    } catch (e) {
      message = said(e);
    }
  }
  function insertGroup(g: Subassembly) {
    const r = rows();
    const at = rowIndex === null ? r.length : rowIndex + 1;
    r.splice(at, 0, ...g.rows.map((x) => ({ ...x })));
    void setStack(r, at + g.rows.length - 1);
  }
  async function deleteGroup(name: string) {
    try { groups = (await call('subassembly_delete', { name })) ?? groups; } catch (e) { message = said(e); }
  }
  let overlay = $state<Overlay>('off');
  function setOverlay(o: Overlay) {
    overlay = overlay === o ? 'off' : o;
    void call('set_overlay', { overlay });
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
    history = [];
  }

  async function refreshCrafts() {
    crafts = (await call('list_crafts')) ?? [];
  }

  async function save() {
    try {
      const info = await call('save_craft', { name: (build?.name ?? '').trim() || t('build.default_name') });
      if (info) message = t('build.saved', { name: info.name });
      await refreshCrafts();
    } catch (e) {
      message = said(e);
    }
  }

  async function load(name: string) {
    try {
      build = (await call('load_craft', { name })) ?? build;
      rowIndex = null;
      history = [];
      message = t('build.loaded', { name });
    } catch (e) {
      message = said(e);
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
      message = said(e);
    }
  }

  /** Opens the lab on the last experiment, or the first. */
  async function openLab() {
    try {
      labOpened = (await call('lab_open', { id: localStorage.getItem('lab') ?? 'gas_volume' })) ?? labOpened;
      screen = 'lab';
      summary = null;
    } catch (e) {
      message = said(e);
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
      message = said(e);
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
      warpNote = said(e);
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
      message = said(e);
    }
  }

  async function planBurn() {
    try {
      await call('plan_burn', { at_high: burnAtHigh, prograde_m_s: prograde, radial_m_s: radial });
    } catch (e) {
      message = said(e);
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
      message = said(e);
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
      message = said(e);
    }
  }

  async function handIn() {
    handing = true;
    try {
      handed = await call('hand_in');
      await refreshClass();
    } catch (e) {
      message = said(e);
    } finally {
      handing = false;
    }
  }

  async function leaveMission() {
    cls = (await call('leave_mission')) ?? cls;
  }

  function startedMission(b: BuilderState) {
    build = b;
    history = [];
    screen = 'build';
    summary = null;
    handed = null;
    rowIndex = null;
    panel = 'none';
    started = true;
  }

  const hidden = (s: string) => !!cls?.controls.hidden.includes(s);
  let vehiclesTab = $state<'satellite' | 'docking' | 'aircraft' | 'rover'>('satellite');
  let worldsTab = $state<'solar' | 'rules' | 'sky'>('solar');

  /** Opens where a lesson starts: build, lab:<id>, vehicles:<kind> or worlds:<tab>. */
  async function openLesson(target: string) {
    const [where, what] = target.split(':');
    if (where === 'build') return playedChallenge();
    if (where === 'lab') {
      localStorage.setItem('lab', what);
      return openLab();
    }
    if (where === 'vehicles') vehiclesTab = what as typeof vehiclesTab;
    if (where === 'worlds') worldsTab = what as typeof worldsTab;
    await show(where as Screen);
  }

  async function playedChallenge() {
    try {
      await refreshBuilder();
      cls = await call('class_state');
      screen = 'build';
      summary = null;
      handed = null;
      started = true;
    } catch (e) {
      message = String(e);
    }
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
    const heard = captionsBetween(lastMoment, now);
    lastMoment = now;
    if (!access.captions || heard.length === 0) return;
    for (const text of heard) {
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
      on('autosaved', () => (message = t('build.autosaved'))),
      on('class_changed', (c) => (cls = c)),
      on('unlocked', (u) => { if (u.length) message = u.map((x) => `New ${x.kind === 'badge' ? 'badge' : 'codex page'}: ${x.title}`).join(' · '); }),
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
      const typing = (e.target as Element).closest('input, select, textarea');
      if ((e.ctrlKey || e.metaKey) && !e.shiftKey && e.key.toLowerCase() === 'z' && !typing) {
        if (screen === 'build' && history.length > 0) {
          e.preventDefault();
          void undoBuild();
        }
        return;
      }
      if (!flying || summary?.replay || typing) return;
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
  const MISSION = missionIn();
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
      ? t('replay.line', { student: replay.student, title: replay.title, summary: replay.summary }) +
          (replay.verified ? '' : ` ${t('replay.not_verified')}`)
      : t('replay.default'),
  );
</script>

<main style="zoom: {access.text_scale}">
  <h1 class="sr-only">{t('app.name')} — {screenTitle}</h1>
  <div class="top">
    <Panel title={t('app.name')}>
      <div class="bars">
        <Toolbar label={t('top.nav')}>
          <Button pressed={screen === 'build'} onclick={() => show('build')}>{t('top.build')}</Button>
          <Button pressed={screen === 'flight'} disabled={!summary} onclick={() => show('flight')}>{t('top.flight')}</Button>
          <Button pressed={screen === 'map'} disabled={!summary} onclick={() => show('map')}>{t('top.map')}</Button>
          {#if !hidden('lab')}
            <Tooltip text={t('top.lab_tip')}>
              <Button pressed={inLab} onclick={openLab}>{t('top.lab')}</Button>
            </Tooltip>
          {/if}
          {#if !hidden('vehicles')}<Button pressed={screen === 'vehicles'} onclick={() => show('vehicles')}>{t('top.vehicles')}</Button>{/if}
          {#if !hidden('explore')}<Button pressed={screen === 'explore'} onclick={() => show('explore')}>{t('top.explore')}</Button>{/if}
          {#if !hidden('worlds')}<Button pressed={screen === 'worlds'} onclick={() => show('worlds')}>{t('top.worlds')}</Button>{/if}
          {#if !hidden('game')}<Button pressed={screen === 'game'} onclick={() => show('game')}>{t('top.game')}</Button>{/if}
          <Button pressed={screen === 'lessons'} onclick={() => show('lessons')}>{t('top.lessons')}</Button>
        </Toolbar>
        <div class="row2">
          <Toolbar label={t('top.view')}>
            <Tooltip text={t('top.depth_tip')}>
              <Button small pressed={depth === 'standard'} onclick={() => { depth = depth === 'standard' ? 'explorer' : 'standard'; localStorage.setItem('depth', depth); }}>
                {depth === 'standard' ? t('top.depth_standard') : t('top.depth_explorer')}
              </Button>
            </Tooltip>
            <Tooltip text={t('top.words_tip')}>
              <Button small pressed={showWords} onclick={() => (showWords = !showWords)}>{t('top.words')}</Button>
            </Tooltip>
            <Tooltip text={t('top.blur_tip')}>
              <Button small pressed={blur} onclick={() => { blur = !blur; void call('set_blur', { on: blur }); }}>{t('top.blur')}</Button>
            </Tooltip>
            <Tooltip text={t('top.low_detail_tip')}>
              <Button small pressed={lowDetail} onclick={() => { lowDetail = !lowDetail; void call('set_low_detail', { on: lowDetail }); }}>{t('top.low_detail')}</Button>
            </Tooltip>
            {#if flying}
              <span class="div" aria-hidden="true"></span>
              <Tooltip text={t('top.stress_tip')}>
                <Button small pressed={overlay === 'stress'} onclick={() => setOverlay('stress')}>{t('top.stress')}</Button>
              </Tooltip>
              <Tooltip text={t('top.heat_tip')}>
                <Button small pressed={overlay === 'heat'} onclick={() => setOverlay('heat')}>{t('top.heat')}</Button>
              </Tooltip>
              <Tooltip text={t('top.forces_tip')}>
                <Button small pressed={forces} onclick={() => { forces = !forces; void call('set_arrows', { on: forces }); }}>{t('top.forces')}</Button>
              </Tooltip>
            {/if}
          </Toolbar>
          <span class="div" aria-hidden="true"></span>
          <Toolbar label={t('top.modes')}>
            <Tooltip text={t('top.class_tip')}>
              <Button small pressed={panel === 'class'} onclick={() => (panel = panel === 'class' ? 'none' : 'class')}>
                {cls && cls.queued > 0 ? t('top.class_waiting', { n: cls.queued }) : t('top.class')}
              </Button>
            </Tooltip>
            <Tooltip text={t('top.teacher_tip')}>
              <Button small pressed={panel === 'teacher'} onclick={() => (panel = panel === 'teacher' ? 'none' : 'teacher')}>{t('top.teacher')}</Button>
            </Tooltip>
            <Button small pressed={panel === 'settings'} onclick={() => (panel = panel === 'settings' ? 'none' : 'settings')}>{t('top.settings')}</Button>
          </Toolbar>
        </div>
      </div>
    </Panel>
    {#if flying && overlay !== 'off'}
      <div class="legend" role="note">
        <span>{overlay === 'stress' ? 'Share of strength in use' : 'Skin temperature, share of 500 K'}</span>
        <span class="ramp"></span><span>0</span><span>½</span><span>limit</span>
      </div>
    {/if}
  </div>

  {#if screen === 'build' && build}
    <!-- ================= Build ================= -->
    <div class="left">
      <Panel title={t('build.templates')}>
        <div class="actions">
          {#each build.templates as tp (tp.id)}
            <Tooltip text={tid('template', tp.id, true)}><Button onclick={() => useTemplate(tp.id)}>{tid('template', tp.id)}</Button></Tooltip>
          {/each}
        </div>
      </Panel>
      <Panel title={t('build.parts')}>
        <p class="hint">{t('build.parts_hint')}</p>
        <List label={t('build.kit')} items={build.kit.map((k) => ({ id: k.id, label: tid('kit', k.id) }))} onpick={(k) => addPart(k.id)} />
      </Panel>
    </div>

    <div class="right">
      <Panel title={t('build.stack')}>
        <label class="field">
          <span>{t('build.name')}</span>
          <input
            value={build.name}
            maxlength="64"
            onchange={(e) => setStack(rows(), rowIndex, (e.target as HTMLInputElement).value)}
          />
        </label>
        <ol class="stack" aria-label={t('build.stack_label')}>
          {#each build.stack.map((r, i) => ({ r, i })).reverse() as { r, i } (i)}
            <li>
              <button class="row" aria-pressed={rowIndex === i} onclick={() => (rowIndex = rowIndex === i ? null : i)}>
                <span>{rowName(r)}</span>
                {#if r.fins > 0}<span class="tag">{t('build.fins_tag', { n: r.fins })}</span>{/if}
              </button>
              <span class="row-tools">
                <button aria-label={t('build.move_up', { name: rowName(r) })} onclick={() => moveRow(i, 1)} disabled={i === build.stack.length - 1}>↑</button>
                <button aria-label={t('build.move_down', { name: rowName(r) })} onclick={() => moveRow(i, -1)} disabled={i === 0}>↓</button>
                <button aria-label={t('build.remove', { name: rowName(r) })} onclick={() => removeRow(i)}>✕</button>
              </span>
            </li>
          {/each}
        </ol>
        {#if build.error}<p class="error" role="alert">{build.error}</p>{/if}
        <div class="actions">
          <Button primary disabled={!!build.error} onclick={launch}>{t('build.launch')}</Button>
          <Button disabled={!!build.error} onclick={save}>{t('common.save')}</Button>
          <Tooltip text={t('build.undo_tip')}>
            <Button small disabled={history.length === 0} onclick={undoBuild}>{t('build.undo')}</Button>
          </Tooltip>
        </div>
        <details class="groups" ontoggle={(e) => { if ((e.target as HTMLDetailsElement).open) void loadGroups(); }}>
          <summary>{t('build.groups')}</summary>
          <p class="hint">{t('build.groups_hint')}</p>
          <label class="field"><span>{t('build.group_name')}</span><input bind:value={groupName} maxlength="64" placeholder={t('build.group_name_eg')} /></label>
          <Button small disabled={rowIndex === null || !groupName.trim()} onclick={saveGroup}>{t('build.save_group')}</Button>
          <ul>
            {#each groups as g (g.name)}
              <li><span>{t('build.group_parts', { name: g.name, n: g.rows.length })}</span>
                <Button small onclick={() => insertGroup(g)}>{t('build.insert')}</Button>
                <button aria-label={t('build.delete_group', { name: g.name })} onclick={() => deleteGroup(g.name)}>✕</button></li>
            {:else}<li class="hint">{t('build.no_groups')}</li>{/each}
          </ul>
        </details>
      </Panel>

      {#if row && rowIndex !== null}
        <Panel title={rowName(row)}>
          <TierRow
            current={{ ...MATERIALS[mat], name: tid('material', MATERIALS[mat].id) }}
            next={MATERIALS[mat + 1] ? { ...MATERIALS[mat + 1], name: tid('material', MATERIALS[mat + 1].id) } : null}
            onprev={mat > 0 ? () => editRow(rowI, { material: MATERIALS[mat - 1].id }) : undefined}
            onnext={mat + 1 < MATERIALS.length ? () => editRow(rowI, { material: MATERIALS[mat + 1].id }) : undefined}
          />
          {#if row.is_tank || row.is_engine}
            <label class="field">
              <span>{row.is_engine ? t('build.burns') : t('build.propellant')}</span>
              <select value={row.propellant ?? ''} onchange={(e) => editRow(rowI, { propellant: (e.target as HTMLSelectElement).value || null })}>
                <option value="">{t('build.as_built')}</option>
                {#each build.propellants as p (p)}<option value={p}>{propName(p)}</option>{/each}
              </select>
            </label>
          {/if}
          {#if row.is_tank}
            <label class="field">
              <span>{t('build.fill', { n: Math.round(row.fill * 100) })}</span>
              <input type="range" min="0" max="1" step="0.05" value={row.fill} onchange={(e) => editRow(rowI, { fill: Number((e.target as HTMLInputElement).value) })} />
            </label>
            <label class="field">
              <span>{t('build.fins')}</span>
              <select value={row.fins} onchange={(e) => editRow(rowI, { fins: Number((e.target as HTMLSelectElement).value) })}>
                {#each [0, 2, 3, 4, 6, 8] as n (n)}<option value={n}>{n === 0 ? t('common.none') : t('build.fins_even', { n })}</option>{/each}
              </select>
            </label>
          {/if}
        </Panel>
      {/if}

      <Panel title={t('build.saved_crafts')}>
        <List label={t('build.saved_crafts')} items={crafts.map((c) => ({ id: c, label: c }))} onpick={(c) => load(c.id)} empty={t('build.no_crafts')} />
        {#if message}<p class="message" role="status">{message}</p>{/if}
      </Panel>
    </div>

    <div class="bottom-left">
      <Panel title={t('build.craft')}>
        {#if stats}
          <Gauge label={t('build.mass')} value={stats.mass_kg / 1000} unit="t" digits={1} />
          <Gauge label={t('build.height')} value={stats.height_m} unit="m" digits={1} />
          <Gauge label={t('build.dv')} value={stats.delta_v_m_s} unit="m/s" status={stats.delta_v_m_s >= 9400 ? 'good' : 'normal'} />
          <Gauge label={t('build.twr')} value={twr} digits={2} status={twr !== null && twr < 1.2 ? 'warning' : 'normal'} />
          <Tooltip text={t('build.stability_tip')}>
            <Gauge label={t('build.stability')} value={stats.stability_calibers} unit={t('build.stability_unit')} digits={1} status={stabilityStatus} />
          </Tooltip>
          <p class="figures">
            {t('build.figures', { com: stats.com_m.toFixed(1), cop: stats.cop_m.toFixed(1) })}
            {tn('build.counts', stats.stages.length, { parts: stats.parts, cost: tnum(Math.round(stats.cost)) })}
          </p>
        {:else}
          <p class="hint">{inApp ? t('build.fix_stack') : t('build.open_app')}</p>
        {/if}
      </Panel>
    </div>
  {/if}

  {#if flying}
    <!-- ================= Flight and map ================= -->
    <div class="bottom-left">
      <Panel title={screen === 'map' ? t('flight.map_title') : t('flight.flight_title')}>
        {#if summary}
          {#if gauge('status')}<p class="phase" data-bad={['crashed', 'broke_up', 'failed'].includes(phase)} data-good={phase === 'orbit'}>
            <span>{t('flight.status')}</span><span>{t(`phase.${phase}` as Parameters<typeof t>[0])}</span>
          </p>{/if}
          <Gauge label={t('flight.altitude')} value={summary.altitude_m / 1000} unit="km" digits={1} min={0} max={400} />
          <Gauge label={t('flight.speed')} value={summary.speed_m_s} unit="m/s" min={0} max={8000} />
          <Gauge label={t('flight.low_point')} value={apsides && apsides[0] > 0 ? apsides[0] : null} unit="km" digits={0} status={phase === 'orbit' ? 'good' : 'normal'} />
          {#if apsides && apsides[0] <= 0 && summary.altitude_m > 1000}<p class="hint">{t('flight.under_ground')}</p>{/if}
          {#if gauge('high_point')}<Gauge label={t('flight.high_point')} value={apsides ? apsides[1] : null} unit="km" digits={0} />{/if}
          {#if gauge('q')}<Gauge label={t('flight.q')} value={summary.dynamic_pressure_pa / 1000} unit="kPa" digits={1} />{/if}
          {#if gauge('load')}<Gauge label={t('flight.load')} value={summary.worst_load * 100} unit={t('flight.load_unit')} digits={0} status={summary.worst_load > 0.8 ? 'critical' : summary.worst_load > 0.5 ? 'warning' : 'normal'} />{/if}
          {#if gauge('dv')}<Gauge label={t('flight.dv_left')} value={summary.delta_v_left_m_s} unit="m/s" />{/if}
          {#if gauge('fps')}<Gauge label={t('flight.fps')} value={fps} unit="fps" status={fps > 0 && fps < 30 ? 'warning' : 'normal'} />{/if}
        {/if}
      </Panel>
    </div>

    {#if !summary?.replay}
    <div class="controls">
      <Panel title={t('flight.controls')}>
        <label class="field">
          <span>{t('flight.throttle', { n: Math.round(throttle * 100) })}</span>
          <input type="range" min="0" max="1" step="0.01" bind:value={throttle} oninput={() => sendControls()} disabled={ended} />
        </label>
        <label class="field">
          <span>{t('flight.tilt', { n: pitch })}</span>
          <input type="range" min="-90" max="90" step="1" bind:value={pitch} oninput={() => sendControls()} disabled={ended} />
        </label>
        <div class="actions">
          <Button disabled={ended || (summary?.stages_left ?? 0) === 0} onclick={() => sendControls(true)}>
            {summary ? t('flight.stage_left', { n: summary.stages_left }) : t('flight.stage')}
          </Button>
          <Tooltip text={t('flight.autopilot_tip')}>
            <Button pressed={summary?.pilot === 'to_orbit'} disabled={ended || cls?.active?.autopilot === false} onclick={() => pilot(summary?.pilot === 'to_orbit' ? 'manual' : 'to_orbit')}>{t('flight.autopilot')}</Button>
          </Tooltip>
        </div>
      </Panel>
    </div>
    {/if}

    <div class="right">
      <Panel title={t('flight.warp')}>
        <Toolbar label={t('flight.warp_levels')}>
          {#each WARP_LEVELS as w (w)}
            <Button pressed={summary?.warp === w} disabled={ended} onclick={() => warp(w)}>{w.toLocaleString()}×</Button>
          {/each}
        </Toolbar>
        <p class="hint">
          {#if warpNote}{warpNote}{:else if summary?.on_rails}{t('flight.on_rails')}{:else}{t('flight.warp_note')}{/if}
        </p>
      </Panel>

      {#if screen === 'map'}
        <Panel title={t('flight.planner')}>
          <div class="actions">
            <Button pressed={burnAtHigh} onclick={() => (burnAtHigh = true)}>{t('flight.at_high')}</Button>
            <Button pressed={!burnAtHigh} onclick={() => (burnAtHigh = false)}>{t('flight.at_low')}</Button>
          </div>
          <label class="field"><span>{t('flight.prograde')}</span><input type="number" step="1" bind:value={prograde} /></label>
          <label class="field"><span>{t('flight.radial')}</span><input type="number" step="1" bind:value={radial} /></label>
          <div class="actions">
            <Button onclick={planBurn}>{t('flight.plan')}</Button>
            <Tooltip text={t('flight.circularise_tip')}>
              <Button onclick={circularise}>{t('flight.circularise')}</Button>
            </Tooltip>
            <Button disabled={!summary?.plan} onclick={() => call('clear_plan')}>{t('flight.clear')}</Button>
          </div>
          {#if plan}
                        <p class="figures">
              {plan.burn_s !== null
                ? t('flight.burn_in_lasting', { s: Math.max(0, plan.in_s).toFixed(0), d: plan.burn_s.toFixed(0) })
                : t('flight.burn_in', { s: Math.max(0, plan.in_s).toFixed(0) })}
              {t('flight.new_orbit', { low: plan.low_km?.toFixed(0) ?? '—', high: plan.high_km?.toFixed(0) ?? '—' })}
            </p>
            <Button pressed={summary?.pilot === 'plan'} onclick={() => pilot(summary?.pilot === 'plan' ? 'manual' : 'plan')}>{t('flight.fly_burn')}</Button>
          {/if}
        </Panel>
      {/if}

      {#if failure}
        <Panel title={t('flight.broke')}>
          <p class="figures">
            {t('flight.broke_line', { part: pretty(failure.part), kind: t(`kind.${failure.kind}` as Parameters<typeof t>[0]), t: seconds(failure.tick).toFixed(1), share: (failure.share * 100).toFixed(0) })}
          </p>
          <div class="bar" role="img" aria-label={t('flight.broke_bar', { share: (failure.share * 100).toFixed(0) })}>
            <span style="inline-size: {Math.min(100, (100 / Math.max(failure.share, 1)) * 1)}%"></span>
            <span class="over" style="inline-size: {Math.min(100, 100 - 100 / Math.max(failure.share, 1))}%"></span>
          </div>
          <p class="hint">
            {t(failure.share > failure.load / failure.limit + 0.01 ? 'flight.broke_alone_more' : 'flight.broke_alone', {
              kind: capital(t(`kind.${failure.kind}` as Parameters<typeof t>[0])),
              load: (failure.load / 1e6).toFixed(2),
              limit: (failure.limit / 1e6).toFixed(2),
              unit: failure.kind === 'bending' ? 'MN·m' : 'MN',
            })}
          </p>
          <Button onclick={replayBreakUp}>{t('flight.replay_breakup')}</Button>
        </Panel>
      {/if}
    </div>

    <div class="recorder">
      <Panel title={t('flight.recorder')}>
        <div class="actions">
          <select aria-label={t('flight.graph')} bind:value={graph}>
            {#each GRAPHS as g (g.id)}<option value={g.id}>{graphLabel(g.id)}</option>{/each}
          </select>
          {#if summary?.scrubbing}<Button onclick={() => scrubTo(null)}>{t('flight.live')}</Button>{/if}
        </div>
        <Graph
          points={graphPoints}
          label={graphLabel(graphInfo.id)}
          unit={graphUnit(graphInfo.unit)}
          at={summary ? seconds(summary.tick) : null}
        />
        {#if summary}
          <input
            class="scrubber"
            type="range"
            aria-label={t('flight.time')}
            min="0"
            max={summary.last_tick}
            step="6"
            value={summary.tick}
            oninput={(e) => scrubTo(Number((e.target as HTMLInputElement).value))}
          />
          <p class="hint">{t(summary.scrubbing ? 'flight.time_of_replayed' : 'flight.time_of', { t: seconds(summary.tick).toFixed(1), last: seconds(summary.last_tick).toFixed(1) })}</p>
        {/if}
      </Panel>
    </div>
  {/if}

  {#if summary?.replay}
    <div class="banner">
      <Panel title={t('replay.title')}>
        <p class="figures">{replayLine}</p>
        <div class="actions"><Button primary onclick={backToDashboard}>{t('replay.back')}</Button></div>
      </Panel>
    </div>
  {:else if cls?.active && panel === 'none' && !inLab}
    <div class={["mission", { aside: flying }]}>
      <Panel title={t('mission.title', { title: cls.active.title })}>
        <div class="card">
          <PixelLoop scene={cls.active.goal.toLowerCase().includes('orbit') ? 'orbit' : 'title'} width={48} height={27} scale={2} seed={cls.active.art} label={t('mission.art', { title: cls.active.title })} />
          <p class="figures">{cls.active.brief || cls.active.goal}</p>
        </div>
        <p class="figures">{t('mission.goal_line', { goal: cls.active.goal, judge: cls.active.judge })}</p>
        {#if summary?.goal}
          <p class={['coach', { good: summary.goal.met }]} role="status">{summary.goal.met ? t('mission.reached') : t('mission.not_yet', { text: summary.goal.text })}</p>
        {/if}
        {#if !flying && cls.active.rules.length}<ul class="hints">{#each cls.active.rules as r (r)}<li>{r}</li>{/each}</ul>{/if}
        {#if cls.active.hints.length}
          <ol class="hints">
            {#each cls.active.hints.slice(0, hintStep['class'] ?? 0) as h, i (i)}<li>{h}</li>{/each}
          </ol>
          {#if (hintStep['class'] ?? 0) < cls.active.hints.length}
            <Button onclick={() => (hintStep = { ...hintStep, class: (hintStep['class'] ?? 0) + 1 })}>{(hintStep['class'] ?? 0) === 0 ? t('common.hint') : t('common.another_hint')}</Button>
          {/if}
        {/if}
        <div class="actions">
          {#if flying}<Button primary disabled={handing || !summary} onclick={handIn}>{handing ? t('mission.checking') : t('mission.hand_in')}</Button>{/if}
          <Button onclick={leaveMission}>{t('mission.leave')}</Button>
        </div>
        {#if handed}
          <p class={['coach', { good: handed.passed }]} role="status">{handed.summary}{handed.score !== null && handed.score_label ? ` ${t('mission.score', { label: scoreLabel(handed.score_label), score: tnum(handed.score) })}` : ''}</p>
          <p class="hint">{handed.sent ? t('mission.sent') : handed.queued ? t('mission.queued') : t('mission.not_sent')}</p>
        {/if}
      </Panel>
    </div>
  {:else if started && mode === 'discovery' && panel === 'none' && !inLab}
    <div class={["mission", { aside: flying }]}>
      <Panel title={t('mission.title', { title: MISSION.title })}>
        <div class="card">
          <PixelLoop scene="orbit" width={48} height={27} scale={2} label={t('mission.orbit_art')} />
          <p class="figures">{situation === 'in_orbit' ? MISSION.done : MISSION.goal}</p>
        </div>
        {#if coach}
          <p class="coach">{coach.title}</p>
          <ol class="hints">
            {#each shownHints as h, i (i)}<li>{h}</li>{/each}
          </ol>
          {#if shownHints.length < 3}
            <Button onclick={nextHint}>{shownHints.length === 0 ? t('common.hint') : t('common.another_hint')}</Button>
          {/if}
        {:else if situation === 'in_orbit'}
          <p class="coach good">{t('mission.complete')}</p>
        {/if}
      </Panel>
    </div>
  {/if}

  {#if showWords}
    <div class="words">
      <Panel title={t('words.title')}>
        <dl>
          {#each GLOSSARY as term (term.en)}
            <dt>{term.en}</dt>
            <dd>{meaningOf(term)}</dd>
          {/each}
        </dl>
      </Panel>
    </div>
  {/if}

  {#if !started}
    <div class="title">
      <Panel title={t('app.name')} solid>
        <PixelLoop scene="title" width={96} height={54} scale={4} label={t('title.art')} />
        <p class="tagline">{t('title.tagline')}</p>
        <div class="choose" role="group" aria-label={t('title.depth')}>
          <Button pressed={depth === 'explorer'} onclick={() => (depth = 'explorer')}>{t('title.explorer')}</Button>
          <Button pressed={depth === 'standard'} onclick={() => (depth = 'standard')}>{t('title.standard')}</Button>
        </div>
        <div class="choose">
          <Button primary onclick={() => begin('discovery')}>{t('title.discovery')}</Button>
          <Button onclick={() => begin('sandbox')}>{t('title.sandbox')}</Button>
          <Button onclick={() => { begin('sandbox'); void openLab(); }}>{t('title.lab')}</Button>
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
      propellantName={propName}
      onreplay={replayOpened}
      onclose={() => (panel = 'none')}
    />
  {:else if panel === 'settings'}
    <div class="settings"><Settings settings={access} onchange={setAccess} onclose={() => (panel = 'none')} /></div>
  {/if}

  {#if screen === 'game'}
    <div class="vehicles-screen"><GameScreen onerror={(m) => (message = m)} onplay={playedChallenge} onrun={() => (screen = 'flight')} /></div>
  {/if}
  {#if screen === 'worlds'}
    {#key worldsTab}<div class="vehicles-screen"><WorldsScreen initialTab={worldsTab} onerror={(m) => (message = m)} /></div>{/key}
  {/if}

  {#if screen === 'explore'}
    <div class="vehicles-screen"><ExploreScreen onerror={(m) => (message = m)} /></div>
  {/if}
  {#if screen === 'vehicles'}
    {#key vehiclesTab}<div class="vehicles-screen"><VehiclesScreen initialTab={vehiclesTab} onerror={(m) => (message = m)} /></div>{/key}
  {/if}
  {#if screen === 'lessons'}
    <div class="vehicles-screen"><LessonsScreen joined={!!cls?.student} flying={!!summary} onerror={(m) => (message = m)} onopen={openLesson} onloaded={playedChallenge} /></div>
  {/if}

  {#if inLab}
    <div class="lab">
      <div class="lab-modes">
        <Toolbar label={t('lab.modes')}>
          <Button pressed={labMode === 'bench'} onclick={() => setLabMode('bench')}>{t('lab.mode_bench')}</Button>
          <Button pressed={labMode === 'work'} onclick={() => setLabMode('work')}>{t('lab.mode_work')}</Button>
          <Button pressed={labMode === 'propellants'} onclick={() => setLabMode('propellants')}>{t('lab.mode_propellants')}</Button>
        </Toolbar>
      </div>
      {#if labMode === 'bench'}
        <LabPanel initial={labOpened} onerror={(m) => (message = m)} onwork={(e) => { workEquation = e; setLabMode('work'); }} />
      {:else if labMode === 'work'}
        <WorkPanel equation={workEquation} onerror={(m) => (message = m)} />
      {:else}
        <PropellantPanel onerror={(m) => (message = m)} onkept={() => void refreshBuilder()} />
      {/if}
    </div>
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
      title={t('flight.inspector')}
      viewport={{ ...viewport, width: viewport.width / access.text_scale, height: viewport.height / access.text_scale }}
    >
      <p class="name">{pretty(picked.name)}</p>
      <p class="figures">
        {picked.propellant_kg > 0
          ? t('flight.part_mass_prop', { material: tid('material', picked.material), kg: tnum(Math.round(picked.mass_kg)), prop: tnum(Math.round(picked.propellant_kg)) })
          : t('flight.part_mass', { material: tid('material', picked.material), kg: tnum(Math.round(picked.mass_kg)) })}
        {picked.attached ? '' : t('flight.detached')}
      </p>
      <p class="hint">{t('flight.strength', { axial: (picked.axial_strength_n / 1e6).toFixed(1), bend: (picked.bend_strength_nm / 1e6).toFixed(1) })}</p>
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
  /* Primary screen navigation leads; the display and mode groups sit on a
     subordinate second row (smaller buttons), separated by hairline dividers. */
  .bars {
    display: grid;
    gap: 12px;
  }
  .row2 {
    display: flex;
    flex-wrap: wrap;
    align-items: stretch;
    gap: 8px 14px;
  }
  .row2 .div {
    inline-size: 1px;
    align-self: stretch;
    min-block-size: 24px;
    background: var(--glass-edge);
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
    background: var(--surface-scrim);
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
    background: var(--surface-scrim-strong);
    color: var(--text-primary);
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
  .lab {
    position: absolute;
    inset-block-start: 96px;
    inset-inline-start: 16px;
    inline-size: 348px;
  }
  .lab-modes {
    block-size: 36px;
    margin-block-end: 12px;
    pointer-events: auto;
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
    background: var(--surface-inset);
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
    background: var(--surface-inset);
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
    background: var(--surface-inset);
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
  .vehicles-screen {
    position: absolute;
    top: 96px;
    left: 16px;
    right: 16px;
    bottom: 16px;
    overflow: auto;
  }
  .groups { margin-top: 10px; }
  .groups summary { cursor: pointer; color: var(--text-secondary); }
  .groups ul { list-style: none; padding: 0; margin: 6px 0 0; display: grid; gap: 4px; }
  .groups li { display: flex; gap: 6px; align-items: center; font-size: 13px; }
  .groups li span { flex: 1; }
  .groups button[aria-label] { background: none; border: 0; color: var(--text-secondary); cursor: pointer; }
  .legend { pointer-events: none; margin-top: 6px; display: inline-flex; gap: 8px; align-items: center; font-size: 12px; color: var(--text-secondary); background: var(--glass-panel); padding: 4px 10px; border-radius: 8px; }
  .legend .ramp { width: 120px; height: 8px; background: linear-gradient(90deg, var(--accent-bluish-green), var(--accent-yellow) 50%, var(--accent-orange) 80%, var(--status-critical)); }
</style>
