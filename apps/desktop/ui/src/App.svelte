<!--
  The app frame over the native wgpu world.
  - Top bar: the menus (File, View, Flight, Class, Help), the flight's
    pause and clock, and the command palette (Ctrl+K).
  - Sidebar: every place in the app, grouped, folding to icons (Ctrl+B).
  - Stage: Home, or a world screen (Build, Flight and Map, Lab) with the
    flow bar on top (Build → Launch → Review → Improve), a tool column on
    the left and a dock along the bottom; the middle stays clear for the
    world, where a click picks a part, a drag turns the view and the wheel
    zooms. Vehicles, Worlds, Explore, Game and Lessons fill the stage.
  - Side panel: the stack, the selected part and saved crafts in Build; the
    review, warp, burn planner and break-up card in flight.
  The left column, the side panel and the dock resize by their handles and
  fold shut; the layout and display choices are kept on this computer.
  Class, Settings and Science words open in a drawer, the teacher's tools
  over the stage. Every error from the app is said in a toast.
  Keys in flight: Space stage, Z full throttle, X engines off, Shift and
  Ctrl throttle up and down, A and D pitch, M map, P pause, comma and full
  stop warp. The rest are in Help → Keyboard shortcuts.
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
    MIN_TWR,
    ORBIT_DV_M_S,
    missionIn,
    buildSituation,
    flightSituation,
    hintsFor,
    type Depth,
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
  import Sidebar, { type NavItem } from './shell/Sidebar.svelte';
  import MenuBar from './shell/MenuBar.svelte';
  import CommandPalette from './shell/CommandPalette.svelte';
  import Dialog from './shell/Dialog.svelte';
  import Splitter from './shell/Splitter.svelte';
  import Toasts from './shell/Toasts.svelte';
  import Home from './shell/Home.svelte';
  import FlowBar, { type Step, type StepInfo } from './shell/FlowBar.svelte';
  import { prefs, savePrefs, resetLayout, defaults, LIMITS, type LabMode } from './shell/prefs.svelte';
  import { notify, failed, log } from './shell/notify.svelte';
  import type { Command, Menu } from './shell/commands';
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
    type MissionCard,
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
  const TEXT_SIZES = [0.8, 0.9, 1, 1.15, 1.3, 1.45, 1.6, 1.8, 2];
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

  // ---- Where the player is ------------------------------------------------

  /** Home covers the stage; the native screen underneath is kept. */
  let atHome = $state(true);
  let screen = $state<Screen>('build');
  let hintStep = $state<Record<string, number>>({});
  let frame = $state<FrameInfo | null>(null);
  let summary = $state<Summary | null>(null);
  let build = $state<BuilderState | null>(null);
  // Undo and redo for build edits: snapshots of the stack, newest last.
  type Snap = { rows: StackRow[]; name: string };
  let history = $state<Snap[]>([]);
  let future = $state<Snap[]>([]);
  let picked = $state<PartInfo | null>(null);
  let rowIndex = $state<number | null>(null);
  let fps = $state(0);
  let crafts = $state<string[]>([]);
  let throttle = $state(1);
  let pitch = $state(0);
  let warpNote = $state('');
  let burnAtHigh = $state(true);
  let prograde = $state(0);
  let radial = $state(0);
  let graphPoints = $state<[number, number][]>([]);
  let viewport = $state({ width: window.innerWidth, height: window.innerHeight });
  let view: View = { yaw_deg: 30, pitch_deg: 12, distance_m: 70 };
  let cls = $state<ClassState | null>(null);
  /** The drawer on the right, or the teacher's tools over the stage. */
  let panel = $state<'none' | 'class' | 'teacher' | 'settings' | 'words'>('none');
  let dialog = $state<'none' | 'shortcuts' | 'log' | 'confirm'>('none');
  let confirmAsk = $state<{ title: string; body: string; yes: string; no: string; run: () => void } | null>(null);
  let palette = $state<{ initial: string } | null>(null);
  let access = $state<AccessSettings>({ text_scale: 1, reduced_motion: false, captions: false, updates: false });
  let handed = $state<HandInResult | null>(null);
  let replay = $state<ReplayInfo | null>(null);
  let handing = $state(false);
  let captions = $state<{ id: number; text: string }[]>([]);
  let paused = $state(false);
  /** The flight was paused because the player left it for another place. */
  let pausedByLeaving = false;
  let lastMoment: Moment | null = null;
  let captionId = 0;
  let centre = $state<HTMLElement | null>(null);

  // The flight's records, for the review.
  let peak = $state(0);
  let fastest = $state(0);
  let hardestQ = $state(0);
  let worstLoad = $state(0);
  type Attempt = { n: number; craft: string; phase: string; peak_km: number; t_s: number; situation: Situation };
  const loadAttempts = (): Attempt[] => {
    try {
      const v = JSON.parse(localStorage.getItem('sandbox.attempts') ?? '[]');
      return Array.isArray(v) ? v.slice(0, 8) : [];
    } catch {
      return [];
    }
  };
  let attempts = $state<Attempt[]>(loadAttempts());
  /** The flight just finished, kept after going back to Build to improve on it. */
  let lastFlight = $state<Attempt | null>(null);
  let recorded = false;

  /** Under about 1200 CSS pixels (or at big text) the sidebar folds to icons unless the player opens it. */
  const narrow = $derived(viewport.width / access.text_scale < 1200);
  let navOpenNarrow = $state(false);
  const navCollapsed = $derived(narrow ? !navOpenNarrow : prefs.navCollapsed);
  function toggleNav() {
    if (narrow) navOpenNarrow = !navOpenNarrow;
    else prefs.navCollapsed = !prefs.navCollapsed;
  }
  const flying = $derived(screen === 'flight' || screen === 'map');
  const inLab = $derived(screen === 'lab');
  const worldScreen = $derived(!atHome && (screen === 'build' || flying || inLab));
  const page = $derived(!atHome && !worldScreen);
  /** The current place's name, to root the heading outline for screen readers. */
  const screenTitle = $derived(
    atHome ? t('shell.home') : `top.${screen}` in TABLE ? t(`top.${screen}` as Parameters<typeof t>[0]) : screen,
  );
  let labOpened = $state<LabSummary | null>(null);
  /** An equation sent from the bench to "Work it out". */
  let workEquation = $state('');
  function setLabMode(m: LabMode) {
    prefs.labMode = m;
  }
  const phase = $derived(summary?.phase ?? 'ready');
  const ended = $derived(['landed', 'crashed', 'broke_up', 'failed'].includes(phase));
  const reviewable = $derived(flying && !!summary && !summary.replay && (ended || phase === 'orbit'));
  const apsides = $derived(summary?.apsides_km ?? null);
  const graphInfo = $derived(GRAPHS.find((g) => g.id === prefs.graph) ?? GRAPHS[0]);
  const seconds = (t: number) => t / 60;
  const said = (e: unknown) => String(e);
  const capital = (w: string) => w.charAt(0).toUpperCase() + w.slice(1);
  const folded = (name: string) => !!prefs.folded[name];
  const fold = (name: string) => (open: boolean) => {
    prefs.folded = { ...prefs.folded, [name]: !open };
  };

  // ---- Builder ----------------------------------------------------------

  async function refreshBuilder() {
    try {
      build = (await call('builder')) ?? build;
    } catch (e) {
      failed(e);
    }
  }

  const snapshot = (): Snap | null => (build ? { rows: build.stack.map((r) => ({ ...r })), name: build.name } : null);
  function remember(before: Snap | null) {
    if (!before) return;
    history.push(before);
    if (history.length > 50) history.shift();
    future = [];
  }

  async function setStack(rows: StackRow[], keep: number | null = rowIndex, name = build?.name ?? t('build.default_name')) {
    const before = snapshot();
    try {
      const next = await call('set_stack', { name: name.trim() || t('build.default_name'), rows });
      if (next) {
        remember(before);
        build = next;
      }
      rowIndex = keep !== null && keep < rows.length ? keep : null;
    } catch (e) {
      failed(e);
    }
  }

  async function restore(to: Snap) {
    const next = await call('set_stack', { name: to.name, rows: to.rows });
    if (next) build = next;
    rowIndex = null;
  }

  /** Step the stack back to the snapshot before the last edit. */
  async function undoBuild() {
    const prev = history.pop();
    if (!prev) return;
    const now = snapshot();
    try {
      await restore(prev);
      if (now) future.push(now);
    } catch (e) {
      failed(e);
    }
  }

  async function redoBuild() {
    const next = future.pop();
    if (!next) return;
    const now = snapshot();
    try {
      await restore(next);
      if (now) history.push(now);
    } catch (e) {
      failed(e);
    }
  }

  /** Part names from the app carry propellant ids: say them in words. */
  const pretty = (name: string) => tb(name);
  /** A stack row's name: the kit part's. */
  const rowName = (r: StackRow) => (r.id ? tid('kit', r.id) : r.name);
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
    try { groups = (await call('subassemblies')) ?? []; } catch (e) { groups = []; failed(e); }
  }
  async function saveGroup() {
    if (rowIndex === null) return;
    try {
      groups = (await call('subassembly_save', { name: groupName.trim(), rows: rows().slice(0, rowIndex + 1) })) ?? groups;
      notify(t('shell.group_saved', { name: groupName.trim() }), 'good');
      groupName = '';
    } catch (e) {
      failed(e);
    }
  }
  function insertGroup(g: Subassembly) {
    const r = rows();
    const at = rowIndex === null ? r.length : rowIndex + 1;
    r.splice(at, 0, ...g.rows.map((x) => ({ ...x })));
    void setStack(r, at + g.rows.length - 1);
  }
  function deleteGroup(name: string) {
    ask({
      title: t('shell.delete_group_title'),
      body: t('shell.delete_group_body', { name }),
      yes: t('shell.delete'),
      no: t('common.cancel'),
      run: async () => {
        try { groups = (await call('subassembly_delete', { name })) ?? groups; } catch (e) { failed(e); }
      },
    });
  }
  let overlay = $state<Overlay>('off');
  function setOverlay(o: Overlay) {
    overlay = overlay === o ? 'off' : o;
    void call('set_overlay', { overlay }).catch(failed);
  }

  function removeRow(i: number) {
    const r = rows();
    const name = rowName(r[i]);
    r.splice(i, 1);
    void setStack(r, null).then(() =>
      notify(t('shell.removed', { name }), 'info', { action: { label: t('build.undo'), run: () => void undoBuild() } }),
    );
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

  /** Swaps the stack for a template; Undo brings the old one back. */
  async function useTemplate(id: string) {
    const before = snapshot();
    try {
      const next = await call('use_template', { id });
      if (next) {
        remember(before);
        build = next;
        notify(t('shell.template_used', { name: tid('template', id) }), 'info', { action: { label: t('build.undo'), run: () => void undoBuild() } });
      }
      rowIndex = null;
    } catch (e) {
      failed(e);
    }
  }

  async function refreshCrafts() {
    try { crafts = (await call('list_crafts')) ?? []; } catch (e) { failed(e); }
  }

  async function save() {
    try {
      const info = await call('save_craft', { name: (build?.name ?? '').trim() || t('build.default_name') });
      if (info) notify(t('build.saved', { name: info.name }), 'good');
      await refreshCrafts();
    } catch (e) {
      failed(e);
    }
  }

  async function load(name: string) {
    const before = snapshot();
    try {
      const next = await call('load_craft', { name });
      if (next) {
        remember(before);
        build = next;
      }
      rowIndex = null;
      notify(t('build.loaded', { name }), 'good', { action: { label: t('build.undo'), run: () => void undoBuild() } });
    } catch (e) {
      failed(e);
    }
  }

  // ---- Flight -----------------------------------------------------------

  function resetFlightRecords() {
    peak = 0;
    fastest = 0;
    hardestQ = 0;
    worstLoad = 0;
    recorded = false;
    paused = false;
    pausedByLeaving = false;
  }

  async function launch() {
    if (build?.error) return notify(build.error, 'error');
    try {
      await call('launch');
      screen = 'flight';
      atHome = false;
      handed = null;
      resetFlightRecords();
      throttle = 1;
      pitch = 0;
      warpNote = '';
      overlay = 'off';
      view = (await call('set_view', { yaw_deg: 30, pitch_deg: 8, distance_m: 90 })) ?? view;
    } catch (e) {
      failed(e);
    }
  }

  async function setPaused(on: boolean) {
    try {
      await call('set_paused', { on });
      paused = on;
      if (!on) pausedByLeaving = false;
    } catch (e) {
      failed(e);
    }
  }

  /** Opens the lab on the last experiment, or the first. */
  async function openLab() {
    try {
      labOpened = (await call('lab_open', { id: localStorage.getItem('lab') ?? 'gas_volume' })) ?? labOpened;
      await leaveFlightFor('lab');
      screen = 'lab';
      atHome = false;
      prefs.lastScreen = 'lab';
      summary = null;
    } catch (e) {
      failed(e);
    }
  }

  /** Pauses a running flight when the player goes somewhere else; it resumes when they come back. */
  async function leaveFlightFor(s: Screen) {
    if (summary && !ended && !paused && !summary.replay && s !== 'flight' && s !== 'map' && s !== 'build') {
      await setPaused(true);
      pausedByLeaving = true;
    }
  }

  async function show(s: Screen) {
    try {
      await leaveFlightFor(s);
      await call('set_screen', { screen: s });
      screen = s;
      atHome = false;
      if (s === 'build') {
        summary = null;
        paused = false;
        await refreshBuilder();
      }
      if (s !== 'flight' && s !== 'map' && s !== 'lab') prefs.lastScreen = s;
      if ((s === 'flight' || s === 'map') && pausedByLeaving) await setPaused(false);
    } catch (e) {
      failed(e);
    }
  }

  /** Back to Build. A flight still going is ended, so ask first. */
  function toBuild() {
    if (summary && flyingNow && !summary.replay) {
      ask({
        title: t('shell.end_flight_title'),
        body: t('shell.end_flight_body'),
        yes: t('shell.end_flight'),
        no: t('shell.keep_flying'),
        run: () => void show('build'),
      });
      return;
    }
    void show('build');
  }
  /** A flight that has not ended (orbit counts as still going). */
  const flyingNow = $derived(!!summary && !ended && phase !== 'orbit' && phase !== 'ready');

  function ask(a: NonNullable<typeof confirmAsk>) {
    confirmAsk = a;
    dialog = 'confirm';
  }

  function sendControls(stage = false) {
    void call('controls', { throttle, pitch_deg: pitch, stage }).catch(failed);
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
      failed(e);
    }
  }

  async function planBurn() {
    try {
      await call('plan_burn', { at_high: burnAtHigh, prograde_m_s: prograde, radial_m_s: radial });
    } catch (e) {
      failed(e);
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
      failed(e);
    }
  }

  async function scrubTo(tickAt: number | null) {
    try {
      await call('scrub', { tick: tickAt === null ? null : Math.round(tickAt) });
    } catch (e) {
      failed(e);
    }
  }

  async function refreshGraph() {
    if (!flying) return;
    try {
      const d = await call('series', { series: prefs.graph, points: 300 });
      if (d) graphPoints = d.points.map(([t, v]) => [t, v * graphInfo.scale] as [number, number]);
    } catch {
      graphPoints = [];
    }
  }

  function replayBreakUp() {
    const f = summary?.failure;
    if (f) void scrubTo(Math.max(0, f.tick - 5 * 60));
  }

  /** Keeps a finished flight for the review and the Improve step. */
  function recordAttempt(s: Summary) {
    if (recorded || s.replay) return;
    recorded = true;
    const a: Attempt = {
      n: (attempts[0]?.n ?? 0) + 1,
      craft: build?.name ?? t('build.default_name'),
      phase: s.phase,
      peak_km: Math.round(peak / 100) / 10,
      t_s: Math.round(seconds(s.tick)),
      situation: flightSituation({
        phase: s.phase,
        altitude_m: s.altitude_m,
        vertical_speed_m_s: s.vertical_speed_m_s,
        apsides_km: s.apsides_km,
        failure: s.failure,
        peak_m: peak,
        throttle: s.throttle,
        stages_left: s.stages_left,
      }),
    };
    lastFlight = a;
    attempts = [a, ...attempts].slice(0, 8);
    try { localStorage.setItem('sandbox.attempts', JSON.stringify(attempts)); } catch { /* the list is only a convenience */ }
    if (!prefs.sideOpen) prefs.sideOpen = true;
  }

  // ---- Class, teacher and settings ----------------------------------------

  async function refreshClass() {
    try {
      const c = await call('class_state');
      if (c) {
        cls = c;
        access = c.settings;
      }
    } catch (e) {
      failed(e);
    }
  }

  async function setAccess(a: AccessSettings) {
    try {
      access = (await call('set_settings', a)) ?? a;
    } catch (e) {
      failed(e);
    }
  }

  function textSize(by: number) {
    const i = TEXT_SIZES.findIndex((s) => s >= access.text_scale - 1e-6);
    const next = TEXT_SIZES[Math.min(TEXT_SIZES.length - 1, Math.max(0, (i < 0 ? 2 : i) + by))];
    void setAccess({ ...access, text_scale: next });
  }

  async function handIn() {
    handing = true;
    try {
      handed = await call('hand_in');
      await refreshClass();
      if (handed) notify(handed.summary, handed.passed ? 'good' : 'info');
    } catch (e) {
      failed(e);
    } finally {
      handing = false;
    }
  }

  async function leaveMission() {
    try { cls = (await call('leave_mission')) ?? cls; } catch (e) { failed(e); }
  }

  function startedMission(b: BuilderState) {
    build = b;
    history = [];
    future = [];
    screen = 'build';
    atHome = false;
    summary = null;
    handed = null;
    rowIndex = null;
    lastFlight = null;
    panel = 'none';
  }

  async function startMission(m: MissionCard) {
    try {
      const b = await call('start_mission', { id: m.id });
      if (b) startedMission(b);
      await refreshClass();
    } catch (e) {
      failed(e);
    }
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
      atHome = false;
      summary = null;
      handed = null;
      lastFlight = null;
    } catch (e) {
      failed(e);
    }
  }

  async function resumed() {
    panel = 'none';
    atHome = false;
    screen = 'flight';
    handed = null;
    resetFlightRecords();
    await refreshBuilder();
    await refreshClass();
  }

  async function resumeCutOff() {
    try {
      await call('resume_flight');
      await resumed();
    } catch (e) {
      failed(e);
    }
  }

  function replayOpened(r: ReplayInfo) {
    replay = r;
    panel = 'none';
    atHome = false;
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

  // The choices are saved whenever one changes.
  $effect(() => {
    void JSON.stringify(prefs);
    savePrefs();
  });

  // ---- Places -------------------------------------------------------------

  type Place = 'home' | 'build' | 'fly' | 'lab' | 'vehicles' | 'worlds' | 'explore' | 'game' | 'lessons';
  const offWhy = t('shell.switched_off');

  function go(p: Place) {
    if (p !== 'home') prefs.seenHome = true;
    if (p === 'home') {
      if (summary && !ended && !paused && !summary.replay) void setPaused(true).then(() => (pausedByLeaving = true));
      atHome = true;
      return;
    }
    if (p === 'build') return flying ? toBuild() : void show('build');
    if (p === 'fly') return void show(screen === 'map' ? 'map' : 'flight');
    if (p === 'lab') return void openLab();
    void show(p);
  }

  const placeList = $derived.by(() => {
    const here: Place = atHome ? 'home' : flying ? 'fly' : (screen as Place);
    const item = (id: Place, icon: string, keys: string, extra: Partial<NavItem> = {}): NavItem => ({
      id,
      icon,
      keys,
      label: t(`nav.${id}` as Parameters<typeof t>[0]),
      about: t(`nav.${id}_about` as Parameters<typeof t>[0]),
      active: here === id,
      run: () => go(id),
      ...extra,
    });
    const off = (id: string) => (hidden(id) ? { disabled: true, why: offWhy } : {});
    return {
      start: [item('home', 'home', 'Ctrl+1')],
      make: [
        item('build', 'build', 'Ctrl+2'),
        item('fly', 'fly', 'Ctrl+3', summary ? { badge: paused ? t('shell.paused_short') : undefined } : { disabled: true, why: t('nav.fly_why') }),
        item('lab', 'lab', 'Ctrl+4', off('lab')),
      ],
      discover: [item('vehicles', 'vehicles', 'Ctrl+5', off('vehicles')), item('worlds', 'worlds', 'Ctrl+6', off('worlds')), item('explore', 'explore', 'Ctrl+7', off('explore'))],
      play: [item('game', 'game', 'Ctrl+8', off('game')), item('lessons', 'lessons', 'Ctrl+9')],
    };
  });
  const navGroups = $derived([
    { label: t('nav.group_start'), items: placeList.start },
    { label: t('nav.group_make'), items: placeList.make },
    { label: t('nav.group_discover'), items: placeList.discover },
    { label: t('nav.group_play'), items: placeList.play },
  ]);
  const navFooter = $derived<NavItem[]>([
    {
      id: 'class', icon: 'class', label: t('top.class'), about: t('top.class_tip'), active: panel === 'class',
      badge: cls && cls.queued > 0 ? String(cls.queued) : cls?.restorable ? '!' : undefined,
      run: () => togglePanel('class'),
    },
    { id: 'teacher', icon: 'teacher', label: t('top.teacher'), about: t('top.teacher_tip'), active: panel === 'teacher', run: () => togglePanel('teacher') },
    { id: 'settings', icon: 'settings', label: t('top.settings'), about: t('shell.settings_about'), active: panel === 'settings', run: () => togglePanel('settings') },
  ]);
  const togglePanel = (p: typeof panel) => (panel = panel === p ? 'none' : p);

  // ---- Commands: menus, palette and keys ----------------------------------

  const canBuild = $derived(!atHome && screen === 'build' && !!build);
  const commands = $derived.by((): Command[] => {
    const nav = (g: string) => (it: NavItem): Command => ({
      id: `go.${it.id}`, label: t('shell.go_to', { place: it.label }), group: g, keys: it.keys, run: it.run, disabled: it.disabled, hint: it.why ?? it.about,
    });
    const goGroup = t('menu.go');
    const file = t('menu.file');
    const viewG = t('menu.view');
    const fl = t('menu.flight');
    const clsG = t('menu.class');
    const help = t('menu.help');
    const needFlight = !flying || !summary;
    const noFlightWhy = t('shell.need_flight');
    return [
      ...[...placeList.start, ...placeList.make, ...placeList.discover, ...placeList.play].map(nav(goGroup)),
      { id: 'file.save', label: t('menu.save'), group: file, keys: 'Ctrl+S', run: () => void save(), disabled: !canBuild || !!build?.error, hint: t('menu.save_hint') },
      { id: 'file.open', label: t('menu.open'), group: file, keys: 'Ctrl+O', run: () => (palette = { initial: t('menu.open_prefix') }), disabled: crafts.length === 0, hint: t('menu.open_hint') },
      ...crafts.map((c): Command => ({ id: `file.open.${c}`, label: `${t('menu.open_prefix')} ${c}`, group: file, run: () => { void show('build').then(() => load(c)); }, hint: t('menu.open_hint') })),
      ...(build?.templates ?? []).map((tp): Command => ({ id: `file.tpl.${tp.id}`, label: t('menu.new_from', { name: tid('template', tp.id) }), group: file, run: () => { void show('build').then(() => useTemplate(tp.id)); }, hint: tid('template', tp.id, true) })),
      { id: 'edit.undo', label: t('build.undo'), group: file, keys: 'Ctrl+Z', run: () => void undoBuild(), disabled: !canBuild || history.length === 0, hint: t('build.undo_tip') },
      { id: 'edit.redo', label: t('menu.redo'), group: file, keys: 'Ctrl+Shift+Z', run: () => void redoBuild(), disabled: !canBuild || future.length === 0 },
      { id: 'view.nav', label: t('menu.sidebar'), group: viewG, keys: 'Ctrl+B', checked: !navCollapsed, run: toggleNav },
      { id: 'view.left', label: t('menu.left'), group: viewG, keys: 'Ctrl+L', checked: prefs.leftOpen, run: () => (prefs.leftOpen = !prefs.leftOpen), disabled: !worldScreen },
      { id: 'view.side', label: t('menu.side'), group: viewG, keys: 'Ctrl+I', checked: prefs.sideOpen, run: () => (prefs.sideOpen = !prefs.sideOpen), disabled: !worldScreen || inLab },
      { id: 'view.dock', label: t('menu.dock'), group: viewG, keys: 'Ctrl+J', checked: prefs.dockOpen, run: () => (prefs.dockOpen = !prefs.dockOpen), disabled: !worldScreen || inLab },
      { id: 'view.reset', label: t('menu.reset_layout'), group: viewG, run: () => { resetLayout(); notify(t('shell.layout_reset'), 'good'); } },
      { id: 'view.depth', label: t('menu.depth_standard'), group: viewG, keys: 'Ctrl+D', checked: prefs.depth === 'standard', run: () => setDepth(prefs.depth === 'standard' ? 'explorer' : 'standard'), hint: t('top.depth_tip') },
      { id: 'view.words', label: t('top.words'), group: viewG, keys: 'Ctrl+G', checked: panel === 'words', run: () => togglePanel('words'), hint: t('top.words_tip') },
      { id: 'view.blur', label: t('top.blur'), group: viewG, checked: prefs.blur, run: () => setBlur(!prefs.blur), hint: t('top.blur_tip') },
      { id: 'view.low', label: t('top.low_detail'), group: viewG, checked: prefs.lowDetail, run: () => setLowDetail(!prefs.lowDetail), hint: t('top.low_detail_tip') },
      { id: 'view.bigger', label: t('menu.bigger'), group: viewG, keys: 'Ctrl+=', run: () => textSize(1), disabled: access.text_scale >= 2 },
      { id: 'view.smaller', label: t('menu.smaller'), group: viewG, keys: 'Ctrl+-', run: () => textSize(-1), disabled: access.text_scale <= 0.8 },
      { id: 'fl.launch', label: t('build.launch'), group: fl, keys: 'Ctrl+Enter', run: () => void launch(), disabled: !build || !!build.error || (!canBuild && !reviewable), hint: build?.error ?? t('menu.launch_hint') },
      { id: 'fl.pause', label: paused ? t('shell.resume') : t('shell.pause'), group: fl, keys: 'P', run: () => void setPaused(!paused), disabled: !summary || ended || !!summary?.replay, hint: noFlightWhy },
      { id: 'fl.map', label: screen === 'map' ? t('menu.flight_view') : t('top.map'), group: fl, keys: 'M', run: () => void show(screen === 'map' ? 'flight' : 'map'), disabled: needFlight, hint: noFlightWhy },
      { id: 'fl.review', label: t('flow.review'), group: fl, run: () => { prefs.sideOpen = true; prefs.folded = { ...prefs.folded, review: false }; }, disabled: !reviewable },
      { id: 'fl.again', label: t('review.again'), group: fl, run: () => void launch(), disabled: !reviewable },
      { id: 'fl.forces', label: t('top.forces'), group: fl, checked: prefs.forces, run: () => setForces(!prefs.forces), disabled: needFlight, hint: t('top.forces_tip') },
      { id: 'fl.stress', label: t('top.stress'), group: fl, checked: overlay === 'stress', run: () => setOverlay('stress'), disabled: needFlight, hint: t('top.stress_tip') },
      { id: 'fl.heat', label: t('top.heat'), group: fl, checked: overlay === 'heat', run: () => setOverlay('heat'), disabled: needFlight, hint: t('top.heat_tip') },
      { id: 'fl.build', label: t('flow.improve'), group: fl, run: toBuild, disabled: !flying },
      { id: 'cls.class', label: t('top.class'), group: clsG, checked: panel === 'class', run: () => togglePanel('class'), hint: t('top.class_tip') },
      { id: 'cls.teacher', label: t('top.teacher'), group: clsG, checked: panel === 'teacher', run: () => togglePanel('teacher'), hint: t('top.teacher_tip') },
      { id: 'cls.settings', label: t('top.settings'), group: clsG, keys: 'Ctrl+,', checked: panel === 'settings', run: () => togglePanel('settings') },
      { id: 'help.keys', label: t('menu.shortcuts'), group: help, keys: 'F1', run: () => (dialog = 'shortcuts') },
      { id: 'help.palette', label: t('shell.palette'), group: help, keys: 'Ctrl+K', run: () => (palette = { initial: '' }) },
      { id: 'help.hint', label: t('menu.hint'), group: help, keys: 'H', run: nextHint, disabled: !coach || atHome },
      { id: 'help.log', label: t('menu.log'), group: help, run: () => (dialog = 'log') },
      { id: 'help.home', label: t('menu.tour'), group: help, run: () => { prefs.seenHome = false; atHome = true; } },
    ];
  });
  const byId = (id: string) => commands.find((c) => c.id === id);
  const menuOf = (id: string, label: string, ids: (string | 'sep')[]): Menu => ({
    id,
    label,
    items: ids.flatMap((x): (Command | 'sep')[] => (x === 'sep' ? ['sep'] : byId(x) ? [byId(x)!] : [])),
  });
  const menus = $derived<Menu[]>([
    menuOf('file', t('menu.file'), ['go.home', 'sep', ...(build?.templates ?? []).map((tp) => `file.tpl.${tp.id}`), 'file.open', 'file.save', 'sep', 'edit.undo', 'edit.redo']),
    menuOf('view', t('menu.view'), ['view.nav', 'view.left', 'view.side', 'view.dock', 'view.reset', 'sep', 'view.depth', 'view.words', 'sep', 'view.bigger', 'view.smaller', 'view.blur', 'view.low']),
    menuOf('flight', t('menu.flight'), ['fl.launch', 'fl.pause', 'fl.map', 'sep', 'fl.forces', 'fl.stress', 'fl.heat', 'sep', 'fl.review', 'fl.again', 'fl.build']),
    menuOf('class', t('menu.class'), ['cls.class', 'cls.teacher', 'cls.settings']),
    menuOf('help', t('menu.help'), ['help.palette', 'help.keys', 'help.hint', 'help.log', 'sep', 'help.home']),
  ]);
  const shortcutList = $derived(commands.filter((c) => c.keys && !c.id.startsWith('file.open.')));

  function setDepth(d: Depth) {
    prefs.depth = d;
  }
  function setBlur(on: boolean) {
    prefs.blur = on;
    void call('set_blur', { on }).catch(failed);
  }
  function setLowDetail(on: boolean) {
    prefs.lowDetail = on;
    void call('set_low_detail', { on }).catch(failed);
  }
  function setForces(on: boolean) {
    prefs.forces = on;
    void call('set_arrows', { on }).catch(failed);
  }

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
        if (!s.scrubbing) {
          peak = Math.max(peak, s.altitude_m);
          fastest = Math.max(fastest, s.speed_m_s);
          hardestQ = Math.max(hardestQ, s.dynamic_pressure_pa);
          worstLoad = Math.max(worstLoad, s.worst_load);
        }
        if (['landed', 'crashed', 'broke_up', 'failed', 'orbit'].includes(s.phase)) recordAttempt(s);
      }),
      on('autosaved', () => void 0),
      on('class_changed', (c) => (cls = c)),
      on('unlocked', (u) => {
        for (const x of u) notify(x.kind === 'badge' ? t('shell.new_badge', { title: x.title }) : t('shell.new_page', { title: x.title }), 'good');
      }),
      on('renderer_error', (e) =>
        notify(t('shell.renderer_failed', { error: e }), 'error', { sticky: true, action: { label: t('top.low_detail'), run: () => setLowDetail(true) } }),
      ),
    ];
    const rejected = (e: PromiseRejectionEvent) => {
      e.preventDefault();
      failed(e.reason);
    };
    window.addEventListener('unhandledrejection', rejected);
    void refreshBuilder();
    void refreshClass();
    void refreshCrafts();
    // The display choices from last time.
    if (!prefs.blur) void call('set_blur', { on: false }).catch(failed);
    if (prefs.lowDetail) void call('set_low_detail', { on: true }).catch(failed);
    if (prefs.forces) void call('set_arrows', { on: true }).catch(failed);
    const graphTimer = setInterval(refreshGraph, 1000);

    const observer = new ResizeObserver(() => {
      reportPanels();
      reportRoom();
    });
    const watch = () => document.querySelectorAll('.panel, .chrome').forEach((p) => observer.observe(p));
    watch();
    const mo = new MutationObserver(() => {
      watch();
      reportPanels();
    });
    mo.observe(document.body, { childList: true, subtree: true });
    const resize = () => {
      viewport = { ...viewport, width: window.innerWidth, height: window.innerHeight };
      reportPanels();
      reportRoom();
    };
    window.addEventListener('resize', resize);
    reportPanels();

    let drag: { x: number; y: number; moved: boolean } | null = null;
    const onWorld = (e: Event) => !(e.target as Element).closest?.('.panel, .chrome, .ui');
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
      view = (await call('set_view', view).catch(() => null)) ?? view;
    };
    const up = async (e: PointerEvent) => {
      if (drag && !drag.moved && worldScreen && !inLab) picked = (await call('pick', { x: e.clientX, y: e.clientY }).catch(() => null)) ?? null;
      drag = null;
    };
    const wheel = async (e: WheelEvent) => {
      if (!onWorld(e)) return;
      view = { ...view, distance_m: view.distance_m * Math.exp(e.deltaY * 0.001) };
      view = (await call('set_view', view).catch(() => null)) ?? view;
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
      window.removeEventListener('unhandledrejection', rejected);
      window.removeEventListener('resize', resize);
      window.removeEventListener('pointerdown', down);
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
      window.removeEventListener('wheel', wheel);
      window.removeEventListener('keydown', key);
    };
  });

  function key(e: KeyboardEvent) {
    const target = e.target as Element;
    const typing = !!target.closest?.('input, select, textarea, [contenteditable="true"]');
    const k = e.key.toLowerCase();
    const mod = e.ctrlKey || e.metaKey;
    // While a dialog or the palette is open, only its own keys count.
    if (dialog !== 'none' || palette) return;
    if (e.key === 'Escape') {
      if (panel !== 'none') (panel = 'none'), e.preventDefault();
      return;
    }
    if (e.key === 'F1' || (!typing && !mod && e.key === '?')) {
      dialog = 'shortcuts';
      e.preventDefault();
      return;
    }
    if (mod && !e.altKey) {
      const shift = e.shiftKey;
      const run = (id: string) => {
        const c = byId(id);
        if (c && !c.disabled) c.run();
        e.preventDefault();
      };
      if (k === 'k') return run('help.palette');
      if (!shift && k >= '1' && k <= '9') {
        const order: Place[] = ['home', 'build', 'fly', 'lab', 'vehicles', 'worlds', 'explore', 'game', 'lessons'];
        return run(`go.${order[Number(k) - 1]}`);
      }
      if (k === 'b') return run('view.nav');
      if (k === 'l') return run('view.left');
      if (k === 'i') return run('view.side');
      if (k === 'j') return run('view.dock');
      if (k === 'd') return run('view.depth');
      if (k === 'g') return run('view.words');
      if (k === ',') return run('cls.settings');
      if (k === '=' || k === '+') return run('view.bigger');
      if (k === '-') return run('view.smaller');
      if (k === 's') return run('file.save');
      if (k === 'o') return run('file.open');
      if (k === 'enter') return run('fl.launch');
      if (typing) return;
      if ((k === 'z' && shift) || k === 'y') return run('edit.redo');
      if (k === 'z') return run('edit.undo');
    }
    if (typing || mod) {
      if (!(flying && !typing && (k === 'control' || k === 'meta'))) return;
    }
    if (!flying && k === 'h' && !atHome) return void (nextHint(), e.preventDefault());
    if (!flying || summary?.replay) return;
    if (k === 'p') void setPaused(!paused);
    else if (k === 'h') nextHint();
    else if (k === ' ') sendControls(true);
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
  }

  /** Tells the app where the lab bench has room: the stage's free middle. */
  function reportRoom() {
    if (!inLab || atHome || !centre) return;
    const r = centre.getBoundingClientRect();
    if (r.width < 1 || r.height < 1) return;
    void call('set_room', { rect: [Math.round(r.x), Math.round(r.y), Math.round(r.width), Math.round(r.height)] }).catch(() => {});
  }

  $effect(() => {
    void frame?.anchor;
    void tick().then(reportPanels);
  });

  $effect(() => {
    void [inLab, atHome, prefs.leftWidth, prefs.leftOpen, navCollapsed, access.text_scale, centre];
    void tick().then(reportRoom);
  });

  $effect(() => {
    void prefs.graph;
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
  const flightSit = $derived<Situation>(
    flightSituation(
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
    ),
  );
  const buildSit = $derived<Situation>(
    buildSituation(
      build && {
        thrust_to_weight: build.stats?.stages[0]?.thrust_to_weight ?? null,
        stability_calibers: build.stats?.stability_calibers ?? 0,
        delta_v_m_s: build.stats?.delta_v_m_s ?? 0,
        stages: build.stats?.stages.length ?? 0,
        error: build.error,
      },
    ),
  );
  const situation = $derived<Situation>(flying ? flightSit : buildSit);
  const coach = $derived(hintsFor(situation));
  const MISSION = missionIn();
  const shownHints = $derived(coach ? coach.hints.slice(0, hintStep[situation] ?? 0) : []);
  const gauge = (id: string) => GAUGES[prefs.depth].includes(id);

  function nextHint(): void {
    if (!coach) return;
    hintStep = { ...hintStep, [situation]: Math.min(3, (hintStep[situation] ?? 0) + 1) };
  }

  const twr = $derived(stats?.stages[0]?.thrust_to_weight ?? null);
  const replayLine = $derived(
    replay
      ? t('replay.line', { student: replay.student, title: replay.title, summary: replay.summary }) +
          (replay.verified ? '' : ` ${t('replay.not_verified')}`)
      : t('replay.default'),
  );

  // ---- The flow: Build → Launch → Review → Improve -------------------------

  /** The pre-flight checks, in the coach's own order. */
  const checks = $derived(
    build
      ? [
          { id: 'stack', ok: !build.error, label: t('check.stack'), detail: build.error ?? t('check.stack_ok') },
          { id: 'lift', ok: twr !== null && twr >= MIN_TWR, label: t('check.lift'), detail: t('check.lift_detail', { twr: twr === null ? '—' : twr.toFixed(2), min: String(MIN_TWR) }) },
          { id: 'stable', ok: !!stats && stats.stability_calibers >= 0, label: t('check.stable'), detail: t('check.stable_detail', { n: stats ? stats.stability_calibers.toFixed(1) : '—' }) },
          { id: 'dv', ok: !!stats && stats.delta_v_m_s >= ORBIT_DV_M_S, label: t('check.dv'), detail: t('check.dv_detail', { dv: stats ? tnum(Math.round(stats.delta_v_m_s)) : '—', need: tnum(ORBIT_DV_M_S) }) },
        ]
      : [],
  );
  const step = $derived<Step>(flying ? (reviewable ? 'review' : 'launch') : lastFlight ? 'improve' : 'build');
  const outcomeWords = (p: string) => t(`review.outcome.${p}` as Parameters<typeof t>[0]);
  const flowSteps = $derived<StepInfo[]>([
    { id: 'build', label: t('flow.build'), done: step !== 'build', reachable: true, run: () => go('build') },
    { id: 'launch', label: t('flow.launch'), done: flying, reachable: (screen === 'build' && !build?.error) || flying, run: () => (flying ? void show('flight') : void launch()) },
    { id: 'review', label: t('flow.review'), done: step === 'improve', reachable: reviewable, run: () => { prefs.sideOpen = true; prefs.folded = { ...prefs.folded, review: false }; } },
    { id: 'improve', label: t('flow.improve'), done: false, reachable: flying || !!lastFlight, run: () => go('build') },
  ]);
  type FlowNext = { text: string; action?: { label: string; run: () => void; disabled?: boolean }; extra?: { label: string; run: () => void } };
  const flowNext = $derived.by((): FlowNext => {
    if (step === 'launch') {
      if (paused) return { text: t('flow.next_paused'), action: { label: t('shell.resume'), run: () => void setPaused(false) } };
      return { text: phase === 'ready' ? t('flow.next_ready_pad') : t('flow.next_flying'), action: { label: t('shell.pause'), run: () => void setPaused(true) } };
    }
    if (step === 'review') {
      return { text: phase === 'orbit' ? t('flow.next_review_orbit') : t('flow.next_review'), action: { label: t('flow.improve_go'), run: () => void show('build') }, extra: { label: t('review.again'), run: () => void launch() } };
    }
    const launchAct = { label: t('build.launch'), run: () => void launch(), disabled: !!build?.error };
    if (build?.error) return { text: t('flow.next_fix_stack'), action: launchAct };
    const problem = hintsFor(buildSit);
    if (step === 'improve' && lastFlight) {
      return { text: t('flow.next_improve', { outcome: outcomeWords(lastFlight.phase) }), action: launchAct };
    }
    if (problem) return { text: t('flow.next_problem', { problem: problem.title }), action: launchAct, extra: { label: t('common.hint'), run: nextHint } };
    return { text: t('flow.next_ready'), action: launchAct };
  });

  /** What Continue on Home does. */
  const cont = $derived.by(() => {
    if (cls?.restorable) return { title: t('home.cont_resume', { name: cls.restorable }), detail: t('home.cont_resume_detail'), run: () => void resumeCutOff() };
    if (summary && !summary.replay) return { title: t('home.cont_flight', { name: build?.name ?? '' }), detail: paused ? t('home.cont_flight_paused') : outcomeWords(summary.phase), run: () => go('fly') };
    if (prefs.seenHome && prefs.lastScreen !== 'build') {
      const where = prefs.lastScreen === 'lab' ? 'lab' : prefs.lastScreen;
      return { title: t('home.cont_place', { place: t(`nav.${where}` as Parameters<typeof t>[0]) }), detail: t(`nav.${where}_about` as Parameters<typeof t>[0]), run: () => go(where) };
    }
    const name = build?.name ?? t('build.default_name');
    return {
      title: t('home.cont_build', { name }),
      detail: stats ? t('home.cont_build_detail', { parts: stats.parts, dv: tnum(Math.round(stats.delta_v_m_s)) }) : t('home.cont_build_none'),
      run: () => go('build'),
    };
  });
  const homePlaces = $derived(
    [...placeList.discover, ...placeList.play].map((p) => ({ id: p.id, label: p.label, icon: p.icon, about: p.about, disabled: p.disabled, why: p.why, run: p.run })),
  );
  const pausedClock = $derived(summary ? seconds(summary.tick) : 0);
</script>

<main
  class={['shell', { navc: navCollapsed }]}
  style="zoom: {access.text_scale}; --side-w: {prefs.sideWidth}px; --left-w: {prefs.leftWidth}px; --dock-h: {prefs.dockHeight}px"
>
  <h1 class="sr-only">{t('app.name')} — {screenTitle}</h1>

  <!-- ================= Top bar ================= -->
  <header class="topbar chrome">
    <button type="button" class="brand" onclick={() => go('home')} title={t('shell.home')}>{t('app.name')}</button>
    <MenuBar {menus} label={t('shell.menus')} />
    <span class="where" aria-hidden="true">{screenTitle}</span>
    <span class="grow"></span>
    {#if summary && !summary.replay}
      <div class="chip" role="group" aria-label={t('shell.flight_chip')}>
        <span class={['state', { bad: ['crashed', 'broke_up', 'failed'].includes(phase), good: phase === 'orbit' }]}>
          {paused ? t('shell.paused') : capital(t(`phase.${phase}` as Parameters<typeof t>[0]))}
        </span>
        <span class="clock">T+{pausedClock.toFixed(0)} s{summary.warp > 1 ? ` · ${summary.warp.toLocaleString()}×` : ''}</span>
        {#if !ended}
          <button type="button" onclick={() => setPaused(!paused)} title="P">{paused ? t('shell.resume') : t('shell.pause')}</button>
        {/if}
        {#if !flying}<button type="button" onclick={() => go('fly')}>{t('shell.back_to_flight')}</button>{/if}
      </div>
    {/if}
    <button type="button" class="find" onclick={() => (palette = { initial: '' })} aria-keyshortcuts="Control+K">
      <span>{t('shell.find')}</span><kbd>Ctrl+K</kbd>
    </button>
  </header>

  <Sidebar groups={navGroups} footer={navFooter} collapsed={navCollapsed} ontoggle={toggleNav} />

  <!-- ================= Stage ================= -->
  <div class={['stage', { world: worldScreen, paged: page }]}>
    {#if atHome}
      <Home
        {cont}
        templates={build?.templates.map((x) => x.id) ?? []}
        {crafts}
        {cls}
        depth={prefs.depth}
        firstTime={!prefs.seenHome}
        places={homePlaces}
        ondepth={setDepth}
        onguided={() => { prefs.mode = 'discovery'; prefs.seenHome = true; go('build'); }}
        onmission={(m) => { prefs.seenHome = true; void startMission(m); }}
        onfree={(id) => { prefs.mode = 'sandbox'; prefs.seenHome = true; void show('build').then(() => { if (id) void useTemplate(id); }); }}
        onlab={() => go('lab')}
        onload={(c) => { prefs.seenHome = true; void show('build').then(() => load(c)); }}
        onclass={() => (panel = 'class')}
      />
    {:else if worldScreen}
      <div class="flowrow">
        {#if summary?.replay}
          <div class="banner chrome" role="status">
            <strong>{t('replay.title')}</strong>
            <span>{replayLine}</span>
            <Button primary onclick={backToDashboard}>{t('replay.back')}</Button>
          </div>
        {:else if inLab}
          <div class="labbar chrome">
            <Toolbar label={t('lab.modes')}>
              <Button pressed={prefs.labMode === 'bench'} onclick={() => setLabMode('bench')}>{t('lab.mode_bench')}</Button>
              <Button pressed={prefs.labMode === 'work'} onclick={() => setLabMode('work')}>{t('lab.mode_work')}</Button>
              <Button pressed={prefs.labMode === 'propellants'} onclick={() => setLabMode('propellants')}>{t('lab.mode_propellants')}</Button>
            </Toolbar>
            <span class="lab-about">{t(`shell.lab_${prefs.labMode}` as Parameters<typeof t>[0])}</span>
          </div>
        {:else}
          <FlowBar compact={narrow} steps={flowSteps} current={step} next={flowNext.text} action={flowNext.action} extra={flying ? { label: screen === 'map' ? t('menu.flight_view') : t('top.map'), run: () => void show(screen === 'map' ? 'flight' : 'map') } : flowNext.extra} />
        {/if}
      </div>

      <div class="body">
        {#if prefs.leftOpen}
          <div class="left">
            <div class="col">
              {#if screen === 'build' && build}
                {@render missionCard()}
                {#if lastFlight}
                  <Panel title={t('improve.title')} collapsible open={!folded('improve')} ontoggle={fold('improve')}>
                    <p class="figures">{t('improve.last', { n: lastFlight.n, outcome: outcomeWords(lastFlight.phase), km: lastFlight.peak_km, s: lastFlight.t_s })}</p>
                    {#if hintsFor(lastFlight.situation)}
                      {@const h = hintsFor(lastFlight.situation)!}
                      <p class="coach">{h.title}</p>
                      <ol class="hints">{#each h.hints.slice(0, hintStep[`last.${lastFlight.situation}`] ?? 0) as x, i (i)}<li>{x}</li>{/each}</ol>
                      {#if (hintStep[`last.${lastFlight.situation}`] ?? 0) < 3}
                        <Button small onclick={() => (hintStep = { ...hintStep, [`last.${lastFlight!.situation}`]: (hintStep[`last.${lastFlight!.situation}`] ?? 0) + 1 })}>{t('improve.what_to_try')}</Button>
                      {/if}
                    {:else}
                      <p class="hint">{t('improve.good')}</p>
                    {/if}
                    {#if attempts.length > 1}
                      <p class="hint">{t('improve.attempts')}</p>
                      <ol class="attempts">
                        {#each attempts.slice(0, 5) as a (a.n)}
                          <li><span>#{a.n} {a.craft}</span><span class={{ good: a.phase === 'orbit', bad: ['crashed', 'broke_up', 'failed'].includes(a.phase) }}>{outcomeWords(a.phase)}, {a.peak_km} km</span></li>
                        {/each}
                      </ol>
                    {/if}
                  </Panel>
                {/if}
                <Panel title={t('build.templates')} collapsible open={!folded('templates')} ontoggle={fold('templates')}>
                  <p class="hint">{t('shell.templates_hint')}</p>
                  <div class="actions">
                    {#each build.templates as tp (tp.id)}
                      <Tooltip text={tid('template', tp.id, true)}><Button onclick={() => useTemplate(tp.id)}>{tid('template', tp.id)}</Button></Tooltip>
                    {/each}
                  </div>
                </Panel>
                <Panel title={t('build.parts')} collapsible open={!folded('parts')} ontoggle={fold('parts')}>
                  <p class="hint">{t('build.parts_hint')}</p>
                  <List label={t('build.kit')} items={build.kit.map((k) => ({ id: k.id, label: tid('kit', k.id) }))} onpick={(k) => addPart(k.id)} />
                </Panel>
              {:else if flying}
                <Panel title={screen === 'map' ? t('flight.map_title') : t('flight.flight_title')} collapsible open={!folded('telemetry')} ontoggle={fold('telemetry')}>
                  {#if summary}
                    <div class="gauges">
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
                    </div>
                    <p class="hint">{prefs.depth === 'explorer' ? t('shell.depth_more') : t('shell.depth_less')}</p>
                  {:else}
                    <p class="hint">{t('shell.waiting_flight')}</p>
                  {/if}
                </Panel>
                {@render missionCard()}
              {:else if inLab}
                {#if prefs.labMode === 'bench'}
                  <LabPanel initial={labOpened} onerror={failed} onwork={(e) => { workEquation = e; setLabMode('work'); }} />
                {:else if prefs.labMode === 'work'}
                  <WorkPanel equation={workEquation} onerror={failed} />
                {:else}
                  <PropellantPanel onerror={failed} onkept={() => { void refreshBuilder(); notify(t('shell.propellant_kept'), 'good'); }} />
                {/if}
              {/if}
            </div>
            <Splitter bind:value={prefs.leftWidth} min={LIMITS.leftWidth[0]} max={LIMITS.leftWidth[1]} fallback={defaults().leftWidth} scale={access.text_scale} label={t('shell.resize_left')} />
          </div>
        {:else}
          <button type="button" class="reopen left-open ui" onclick={() => (prefs.leftOpen = true)} title="Ctrl+L" aria-label={t('shell.show_left')}>›</button>
        {/if}

        <div class="centre" bind:this={centre}>
          {#if flying && overlay !== 'off'}
            <div class="legend chrome" role="note">
              <span>{overlay === 'stress' ? t('shell.legend_stress') : t('shell.legend_heat')}</span>
              <span class="ramp"></span><span>0</span><span>½</span><span>{t('shell.legend_limit')}</span>
            </div>
          {/if}
          {#if captions.length}
            <div class="captions" aria-live="polite">
              {#each captions as c (c.id)}<p>{c.text}</p>{/each}
            </div>
          {/if}
          {#if inLab}<p class="bench-note" aria-hidden="true">{t('shell.bench_here')}</p>{/if}
        </div>
      </div>

      {#if !inLab}
        {#if prefs.dockOpen}
          <div class={['dock', { tall: flying }]}>
            {#if flying}
              <Splitter bind:value={prefs.dockHeight} axis="y" invert min={LIMITS.dockHeight[0]} max={LIMITS.dockHeight[1]} fallback={defaults().dockHeight} scale={access.text_scale} label={t('shell.resize_dock')} />
            {/if}
            <div class="dock-in">
              {#if screen === 'build' && build}
                <Panel title={t('check.title')}>
                  <div class="preflight">
                    <ul class="checks" aria-label={t('check.title')}>
                      {#each checks as c (c.id)}
                        <li class={{ ok: c.ok, no: !c.ok }}>
                          <span class="mark" aria-hidden="true">{c.ok ? '✓' : '!'}</span>
                          <span><strong>{c.label}</strong> <span class="word">{c.ok ? t('check.ok') : t('check.not_yet')}</span><br /><span class="detail">{c.detail}</span></span>
                        </li>
                      {/each}
                    </ul>
                    <div class="figs">
                      {#if stats}
                        <Gauge label={t('build.mass')} value={stats.mass_kg / 1000} unit="t" digits={1} />
                        <Gauge label={t('build.height')} value={stats.height_m} unit="m" digits={1} />
                        <Gauge label={t('build.dv')} value={stats.delta_v_m_s} unit="m/s" status={stats.delta_v_m_s >= ORBIT_DV_M_S ? 'good' : 'normal'} />
                        <Gauge label={t('build.twr')} value={twr} digits={2} status={twr !== null && twr < MIN_TWR ? 'warning' : 'normal'} />
                        <Tooltip text={t('build.stability_tip')}>
                          <Gauge label={t('build.stability')} value={stats.stability_calibers} unit={t('build.stability_unit')} digits={1} status={stabilityStatus} />
                        </Tooltip>
                        <p class="figures wide">
                          {t('build.figures', { com: stats.com_m.toFixed(1), cop: stats.cop_m.toFixed(1) })}
                          {tn('build.counts', stats.stages.length, { parts: stats.parts, cost: tnum(Math.round(stats.cost)) })}
                        </p>
                      {:else}
                        <p class="hint">{inApp ? t('build.fix_stack') : t('build.open_app')}</p>
                      {/if}
                    </div>
                    <div class="go">
                      <Button primary disabled={!!build.error} onclick={launch}>{t('build.launch')}</Button>
                      <span class="hint">Ctrl+Enter</span>
                      {#if checks.some((c) => !c.ok) && !build.error}<span class="hint">{t('check.anyway')}</span>{/if}
                    </div>
                  </div>
                </Panel>
              {:else if flying}
                <div class="flightdock">
                  {#if !summary?.replay}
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
                        <Button pressed={paused} disabled={ended} onclick={() => setPaused(!paused)}>{paused ? t('shell.resume') : t('shell.pause')}</Button>
                      </div>
                      <Toolbar label={t('shell.show_on_craft')}>
                        <Tooltip text={t('top.forces_tip')}><Button small pressed={prefs.forces} onclick={() => setForces(!prefs.forces)}>{t('top.forces')}</Button></Tooltip>
                        <Tooltip text={t('top.stress_tip')}><Button small pressed={overlay === 'stress'} onclick={() => setOverlay('stress')}>{t('top.stress')}</Button></Tooltip>
                        <Tooltip text={t('top.heat_tip')}><Button small pressed={overlay === 'heat'} onclick={() => setOverlay('heat')}>{t('top.heat')}</Button></Tooltip>
                      </Toolbar>
                      <p class="hint keys">{t('shell.flight_keys')}</p>
                    </Panel>
                  {/if}
                  <Panel title={t('flight.recorder')}>
                    <div class="actions">
                      <select aria-label={t('flight.graph')} bind:value={prefs.graph}>
                        {#each GRAPHS as g (g.id)}<option value={g.id}>{graphLabel(g.id)}</option>{/each}
                      </select>
                      {#if summary?.scrubbing}<Button onclick={() => scrubTo(null)}>{t('flight.live')}</Button>{/if}
                    </div>
                    <div class="graph">
                      <Graph points={graphPoints} label={graphLabel(graphInfo.id)} unit={graphUnit(graphInfo.unit)} at={summary ? seconds(summary.tick) : null} />
                    </div>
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
            </div>
            <button type="button" class="dock-fold ui" onclick={() => (prefs.dockOpen = false)} title="Ctrl+J" aria-label={t('shell.hide_dock')}>⌄</button>
          </div>
        {:else}
          <button type="button" class="reopen dock-open ui" onclick={() => (prefs.dockOpen = true)} title="Ctrl+J">
            {screen === 'build' ? t('shell.show_preflight') : t('shell.show_dock')}
          </button>
        {/if}
      {/if}
    {:else}
      <!-- ================= Full pages ================= -->
      <div class="page ui">
        {#if screen === 'game'}
          <GameScreen onerror={failed} onplay={playedChallenge} onrun={() => (screen = 'flight')} />
        {:else if screen === 'worlds'}
          {#key worldsTab}<WorldsScreen initialTab={worldsTab} lowDetail={prefs.lowDetail} onerror={failed} />{/key}
        {:else if screen === 'explore'}
          <ExploreScreen onerror={failed} />
        {:else if screen === 'vehicles'}
          {#key vehiclesTab}<VehiclesScreen initialTab={vehiclesTab} lowDetail={prefs.lowDetail} onerror={failed} />{/key}
        {:else if screen === 'lessons'}
          <LessonsScreen joined={!!cls?.student} flying={!!summary} onerror={failed} onopen={openLesson} onloaded={playedChallenge} />
        {/if}
      </div>
    {/if}
  </div>

  <!-- ================= Side panel ================= -->
  {#if worldScreen && !inLab}
    {#if prefs.sideOpen}
      <aside class="side chrome" aria-label={t('shell.side')}>
        <Splitter bind:value={prefs.sideWidth} invert min={LIMITS.sideWidth[0]} max={LIMITS.sideWidth[1]} fallback={defaults().sideWidth} scale={access.text_scale} label={t('shell.resize_side')} />
        <div class="side-in">
          <div class="side-head">
            <span>{screen === 'build' ? t('shell.side_build') : t('shell.side_flight')}</span>
            <button type="button" class="ui" onclick={() => (prefs.sideOpen = false)} title="Ctrl+I" aria-label={t('shell.hide_side')}>›</button>
          </div>
          {#if screen === 'build' && build}
            <Panel title={t('build.stack')} collapsible open={!folded('stack')} ontoggle={fold('stack')}>
              <label class="field">
                <span>{t('build.name')}</span>
                <input value={build.name} maxlength="64" onchange={(e) => setStack(rows(), rowIndex, (e.target as HTMLInputElement).value)} />
              </label>
              <p class="hint">{t('shell.stack_hint')}</p>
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
                {:else}
                  <li class="hint">{t('shell.stack_empty')}</li>
                {/each}
              </ol>
              {#if build.error}<p class="error" role="alert">{build.error}</p>{/if}
              <div class="actions">
                <Button disabled={!!build.error} onclick={save}>{t('common.save')}</Button>
                <Tooltip text={t('build.undo_tip')}>
                  <Button small disabled={history.length === 0} onclick={undoBuild}>{t('build.undo')}</Button>
                </Tooltip>
                <Button small disabled={future.length === 0} onclick={redoBuild}>{t('menu.redo')}</Button>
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
            {:else}
              <p class="hint pad">{t('shell.pick_row')}</p>
            {/if}

            <Panel title={t('build.saved_crafts')} collapsible open={!folded('saved')} ontoggle={fold('saved')}>
              <List label={t('build.saved_crafts')} items={crafts.map((c) => ({ id: c, label: c }))} onpick={(c) => load(c.id)} empty={t('build.no_crafts')} />
            </Panel>
          {:else if flying}
            {#if reviewable && summary}
              <Panel title={t('review.title')} collapsible open={!folded('review')} ontoggle={fold('review')}>
                <p class={['outcome', { good: phase === 'orbit', bad: ['crashed', 'broke_up', 'failed'].includes(phase) }]} role="status">{outcomeWords(phase)}</p>
                <dl class="facts">
                  <dt>{t('review.peak')}</dt><dd>{tnum(Math.round(peak / 100) / 10)} km</dd>
                  <dt>{t('review.fastest')}</dt><dd>{tnum(Math.round(fastest))} m/s</dd>
                  <dt>{t('review.hardest_q')}</dt><dd>{(hardestQ / 1000).toFixed(1)} kPa</dd>
                  <dt>{t('review.worst_load')}</dt><dd>{Math.round(worstLoad * 100)} %</dd>
                  <dt>{t('review.time')}</dt><dd>{seconds(summary.tick).toFixed(0)} s</dd>
                </dl>
                {#if hintsFor(flightSit)}
                  {@const h = hintsFor(flightSit)!}
                  <p class="coach">{h.title}</p>
                  <ol class="hints">{#each h.hints.slice(0, hintStep[flightSit] ?? 0) as x, i (i)}<li>{x}</li>{/each}</ol>
                  {#if (hintStep[flightSit] ?? 0) < 3}<Button small onclick={nextHint}>{(hintStep[flightSit] ?? 0) === 0 ? t('review.why') : t('common.another_hint')}</Button>{/if}
                {:else if phase === 'orbit'}
                  <p class="coach good">{MISSION.done}</p>
                {/if}
                <div class="actions">
                  <Button primary onclick={() => show('build')}>{t('flow.improve_go')}</Button>
                  <Button onclick={launch}>{t('review.again')}</Button>
                  <Button small onclick={() => scrubTo(0)}>{t('review.watch')}</Button>
                  <Button small onclick={() => (prefs.graph = 'load')}>{t('review.graph_load')}</Button>
                </div>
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

            <Panel title={t('flight.warp')} collapsible open={!folded('warp')} ontoggle={fold('warp')}>
              <Toolbar label={t('flight.warp_levels')}>
                {#each WARP_LEVELS as w (w)}
                  <Button small pressed={summary?.warp === w} disabled={ended} onclick={() => warp(w)}>{w.toLocaleString()}×</Button>
                {/each}
              </Toolbar>
              <p class="hint">
                {#if warpNote}{warpNote}{:else if summary?.on_rails}{t('flight.on_rails')}{:else}{t('flight.warp_note')}{/if}
              </p>
            </Panel>

            {#if screen === 'map'}
              <Panel title={t('flight.planner')} collapsible open={!folded('planner')} ontoggle={fold('planner')}>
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
                  <Button disabled={!summary?.plan} onclick={() => call('clear_plan').catch(failed)}>{t('flight.clear')}</Button>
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
            {:else}
              <p class="hint pad">{t('shell.map_for_planner')}</p>
            {/if}
          {/if}
        </div>
      </aside>
    {:else}
      <aside class="side closed chrome" aria-label={t('shell.side')}>
        <button type="button" class="reopen ui" onclick={() => (prefs.sideOpen = true)} title="Ctrl+I" aria-label={t('shell.show_side')}>‹</button>
      </aside>
    {/if}
  {/if}

  <!-- ================= Drawer and the teacher's tools ================= -->
  {#if panel !== 'none'}
    <div class="over">
      {#if panel === 'teacher'}
        <Teacher
          kit={build?.kit ?? []}
          propellants={build?.propellants ?? []}
          propellantName={propName}
          onreplay={replayOpened}
          onclose={() => (panel = 'none')}
        />
      {:else}
        <div class="drawer ui">
          {#if panel === 'class'}
            <ClassPanel {cls} onchange={(c) => (cls = c)} onstart={startedMission} onresume={resumed} onclose={() => (panel = 'none')} />
          {:else if panel === 'settings'}
            <Settings settings={access} onchange={setAccess} onclose={() => (panel = 'none')} />
            <Panel title={t('shell.display')} solid>
              <div class="toggles">
                <Tooltip text={t('top.blur_tip')}><Button pressed={prefs.blur} onclick={() => setBlur(!prefs.blur)}>{t('top.blur')}</Button></Tooltip>
                <Tooltip text={t('top.low_detail_tip')}><Button pressed={prefs.lowDetail} onclick={() => setLowDetail(!prefs.lowDetail)}>{t('top.low_detail')}</Button></Tooltip>
                <Tooltip text={t('top.depth_tip')}><Button pressed={prefs.depth === 'standard'} onclick={() => setDepth(prefs.depth === 'standard' ? 'explorer' : 'standard')}>{prefs.depth === 'standard' ? t('top.depth_standard') : t('top.depth_explorer')}</Button></Tooltip>
              </div>
              <p class="hint solid-hint">{t('shell.saved_here')}</p>
              <div class="toggles"><Button onclick={() => { resetLayout(); notify(t('shell.layout_reset'), 'good'); }}>{t('menu.reset_layout')}</Button></div>
            </Panel>
          {:else if panel === 'words'}
            <Panel title={t('words.title')}>
              <dl class="words">
                {#each GLOSSARY as term (term.en)}
                  <dt>{term.en}</dt>
                  <dd>{meaningOf(term)}</dd>
                {/each}
              </dl>
              <div class="actions"><Button onclick={() => (panel = 'none')}>{t('common.close')}</Button></div>
            </Panel>
          {/if}
        </div>
      {/if}
    </div>
  {/if}

  {#if frame?.selected && picked && worldScreen && !inLab}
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

  <Toasts />

  {#if palette}
    <CommandPalette {commands} initial={palette.initial} onclose={() => (palette = null)} />
  {/if}

  {#if dialog === 'confirm' && confirmAsk}
    <Dialog title={confirmAsk.title} onclose={() => (dialog = 'none')}>
      <p class="dlg-body">{confirmAsk.body}</p>
      <div class="actions end">
        <Button onclick={() => (dialog = 'none')}>{confirmAsk.no}</Button>
        <Button primary onclick={() => { const r = confirmAsk!.run; dialog = 'none'; r(); }}>{confirmAsk.yes}</Button>
      </div>
    </Dialog>
  {:else if dialog === 'shortcuts'}
    <Dialog title={t('menu.shortcuts')} wide onclose={() => (dialog = 'none')}>
      <div class="keys-grid">
        <section>
          <h3>{t('shell.keys_everywhere')}</h3>
          <dl>{#each shortcutList as c (c.id)}<dt><kbd>{c.keys}</kbd></dt><dd>{c.label}</dd>{/each}<dt><kbd>Esc</kbd></dt><dd>{t('shell.key_esc')}</dd></dl>
        </section>
        <section>
          <h3>{t('shell.keys_flight')}</h3>
          <dl>
            {#each [['Space', 'key.stage'], ['Z', 'key.full'], ['X', 'key.off'], ['Shift / Ctrl', 'key.throttle'], ['A / D', 'key.pitch'], ['M', 'key.map'], ['P', 'key.pause'], [', / .', 'key.warp'], ['H', 'key.hint']] as [k, w] (k)}
              <dt><kbd>{k}</kbd></dt><dd>{t(w as Parameters<typeof t>[0])}</dd>
            {/each}
          </dl>
          <h3>{t('shell.keys_panels')}</h3>
          <p class="dlg-body">{t('settings.keys')} {t('shell.keys_resize')}</p>
        </section>
      </div>
    </Dialog>
  {:else if dialog === 'log'}
    <Dialog title={t('menu.log')} wide onclose={() => (dialog = 'none')}>
      {#if log.length === 0}<p class="dlg-body">{t('shell.log_empty')}</p>{/if}
      <ol class="log">
        {#each log as m (m.id)}
          <li class={m.kind}><time>{m.at.toLocaleTimeString()}</time><span>{m.text}</span></li>
        {/each}
      </ol>
    </Dialog>
  {/if}
</main>

{#snippet missionCard()}
  {#if summary?.replay}
    <!-- The replay banner says what is shown. -->
  {:else if cls?.active}
    <Panel title={t('mission.title', { title: cls.active.title })} collapsible open={!folded('mission')} ontoggle={fold('mission')}>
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
          <Button small onclick={() => (hintStep = { ...hintStep, class: (hintStep['class'] ?? 0) + 1 })}>{(hintStep['class'] ?? 0) === 0 ? t('common.hint') : t('common.another_hint')}</Button>
        {/if}
      {/if}
      <div class="actions">
        {#if flying}<Button primary disabled={handing || !summary} onclick={handIn}>{handing ? t('mission.checking') : t('mission.hand_in')}</Button>{/if}
        <Button small onclick={leaveMission}>{t('mission.leave')}</Button>
      </div>
      {#if handed}
        <p class={['coach', { good: handed.passed }]} role="status">{handed.summary}{handed.score !== null && handed.score_label ? ` ${t('mission.score', { label: scoreLabel(handed.score_label), score: tnum(handed.score) })}` : ''}</p>
        <p class="hint">{handed.sent ? t('mission.sent') : handed.queued ? t('mission.queued') : t('mission.not_sent')}</p>
      {/if}
    </Panel>
  {:else if prefs.mode === 'discovery'}
    <Panel title={t('mission.title', { title: MISSION.title })} collapsible open={!folded('mission')} ontoggle={fold('mission')}>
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
          <Button small onclick={nextHint}>{shownHints.length === 0 ? t('common.hint') : t('common.another_hint')}</Button>
        {/if}
      {:else if situation === 'in_orbit'}
        <p class="coach good">{t('mission.complete')}</p>
      {:else if !flying}
        <p class="coach good">{t('shell.coach_ready')}</p>
      {/if}
      <p class="hint">{t('shell.discovery_switch')} <button type="button" class="link" onclick={() => (prefs.mode = 'sandbox')}>{t('shell.hide_mission')}</button></p>
    </Panel>
  {/if}
{/snippet}

<style>
  /* ---- The frame: top bar, sidebar, stage, side panel. Nothing overlaps:
     every region has its own grid cell, and only the drawer, dialogs and
     toasts sit above the rest. ---- */
  .shell {
    --nav-w: 200px;
    position: relative;
    height: 100%;
    display: grid;
    grid-template-columns: var(--nav-w) minmax(0, 1fr) auto;
    grid-template-rows: 44px minmax(0, 1fr);
    grid-template-areas: 'top top top' 'nav stage side';
  }
  .shell.navc {
    --nav-w: 56px;
  }
  .topbar {
    grid-area: top;
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 10px;
    min-inline-size: 0;
    background: var(--glass-panel);
    box-shadow: inset 0 -1px 0 0 var(--glass-edge);
  }
  .brand {
    font: inherit;
    font-weight: 600;
    font-size: 15px;
    letter-spacing: 0.02em;
    color: var(--text-primary);
    background: none;
    border: 0;
    padding: 4px 6px;
    border-radius: 6px;
    cursor: pointer;
  }
  .brand:hover { background: var(--surface-hover); }
  .where {
    font-size: 13px;
    color: var(--text-secondary);
    padding-inline-start: 10px;
    border-inline-start: 1px solid var(--glass-edge);
    white-space: nowrap;
  }
  .grow { flex: 1; }
  .chip {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 2px 4px 2px 10px;
    border-radius: 8px;
    box-shadow: inset 0 0 0 1px var(--glass-edge);
    font-size: 13px;
    white-space: nowrap;
  }
  .chip .state { font-weight: 600; }
  .chip .state.good { color: var(--status-good); }
  .chip .state.bad { color: var(--status-critical); }
  .chip .clock { color: var(--text-secondary); font-variant-numeric: tabular-nums; }
  .chip button,
  .find {
    font: inherit;
    font-size: 13px;
    color: inherit;
    background: var(--surface-inset);
    border: 1px solid var(--glass-edge);
    border-radius: 6px;
    padding: 3px 10px;
    cursor: pointer;
  }
  .chip button:hover,
  .find:hover { background: var(--surface-hover); }
  .find { display: flex; gap: 10px; align-items: center; color: var(--text-secondary); }
  .find kbd { font: inherit; font-size: 11px; color: var(--text-disabled); }
  .topbar button:focus-visible,
  .reopen:focus-visible,
  .dock-fold:focus-visible,
  .side-head button:focus-visible,
  .link:focus-visible { outline: 2px solid var(--glass-focus); outline-offset: 2px; }

  .stage {
    grid-area: stage;
    position: relative;
    min-inline-size: 0;
    min-block-size: 0;
  }
  .stage.world {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: auto minmax(0, 1fr) auto;
    overflow: hidden;
    gap: 8px;
    padding: 8px;
  }
  .flowrow { min-inline-size: 0; }
  .banner,
  .labbar {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 6px 12px;
    border-radius: 10px;
    background: var(--glass-panel);
    box-shadow: inset 0 0 0 1px var(--glass-edge);
    font-size: 13px;
  }
  .banner span { flex: 1; }
  .lab-about { color: var(--text-secondary); }
  .body {
    display: flex;
    min-block-size: 0;
    gap: 0;
  }
  .left {
    display: flex;
    min-block-size: 0;
    flex: none;
  }
  .col {
    inline-size: var(--left-w);
    min-block-size: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-inline-end: 4px;
    pointer-events: auto;
    scrollbar-gutter: stable;
  }
  .col > :global(*) { flex: none; }
  /* The lab's panels bring their own column; here the stage's column scrolls. */
  .col :global(.column) { max-block-size: none; overflow: visible; }
  .centre {
    position: relative;
    flex: 1;
    min-inline-size: 0;
  }
  .bench-note {
    position: absolute;
    inset-block-end: 4px;
    inset-inline-end: 8px;
    margin: 0;
    font-size: 12px;
    color: var(--text-secondary);
    text-shadow: 0 1px 3px var(--accent-blue);
    opacity: 0;
  }
  .reopen {
    pointer-events: auto;
    font: inherit;
    color: var(--text-secondary);
    background: var(--glass-panel);
    border: 1px solid var(--glass-edge);
    border-radius: 8px;
    cursor: pointer;
  }
  .reopen:hover { color: var(--text-primary); background: var(--surface-hover); }
  .left-open { align-self: start; inline-size: 24px; block-size: 64px; margin-inline-end: 8px; }
  .dock-open { justify-self: center; padding: 4px 14px; font-size: 13px; }
  .dock {
    position: relative;
    display: flex;
    flex-direction: column;
    min-block-size: 0;
  }
  .dock.tall .dock-in { block-size: var(--dock-h); }
  .dock-in { min-block-size: 0; }
  .dock:not(.tall) .dock-in { max-block-size: 40vh; overflow-y: auto; }
  .dock-fold {
    position: absolute;
    inset-block-start: 6px;
    inset-inline-end: 8px;
    pointer-events: auto;
    font: inherit;
    font-size: 14px;
    line-height: 1;
    color: var(--text-secondary);
    background: none;
    border: 1px solid transparent;
    border-radius: 6px;
    padding: 2px 6px;
    cursor: pointer;
  }
  .dock-fold:hover { color: var(--text-primary); border-color: var(--glass-edge); }
  .flightdock {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.4fr);
    gap: 8px;
    block-size: 100%;
  }
  .flightdock > :global(.panel) { min-block-size: 0; overflow-y: auto; }
  .graph :global(svg) { inline-size: 100%; block-size: auto; max-block-size: calc(var(--dock-h) - 130px); }
  .keys { font-size: 12px; }
  .preflight {
    display: grid;
    grid-template-columns: minmax(0, 1.1fr) minmax(0, 2fr) auto;
    gap: 16px;
    align-items: start;
  }
  .checks { list-style: none; margin: 0; padding: 0; display: grid; gap: 6px; font-size: 13px; }
  .checks li { display: flex; gap: 8px; align-items: start; }
  .checks .mark {
    flex: none; display: inline-grid; place-items: center; inline-size: 18px; block-size: 18px; border-radius: 50%;
    font-size: 11px; font-weight: 700; color: var(--text-solid-primary);
  }
  .checks .ok .mark { background: var(--status-good); }
  .checks .no .mark { background: var(--status-warning); }
  .checks .word { font-size: 12px; }
  .checks .ok .word { color: var(--status-good); }
  .checks .no .word { color: var(--status-warning); }
  .checks .detail { color: var(--text-secondary); font-size: 12px; }
  .figs { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 4px 16px; }
  .figs .wide { grid-column: 1 / -1; }
  .go { display: grid; gap: 4px; justify-items: center; max-inline-size: 160px; text-align: center; }
  .go :global(button) { min-block-size: 44px; padding-inline: 22px; font-weight: 600; }

  .side {
    grid-area: side;
    pointer-events: auto;
    display: flex;
    min-block-size: 0;
    background: var(--glass-panel);
    box-shadow: inset 1px 0 0 0 var(--glass-edge);
  }
  .side.closed { padding: 8px 4px; background: transparent; box-shadow: none; }
  .side.closed .reopen { inline-size: 24px; block-size: 64px; }
  .side-in {
    inline-size: var(--side-w);
    min-block-size: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px 10px 12px 6px;
    scrollbar-gutter: stable;
  }
  .side-in > :global(*) { flex: none; }
  .side-in :global(.panel) { background: transparent; box-shadow: inset 0 0 0 1px var(--glass-edge); }
  .side-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text-secondary);
  }
  .side-head button {
    font: inherit; color: inherit; background: none; border: 1px solid var(--glass-edge); border-radius: 6px;
    inline-size: 26px; block-size: 24px; cursor: pointer;
  }
  .pad { padding: 0 6px; }

  .page {
    position: absolute;
    inset: 0;
    overflow: auto;
    padding: 16px;
    pointer-events: auto;
    contain: paint;
    isolation: isolate;
    background: var(--surface-scrim-strong);
    color: var(--text-primary);
  }

  .over {
    grid-row: 2;
    grid-column: 2 / 4;
    position: relative;
    z-index: 40;
    pointer-events: none;
  }
  .drawer {
    position: absolute;
    inset-block: 8px;
    inset-inline-end: 8px;
    inline-size: min(440px, calc(100% - 16px));
    overflow-y: auto;
    display: grid;
    gap: 8px;
    align-content: start;
    pointer-events: auto;
  }
  .toggles { display: flex; flex-wrap: wrap; gap: 6px; margin-block-start: 8px; }
  .hint.solid-hint { color: var(--text-solid-secondary); }
  .words { margin: 0; display: grid; gap: 2px; font-size: 13px; }
  .words dt { font-weight: 600; margin-block-start: 6px; }
  .words dd { margin: 0; color: var(--text-secondary); }

  /* ---- Overlays in the world ---- */
  .legend {
    position: absolute;
    inset-block-start: 0;
    inset-inline-start: 50%;
    transform: translateX(-50%);
    pointer-events: none;
    display: inline-flex;
    gap: 8px;
    align-items: center;
    font-size: 12px;
    color: var(--text-secondary);
    background: var(--glass-panel);
    padding: 4px 10px;
    border-radius: 8px;
    white-space: nowrap;
  }
  .legend .ramp { width: 120px; height: 8px; background: linear-gradient(90deg, var(--accent-bluish-green), var(--accent-yellow) 50%, var(--accent-orange) 80%, var(--status-critical)); }
  .captions {
    position: absolute;
    inset-block-end: 8px;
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

  /* ---- Panel contents (as before) ---- */
  .card { display: flex; gap: 10px; align-items: center; }
  .card .figures { margin: 0; }
  .coach { margin: 8px 0 0; font-weight: 600; }
  .coach.good, .good { color: var(--status-good); }
  .bad { color: var(--status-critical); }
  .hints { margin: 4px 0 8px; padding-inline-start: 20px; font-size: 13px; display: grid; gap: 4px; }
  .attempts { list-style: none; margin: 4px 0 0; padding: 0; display: grid; gap: 2px; font-size: 12px; }
  .attempts li { display: flex; justify-content: space-between; gap: 8px; }
  .outcome { margin: 0; font-size: 17px; font-weight: 600; }
  .facts { display: grid; grid-template-columns: 1fr auto; gap: 2px 12px; margin: 8px 0 0; font-size: 13px; }
  .facts dt { color: var(--text-secondary); }
  .facts dd { margin: 0; text-align: end; font-variant-numeric: tabular-nums; }
  .gauges { display: grid; gap: 6px; }
  .phase { display: flex; justify-content: space-between; margin: 0; }
  .phase span:first-child { color: var(--text-secondary); }
  .phase span:last-child { text-transform: capitalize; font-weight: 600; }
  .phase[data-bad='true'] span:last-child { color: var(--status-critical); }
  .phase[data-good='true'] span:last-child { color: var(--status-good); }
  .name { margin: 0 0 6px; font-weight: 600; }
  .hint, .figures { margin: 6px 0 0; font-size: 13px; color: var(--text-secondary); }
  .figures { color: var(--text-primary); }
  .error { margin: 6px 0 0; font-size: 13px; color: var(--status-critical); }
  .actions { display: flex; flex-wrap: wrap; gap: 6px; margin-block-start: 8px; }
  .actions.end { justify-content: flex-end; }
  .field { display: grid; gap: 2px; margin-block-start: 8px; font-size: 13px; }
  .field span { color: var(--text-secondary); }
  .link { font: inherit; background: none; border: 0; padding: 0; color: var(--glass-focus); text-decoration: underline; cursor: pointer; }
  .stack { list-style: none; margin: 8px 0 0; padding: 0; display: grid; gap: 2px; }
  .stack li { display: flex; gap: 4px; }
  .row { flex: 1; display: flex; justify-content: space-between; text-align: start; }
  .row[aria-pressed='true'] { box-shadow: inset 0 0 0 2px var(--glass-focus); }
  .tag { color: var(--text-secondary); font-size: 12px; }
  .row-tools { display: flex; gap: 2px; }
  button.row,
  .row-tools button {
    font: inherit;
    font-size: 13px;
    color: inherit;
    background: var(--surface-inset);
    border: 1px solid var(--glass-edge);
    border-radius: 6px;
    padding: 3px 8px;
    min-block-size: 28px;
    cursor: pointer;
  }
  .row-tools button { min-inline-size: 28px; }
  button.row:hover, .row-tools button:hover:not(:disabled) { background: var(--surface-hover); }
  .row-tools button:disabled { opacity: 0.5; cursor: default; }
  button:focus-visible { outline: 2px solid var(--glass-focus); outline-offset: 2px; }
  .bar { display: flex; block-size: 8px; margin-block-start: 6px; border-radius: 4px; overflow: hidden; background: var(--surface-inset); }
  .bar span { background: var(--status-warning); }
  .bar .over { background: var(--status-critical); }
  .scrubber { inline-size: 100%; }
  input, select {
    font: inherit;
    color: inherit;
    background: var(--surface-inset);
    border: 1px solid var(--glass-edge);
    border-radius: 6px;
    padding: 4px 8px;
    min-inline-size: 0;
  }
  input[type='range'] { padding: 0; accent-color: var(--accent-sky-blue); }
  input:focus-visible, select:focus-visible { outline: 2px solid var(--glass-focus); outline-offset: 2px; }
  .groups { margin-top: 10px; }
  .groups summary { cursor: pointer; color: var(--text-secondary); }
  .groups ul { list-style: none; padding: 0; margin: 6px 0 0; display: grid; gap: 4px; }
  .groups li { display: flex; gap: 6px; align-items: center; font-size: 13px; }
  .groups li span { flex: 1; }
  .groups button[aria-label] { background: none; border: 0; color: var(--text-secondary); cursor: pointer; }

  /* ---- Dialog contents ---- */
  .dlg-body { margin: 0 0 8px; font-size: 14px; color: var(--text-solid-secondary); }
  .keys-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 20px; }
  .keys-grid h3 { margin: 8px 0 6px; font-size: 13px; color: var(--text-solid-secondary); }
  .keys-grid dl { display: grid; grid-template-columns: auto 1fr; gap: 4px 12px; margin: 0; font-size: 13px; }
  .keys-grid dt { white-space: nowrap; }
  .keys-grid dd { margin: 0; }
  kbd { font: inherit; font-size: 12px; padding: 0 5px; border-radius: 4px; border: 1px solid var(--surface-solid-edge); }
  .log { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; font-size: 13px; }
  .log li { display: grid; grid-template-columns: 80px 1fr; gap: 8px; }
  .log time { color: var(--text-solid-secondary); }
  .log .error span { color: var(--status-solid-critical); }

  /* ---- Narrow windows (the app allows 1024 × 600) ---- */
  @media (max-width: 1200px) {
    .preflight { grid-template-columns: minmax(0, 1fr) auto; }
    .preflight .figs { display: none; }
    .where { display: none; }
  }
  @media (max-height: 700px) {
    .shell { grid-template-rows: 40px minmax(0, 1fr); }
  }
</style>
