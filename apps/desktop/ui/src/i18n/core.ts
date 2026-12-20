// Words for the panels. Pure functions, so the unit tests can check every
// key without the app. The app is English only.
//
// - `{name}` in a string is replaced by the parameter of that name.
// - A key with `_one` and `_other` forms is picked by the count `n`.
import { en } from './en.ts';

export type Key = keyof typeof en;
export type Params = Record<string, string | number>;

function fill(s: string, p: Params | undefined): string {
  if (!p) return s;
  return s.replace(/\{(\w+)\}/g, (all, k: string) => {
    const v = p[k];
    if (v === undefined) return all;
    return typeof v === 'number' ? number(v) : v;
  });
}

/** A number with grouping for thousands, and `digits` decimals if given. */
export function number(v: number, digits?: number): string {
  return v.toLocaleString('en-US', digits === undefined ? undefined : { minimumFractionDigits: digits, maximumFractionDigits: digits });
}

/** The words for `key`, with `{name}` holes filled from `p`. */
export function translate(key: Key, p?: Params): string {
  const s = en[key];
  return s === undefined ? key : fill(s, p);
}

/** The `_one` or `_other` form of `base`, by `n`. */
export function plural(base: string, n: number, p?: Params): string {
  const key = `${base}_${n === 1 ? 'one' : 'other'}` as Key;
  return translate(key, { n, ...p });
}

/** Whether a key exists (for keys built from ids, such as kit parts). */
export function has(key: string): key is Key {
  return key in en;
}

/** "Engine (lox_kerosene)", "Tank (pair)", "Fin", ... as the flight names
 * them, in readable words. Null for any other text. */
export function bodyName(s: string): string | null {
  const m = s.match(/^(Engine|Tank) \(([a-z0-9_]+)\)$/);
  if (m) {
    const b = translate(m[1] === 'Engine' ? 'body.engine' : 'body.tank');
    const prop = `prop.${m[2]}`;
    return has(prop) ? `${b} (${translate(prop).toLowerCase()})` : s;
  }
  const names: Record<string, Key> = {
    Decoupler: 'body.decoupler',
    Fin: 'body.fin',
    'Nose cone': 'body.nose_cone',
    'Probe core': 'body.probe_core',
    'a part': 'body.a_part',
  };
  return names[s] ? translate(names[s]) : null;
}
