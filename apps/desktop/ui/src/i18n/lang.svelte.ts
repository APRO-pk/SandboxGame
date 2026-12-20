// The panels' words: `t()` and its helpers. English only.
import { bodyName, has, number, plural, translate, type Key, type Params } from './core.ts';

/** The words for `key`. */
export const t = (key: Key, p?: Params) => translate(key, p);
/** The `_one` or `_other` form of `base` for the count `n`. */
export const tn = (base: string, n: number, p?: Params) => plural(base, n, p);
/** A flight body's name ("Engine (lox_kerosene)"). */
export const tb = (s: string) => bodyName(s) ?? s;
/** A kit part, template, propellant or material by its id, or the id. */
export function tid(group: 'kit' | 'template' | 'prop' | 'material', id: string, about = false): string {
  const key = `${group}.${id}${about ? '.about' : ''}`;
  return has(key) ? translate(key) : id;
}
/** A number with grouping for thousands. */
export const tnum = (v: number, digits?: number) => number(v, digits);
