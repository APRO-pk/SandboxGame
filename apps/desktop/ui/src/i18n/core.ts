// Words for the panels, in English and Urdu. Pure functions, so the unit
// tests can check every key without the app.
//
// - Keys come from the English table, which is the source.
// - `{name}` in a string is replaced by the parameter of that name.
// - A key with `_one` and `_other` forms is picked by the count `n`.
// - A missing Urdu string shows the English with a small marker and is
//   remembered for the translators (spec: "No blank labels").
import { en } from './en.ts';
import { ur } from './ur.ts';

export type Lang = 'en' | 'ur';
export type Key = keyof typeof en;
export type Params = Record<string, string | number>;

export const TABLES: Record<Lang, Partial<Record<Key, string>>> = { en, ur };
export const MISSING_MARK = ' ⁽ᴱᴺ⁾';

const missing = new Set<string>();

/** Urdu keys asked for that have no translation yet. */
export function missingKeys(): string[] {
  return [...missing].sort();
}

function fill(s: string, p: Params | undefined, lang: Lang): string {
  if (!p) return s;
  return s.replace(/\{(\w+)\}/g, (all, k: string) => {
    const v = p[k];
    if (v === undefined) return all;
    return typeof v === 'number' ? number(v, lang) : keep(lang, v);
  });
}

/** Numbers stay in Western digits in both languages, as in Pakistani
 * science textbooks, with grouping for thousands. */
export function number(v: number, _lang: Lang, digits?: number): string {
  return v.toLocaleString('en-US', digits === undefined ? undefined : { minimumFractionDigits: digits, maximumFractionDigits: digits });
}

/** Bidirectional isolates, so figures and names never reorder inside Urdu:
 * - each figure with its unit ("20 km", "290 × 296 km") goes in a
 *   left-to-right isolate (U+2066 ... U+2069);
 * - each filled-in name, address or date goes in a first-strong isolate
 *   (U+2068 ... U+2069), so "Student 29" or "http://host:7878" stays whole.
 * The marks are invisible; `plain()` strips them. */
const LRI = '\u2066';
const FSI = '\u2068';
const PDI = '\u2069';
const FIGURE =
  /[+−-]?\d[\d,.]*(?:\s?[×±]\s?\d[\d,.]*)*(?:\s?(?:km\/s|m\/s|km|kg|kPa|MN·m|MN|MPa|m|s|t|g|%|°)(?![\p{L}]))?/gu;
export const NUMERIC = /^[+−-]?[\d\s.,×±%]+$/;

/** Wraps the figures of `s` outside any isolate already in it. */
export function isolate(lang: Lang, s: string): string {
  if (lang !== 'ur') return s;
  let out = '';
  let depth = 0;
  let run = '';
  const flush = () => {
    out += run.replace(FIGURE, (f) => `${LRI}${f}${PDI}`);
    run = '';
  };
  for (const ch of s) {
    if (ch === LRI || ch === FSI || ch === '\u2067') {
      if (depth === 0) flush();
      depth++;
      out += ch;
    } else if (ch === PDI && depth > 0) {
      depth--;
      out += ch;
    } else if (depth > 0) out += ch;
    else run += ch;
  }
  flush();
  return out;
}
/** A filled-in value kept whole in Urdu text. */
export const keep = (lang: Lang, v: string) => (lang === 'ur' && v && !NUMERIC.test(v) ? `${FSI}${v}${PDI}` : v);
/** Text without the isolate marks. */
export const plain = (s: string) => s.replace(/[\u2066-\u2069]/g, '');

export function translate(lang: Lang, key: Key, p?: Params): string {
  const s = TABLES[lang][key];
  if (s !== undefined) return isolate(lang, fill(s, p, lang));
  const e = en[key];
  if (e === undefined) return key;
  if (lang !== 'en') {
    if (!missing.has(key)) {
      missing.add(key);
      console.warn(`no ${lang} text for "${key}"`);
    }
    return fill(e, p, 'en') + MISSING_MARK;
  }
  return fill(e, p, lang);
}

/** The `_one` or `_other` form of `base`, by `n`. */
export function plural(lang: Lang, base: string, n: number, p?: Params): string {
  const key = `${base}_${n === 1 ? 'one' : 'other'}` as Key;
  return translate(lang, key, { n, ...p });
}

/** Whether a key exists (for keys built from ids, such as kit parts). */
export function has(key: string): key is Key {
  return key in en;
}
