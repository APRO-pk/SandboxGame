// The saved layout and display choices: their shape, defaults and a
// forgiving reader. Pure, so the unit tests can feed it broken data.
import type { Depth, Mode } from '../learn/coach.ts';

export type LabMode = 'bench' | 'work' | 'propellants';

export type Prefs = {
  depth: Depth;
  mode: Mode;
  labMode: LabMode;
  /** The sidebar shows icons only. */
  navCollapsed: boolean;
  /** The right-hand side panel, CSS pixels, and whether it is open. */
  sideWidth: number;
  sideOpen: boolean;
  /** The left-hand tool column. */
  leftWidth: number;
  leftOpen: boolean;
  /** The bottom dock (flight controls and recorder, the craft's figures). */
  dockHeight: number;
  dockOpen: boolean;
  blur: boolean;
  lowDetail: boolean;
  forces: boolean;
  graph: string;
  showWords: boolean;
  /** Panels the player folded shut, by name. */
  folded: Record<string, boolean>;
  /** Set once the player has left the home screen at least once. */
  seenHome: boolean;
  /** The screen to go back to with Continue. */
  lastScreen: 'build' | 'lab' | 'vehicles' | 'worlds' | 'explore' | 'game' | 'lessons';
};

export const LIMITS = {
  sideWidth: [260, 560],
  leftWidth: [220, 460],
  dockHeight: [140, 460],
} as const;

export const KEY = 'sandbox.prefs';

type Read = (key: string) => string | null;
const store: Read = (k) => (typeof localStorage === 'undefined' ? null : localStorage.getItem(k));

function legacy<T extends string>(read: Read, key: string, allowed: readonly T[], fallback: T): T {
  const v = read(key);
  return v && (allowed as readonly string[]).includes(v) ? (v as T) : fallback;
}

export function defaults(read: Read = store): Prefs {
  return {
    depth: legacy(read, 'depth', ['explorer', 'standard'] as const, 'explorer'),
    mode: legacy(read, 'mode', ['discovery', 'sandbox'] as const, 'discovery'),
    labMode: legacy(read, 'labMode', ['bench', 'work', 'propellants'] as const, 'bench'),
    navCollapsed: false,
    sideWidth: 300,
    sideOpen: true,
    leftWidth: 270,
    leftOpen: true,
    dockHeight: 230,
    dockOpen: true,
    blur: true,
    lowDetail: false,
    forces: false,
    graph: 'altitude',
    showWords: false,
    folded: {},
    seenHome: false,
    lastScreen: 'build',
  };
}

const clamp = (v: unknown, [lo, hi]: readonly [number, number], d: number) =>
  typeof v === 'number' && Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : d;

/** Reads the saved choices, keeping only values of the right kind. */
export function parse(raw: string | null, read: Read = store): Prefs {
  const d = defaults(read);
  let saved: Partial<Record<keyof Prefs, unknown>> = {};
  try {
    const v = JSON.parse(raw ?? '{}');
    if (v && typeof v === 'object') saved = v;
  } catch {
    saved = {};
  }
  const out: Prefs = { ...d };
  for (const k of Object.keys(d) as (keyof Prefs)[]) {
    const v = saved[k];
    if (v === undefined || typeof v !== typeof d[k]) continue;
    (out as Record<string, unknown>)[k] = v;
  }
  out.sideWidth = clamp(saved.sideWidth, LIMITS.sideWidth, d.sideWidth);
  out.leftWidth = clamp(saved.leftWidth, LIMITS.leftWidth, d.leftWidth);
  out.dockHeight = clamp(saved.dockHeight, LIMITS.dockHeight, d.dockHeight);
  if (!['explorer', 'standard'].includes(out.depth)) out.depth = d.depth;
  if (!['discovery', 'sandbox'].includes(out.mode)) out.mode = d.mode;
  if (!['bench', 'work', 'propellants'].includes(out.labMode)) out.labMode = d.labMode;
  if (typeof out.folded !== 'object' || out.folded === null || Array.isArray(out.folded)) out.folded = {};
  return out;
}
