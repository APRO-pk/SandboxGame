// The coach: Discovery mode's mission and its three-step hints. Pure
// functions of what the panels already know (the builder's figures and the
// flight summary), so they are unit-tested without the app.
//
// Each situation has three hints, from a nudge to the answer:
//   1. a question that points at the problem,
//   2. what to look at, and where,
//   3. what to change.
// A hint is only shown when the player asks for it.

import { translate, type Key, type Lang } from '../i18n/core.ts';

export type Depth = 'explorer' | 'standard';
export type Mode = 'sandbox' | 'discovery';

/** Only the fields the coach reads, so tests can build them by hand. */
export type BuildFacts = {
  thrust_to_weight: number | null;
  stability_calibers: number;
  delta_v_m_s: number;
  stages: number;
  error: string | null;
};

export type FlightFacts = {
  phase: string;
  altitude_m: number;
  vertical_speed_m_s: number;
  apsides_km: [number, number] | null;
  failure: { kind: string; part: string } | null;
  /** Highest altitude reached so far, m. */
  peak_m: number;
  throttle: number;
  stages_left: number;
};

export type Situation =
  | 'stack_error'
  | 'wont_lift'
  | 'unstable'
  | 'short_of_dv'
  | 'broke_up'
  | 'straight_up'
  | 'not_sideways'
  | 'in_orbit'
  | 'none';

/** About 7,800 m/s for a low orbit plus about 1,600 m/s lost to gravity and air. */
export const ORBIT_DV_M_S = 9400;
export const MIN_TWR = 1.2;
/** Below 0 the centre of pressure is ahead of the centre of mass and the
 * rocket tries to flip; from 0 to 1 the engine's steering holds it. */
export const MIN_STABILITY = 0;
/** A low point above this counts as a stable orbit (the app's own line). */
export const STABLE_LOW_KM = 140;

export const MISSION = {
  id: 'first_orbit',
  title: 'First orbit',
  goal: 'Build a rocket from the starter kit and put it in a stable orbit about 300 km up.',
  done: 'Stable orbit. It will go round about every 90 minutes without using any more fuel.',
};

/** What is wrong with the design, most important first. */
export function buildSituation(b: BuildFacts | null): Situation {
  if (!b || b.error) return 'stack_error';
  if (b.thrust_to_weight !== null && b.thrust_to_weight < MIN_TWR) return 'wont_lift';
  if (b.stability_calibers < MIN_STABILITY) return 'unstable';
  if (b.delta_v_m_s < ORBIT_DV_M_S) return 'short_of_dv';
  return 'none';
}

/** What happened in the flight, or `none` while it is going fine. */
export function flightSituation(f: FlightFacts | null): Situation {
  if (!f) return 'none';
  if (f.phase === 'orbit') return 'in_orbit';
  if (f.failure || f.phase === 'broke_up') return 'broke_up';
  const over = ['crashed', 'landed', 'failed'].includes(f.phase);
  const falling = f.phase === 'flying' && f.vertical_speed_m_s < 0 && f.throttle === 0 && f.stages_left === 0;
  if (over || falling) {
    // Straight up and back down, or high but not fast enough sideways.
    const low = f.apsides_km ? f.apsides_km[0] : -6371;
    if (f.peak_m < 100_000 || low < -3000) return 'straight_up';
    return 'not_sideways';
  }
  return 'none';
}

type Hints = [string, string, string];
type Problem = Exclude<Situation, 'none' | 'in_orbit'>;

/** The hints for a problem, in `lang`: a question, where to look, what to change. */
export function hintsFor(s: Situation, lang: Lang = 'en'): { title: string; hints: Hints } | null {
  if (s === 'none' || s === 'in_orbit') return null;
  const p: Problem = s;
  const params = { twr: String(MIN_TWR), dv: ORBIT_DV_M_S.toLocaleString('en') };
  const k = (n: 1 | 2 | 3) => translate(lang, `coach.${p}.${n}` as Key, params);
  return { title: translate(lang, `coach.${p}` as Key), hints: [k(1), k(2), k(3)] };
}

/** Discovery's first mission in `lang`. */
export function missionIn(lang: Lang = 'en') {
  return {
    id: MISSION.id,
    title: translate(lang, 'coach.mission'),
    goal: translate(lang, 'coach.goal'),
    done: translate(lang, 'coach.done'),
  };
}

/** The gauges each depth shows. Explorer keeps to the few that matter. */
export const GAUGES: Record<Depth, string[]> = {
  explorer: ['status', 'altitude', 'speed', 'low_point'],
  standard: ['status', 'altitude', 'speed', 'low_point', 'high_point', 'q', 'load', 'dv', 'fps'],
};
