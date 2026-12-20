// The panels' current language, as reactive state, and `t()` bound to it.
// The app saves the choice with the other settings; the page also keeps it
// in localStorage so the title screen opens in the right language before
// the app answers. Urdu sets dir="rtl" on the page: the glass kit lays out
// with logical properties (inline-start and inline-end), so panels mirror.
import { message, bodyName } from './messages.ts';
import { number, plural as pluralIn, translate, type Key, type Lang, type Params } from './core.ts';

const asked = typeof location !== 'undefined' ? new URLSearchParams(location.search).get('lang') : null;
const saved = (asked ?? (typeof localStorage !== 'undefined' && localStorage.getItem('lang'))) as Lang | null;
const state = $state<{ lang: Lang }>({ lang: saved === 'ur' ? 'ur' : 'en' });

function apply(l: Lang) {
  if (typeof document === 'undefined') return;
  document.documentElement.lang = l;
  document.documentElement.dir = l === 'ur' ? 'rtl' : 'ltr';
}
apply(state.lang);

export const i18n = {
  get lang(): Lang {
    return state.lang;
  },
  set lang(l: Lang) {
    state.lang = l;
    if (typeof localStorage !== 'undefined') localStorage.setItem('lang', l);
    apply(l);
  },
  get rtl(): boolean {
    return state.lang === 'ur';
  },
};

/** The words for `key` in the current language. */
export const t = (key: Key, p?: Params) => translate(state.lang, key, p);
/** The `_one` or `_other` form of `base` for the count `n`. */
export const tn = (base: string, n: number, p?: Params) => pluralIn(state.lang, base, n, p);
/** A sentence from the app (an error, a mark, a mission card line). */
export const tm = (s: string) => message(state.lang, s);
/** A flight body's name ("Engine (lox_kerosene)"). */
export const tb = (s: string) => bodyName(state.lang, s) ?? tm(s);
/** A kit part, template, propellant or material by its id, or the id. */
export function tid(group: 'kit' | 'template' | 'prop' | 'material', id: string, about = false): string {
  const key = `${group}.${id}${about ? '.about' : ''}`;
  return key in TABLE_EN ? translate(state.lang, key as Key) : id;
}
/** A number in the current language's style. */
export const tnum = (v: number, digits?: number) => number(v, state.lang, digits);

import { en as TABLE_EN } from './en.ts';
