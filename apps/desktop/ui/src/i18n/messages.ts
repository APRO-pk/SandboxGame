// Sentences the Rust side sends in English (errors, mission cards, marks,
// the feasibility check) shown in the reader's language. Each pattern is
// an English template with `{name}` holes; the Urdu template uses the same
// holes. What fills a hole is translated too if it is itself a known
// sentence or word (a part name, a goal), so nested sentences work:
//   "Did not orbit at 300 ± 20 km: climbed to 120 km and 900 m/s."
// A sentence no pattern matches is shown in English with the marker and
// logged once, the same as a missing key.
import { MISSING_MARK, NUMERIC, isolate, keep, plain, translate, type Lang } from './core.ts';

type Pattern = [en: string, ur: string];

/** Most specific first: the first full match wins. */
export const PATTERNS: Pattern[] = [
  // ---- Marks (crates/class/src/judge.rs, verify.rs) ----
  ['Met the goal ({what}) but not within the time limit: {reached}.', 'ہدف حاصل ہوا ({what}) لیکن مقررہ وقت میں نہیں: {reached}۔'],
  ['Met the goal ({what}): {reached}.', 'ہدف حاصل ہوا ({what}): {reached}۔'],
  ['Did not {what}: {broke}; it had {reached}.', 'یہ نہ ہو سکا: {what}۔ {broke}؛ اس وقت تک {reached}۔'],
  ['Did not {what}: {reached}.', 'یہ نہ ہو سکا: {what}۔ {reached}۔'],
  ['Broke a mission rule: {why}. {rest}', 'مشن کا ایک اصول ٹوٹا: {why}۔ {rest}'],
  ['Not verified: {why}. The app showed the student a pass.', 'تصدیق نہیں ہوئی: {why}۔ ایپ نے طالب علم کو پاس دکھایا تھا۔'],
  ['Not verified: {why}. The app showed the student a fail.', 'تصدیق نہیں ہوئی: {why}۔ ایپ نے طالب علم کو فیل دکھایا تھا۔'],
  ['{mark} The school server did not take it: {why}', '{mark} اسکول سرور نے اسے قبول نہیں کیا: {why}'],
  ['{mark} Join your class and it is sent.', '{mark} اپنی جماعت میں شامل ہوں تو یہ بھیج دی جائے گی۔'],
  ['reach {km} km', '{km} km تک پہنچنا'],
  ['reach {v} m/s', '{v} m/s تک پہنچنا'],
  ['orbit at {km} ± {tol} km', '{km} ± {tol} km پر مدار'],
  ['carry {kg} kg to a {km} km orbit', '{kg} kg کو {km} km کے مدار تک لے جانا'],
  ['ended on a {lo} × {hi} km orbit', '{lo} × {hi} km کے مدار پر ختم ہوئی'],
  ['climbed to {km} km and {v} m/s', '{km} km اور {v} m/s تک پہنچی'],
  ['the {part} crushed at {t} s', '{part} {t} s پر دب کر ٹوٹ گیا'],
  ['the {part} pulled apart at {t} s', '{part} {t} s پر کھنچ کر الگ ہو گیا'],
  ['the {part} bent at {t} s', '{part} {t} s پر مڑ گیا'],
  ['the autopilot flew {n} s of it, and this mission is flown by hand', 'اس کے {n} s آٹو پائلٹ نے اڑائے، اور یہ مشن ہاتھ سے اڑانا ہے'],
  ['more than two hours were flown off rails', 'دو گھنٹے سے زیادہ پٹری کے بغیر اڑایا گیا'],
  ['the flight is longer than 30 days', 'پرواز 30 دن سے لمبی ہے'],
  ['the run file is damaged', 'پرواز کی فائل خراب ہے'],
  ['the craft cannot be built: {e}', 'جہاز نہیں بن سکتا: {e}'],
  ['the craft file is not valid: {e}', 'جہاز کی فائل درست نہیں: {e}'],

  // ---- Mission cards (apps/desktop/src-tauri/src/classroom.rs) ----
  ['Reach {km} km up', '{km} km اوپر تک پہنچیں'],
  ['Reach {v} m/s', '{v} m/s تک پہنچیں'],
  ['Orbit at {km} km, give or take {tol} km', '{km} km پر مدار، {tol} km کم یا زیادہ'],
  ['Carry {kg} kg to an orbit at {km} km, give or take {tol} km', '{kg} kg کو {km} km کے مدار تک لے جائیں، {tol} km کم یا زیادہ'],
  ['Pass or fail', 'پاس یا فیل'],
  ['Lightest rocket that does it wins', 'جو سب سے ہلکا راکٹ یہ کر لے وہ جیتے'],
  ['Fewest parts that do it wins', 'جو سب سے کم پرزوں سے یہ کر لے وہ جیتے'],
  ['Do it within {s} seconds of launch', 'لانچ کے {s} سیکنڈ کے اندر کریں'],
  ['Parts: {list}', 'پرزے: {list}'],
  ['Propellants: {list}', 'ایندھن: {list}'],
  ['At most {t} t at launch', 'لانچ کے وقت زیادہ سے زیادہ {t} t'],
  ['Budget {c}', 'بجٹ {c}'],
  ["Gravity {x} × Earth's", 'کششِ ثقل زمین کی {x} گنا'],
  ["Air {x} × Earth's", 'ہوا زمین کی {x} گنا'],
  ['No autopilot: fly it yourself', 'آٹو پائلٹ نہیں: خود اڑائیں'],

  // ---- Feasibility (crates/class/src/feasible.rs) ----
  ['Reachable: this allowed build meets the goal with the autopilot ({dv} km/s of Δv).', 'ممکن ہے: یہ جائز ڈیزائن آٹو پائلٹ کے ساتھ ہدف حاصل کر لیتا ہے ({dv} km/s کا Δv)۔'],
  ['No allowed build tried reaches the goal: the closest got {p} % of the way. Loosen a rule or lower the goal.', 'آزمایا گیا کوئی جائز ڈیزائن ہدف تک نہیں پہنچا: سب سے قریب والا {p} % راستہ طے کر سکا۔ کوئی اصول نرم کریں یا ہدف کم کریں۔'],
  ['Every rocket needs a probe core, and this mission does not allow one.', 'ہر راکٹ کو پروب کور چاہیے، اور یہ مشن اس کی اجازت نہیں دیتا۔'],
  ['No allowed build can lift off: check the parts, propellants, mass limit and budget.', 'کوئی جائز ڈیزائن اٹھ نہیں سکتا: پرزے، ایندھن، کمیت کی حد اور بجٹ دیکھیں۔'],

  // ---- Errors from the app ----
  ['the school server cannot be reached ({e})', 'اسکول سرور تک رسائی نہیں ہو سکی ({e})'],
  ['{e}: showing the missions saved on this computer', '{e}: اس کمپیوٹر پر محفوظ مشن دکھائے جا رہے ہیں'],
  ['that address is not a sandbox school server', 'یہ پتہ سینڈ باکس اسکول سرور کا نہیں'],
  ["type the school server's address, such as 192.168.1.10", 'اسکول سرور کا پتہ لکھیں، جیسے 192.168.1.10'],
  ['join your class first', 'پہلے اپنی جماعت میں شامل ہوں'],
  ['pick a mission first', 'پہلے مشن چنیں'],
  ['that mission is not on this computer: refresh the list', 'یہ مشن اس کمپیوٹر پر نہیں: فہرست تازہ کریں'],
  ['there is no flight to resume', 'جاری کرنے کے لیے کوئی پرواز نہیں'],
  ['connect to the school server with the teacher key first', 'پہلے استاد کی کلید سے اسکول سرور سے جڑیں'],
  ['that file is too big to be a mission pack', 'یہ فائل مشن پیک ہونے کے لیے بہت بڑی ہے'],
  ["the pack's key is damaged", 'پیک کی کلید خراب ہے'],
  ["the pack's signature is damaged", 'پیک کے دستخط خراب ہیں'],
  [
    'this pack is from a school server this computer has not joined: join the class first, or ask your teacher',
    'یہ پیک ایسے اسکول سرور کا ہے جس میں یہ کمپیوٹر شامل نہیں: پہلے جماعت میں شامل ہوں، یا اپنے استاد سے پوچھیں',
  ],
  ['cannot open the file: {e}', 'فائل نہیں کھل سکی: {e}'],
  ['cannot read the file: {e}', 'فائل پڑھی نہیں جا سکی: {e}'],
  ['launch first', 'پہلے لانچ کریں'],
  ['Launch first.', 'پہلے لانچ کریں۔'],
  ['Fast warp needs the engines off.', 'تیز رفتار وقت کے لیے انجن بند ہونے چاہئیں۔'],
  ['Fast warp needs at least 100 km: below that the air changes the path.', 'تیز رفتار وقت کے لیے کم از کم 100 km بلندی چاہیے: اس سے نیچے ہوا راستہ بدل دیتی ہے۔'],
  ['The flight is over.', 'پرواز ختم ہو چکی ہے۔'],
  ['That is not a warp level.', 'یہ وقت کی رفتار کا کوئی درجہ نہیں۔'],
  ['plan a burn first', 'پہلے برن کا منصوبہ بنائیں'],
  ['there is no orbit to plan on yet', 'منصوبے کے لیے ابھی کوئی مدار نہیں'],
  ['there is no high point ahead', 'آگے کوئی بلند ترین نقطہ نہیں'],
  ['this is a replay: it can only be watched', 'یہ دوبارہ چلائی گئی پرواز ہے: اسے صرف دیکھا جا سکتا ہے'],
  ['this mission is flown by hand: the autopilot is off', 'یہ مشن ہاتھ سے اڑانا ہے: آٹو پائلٹ بند ہے'],
  ['there is no such template', 'ایسا کوئی نمونہ نہیں'],
  ['this craft has parts the builder cannot edit yet', 'اس جہاز میں ایسے پرزے ہیں جنہیں بنانے والا ابھی نہیں بدل سکتا'],
  ['the craft folder is not available', 'جہازوں کا فولڈر دستیاب نہیں'],
  ["the app's folder is not available", 'ایپ کا فولڈر دستیاب نہیں'],
  ['thumbnails are unavailable', 'چھوٹی تصویریں دستیاب نہیں'],
  ['this computer has no GPU for thumbnails', 'اس کمپیوٹر میں چھوٹی تصویروں کے لیے GPU نہیں'],
  ['the stack is empty', 'ڈھانچہ خالی ہے'],
  ['the bottom stage needs an engine', 'سب سے نچلے مرحلے کو انجن چاہیے'],
  ['this stack does not make a craft yet', 'یہ ڈھانچہ ابھی جہاز نہیں بناتا'],
  ['fins go on a tank, not in the stack', 'پَر ٹینک پر لگتے ہیں، ڈھانچے میں نہیں'],
  ['fins go on a tank', 'پَر ٹینک پر لگتے ہیں'],
  ["a tank's fill is between 0 and 1", 'ٹینک کا بھراؤ 0 اور 1 کے درمیان ہوتا ہے'],
  ['a tank takes at most {n} fins', 'ایک ٹینک پر زیادہ سے زیادہ {n} پَر لگتے ہیں'],
  ['there is no part {id}', 'کوئی پرزہ {id} نہیں'],
  ['there is no material {id}', 'کوئی مادہ {id} نہیں'],
  ['the mission allows starter-kit parts only', 'مشن میں صرف ابتدائی کِٹ کے پرزوں کی اجازت ہے'],
  ['the mission does not allow the {name}', 'مشن میں {name} کی اجازت نہیں'],
  ['the mission does not allow {name}', 'مشن میں {name} کی اجازت نہیں'],
];

/** Words that fill holes: part and body names, propellants in lower case. */
function word(lang: Lang, s: string): string | null {
  const keyed: Record<string, string> = {};
  for (const id of ['booster_kerolox', 'booster_methalox', 'upper_kerolox', 'upper_hydrolox', 'small_hypergolic', 'tank_short', 'tank_medium', 'tank_long', 'decoupler', 'fin', 'nose_cone', 'probe_core']) {
    keyed[translate('en', `kit.${id}` as never).toLowerCase()] = `kit.${id}`;
  }
  for (const id of ['lox_kerosene', 'lox_methane', 'lox_lh2', 'n2o4_udmh']) {
    keyed[translate('en', `prop.${id}` as never).toLowerCase()] = `prop.${id}`;
  }
  keyed['oxygen and nitrogen tetroxide and udmh'] = 'prop.n2o4_udmh';
  keyed['nitrogen tetroxide and udmh'] = 'prop.n2o4_udmh';
  const k = keyed[plain(s).toLowerCase()];
  if (k) return translate(lang, k as never);
  const body = bodyName(lang, s);
  return body;
}

/** "Engine (lox_kerosene)", "Tank (pair)", "Fin", ... as the flight names them. */
export function bodyName(lang: Lang, s: string): string | null {
  const m = s.match(/^(Engine|Tank) \(([a-z0-9_]+)\)$/);
  if (m) {
    const b = translate(lang, m[1] === 'Engine' ? 'body.engine' : 'body.tank');
    const p = translate(lang, `prop.${m[2]}` as never);
    return `${b} (${p.toLowerCase()})`;
  }
  const plain: Record<string, string> = {
    Decoupler: 'body.decoupler',
    Fin: 'body.fin',
    'Nose cone': 'body.nose_cone',
    'Probe core': 'body.probe_core',
    'a part': 'body.a_part',
  };
  return plain[s] ? translate(lang, plain[s] as never) : null;
}

const compiled = PATTERNS.map(([e, u]) => {
  const names: string[] = [];
  const src = e.replace(/[.*+?^$()|[\]\\]/g, '\\$&').replace(/\\?\{(\w+)\\?\}|\{(\w+)\}/g, (_a, a: string, b: string) => {
    names.push(a ?? b);
    return '(.+?)';
  });
  return { re: new RegExp(`^${src}$`, 's'), names, ur: u };
});

const missing = new Set<string>();

/** Translates one English sentence from the app, or null if no pattern fits. */
export function sentence(lang: Lang, s: string, depth = 0): string | null {
  if (depth > 4) return null;
  const w = word(lang, s);
  if (w !== null) return w;
  for (const c of compiled) {
    const m = s.match(c.re);
    if (!m) continue;
    if (lang === 'en') return s;
    let out = c.ur;
    c.names.forEach((n, i) => {
      const v = m[i + 1];
      const inner = NUMERIC.test(v) ? v : keep(lang, sentence(lang, v, depth + 1) ?? listOf(lang, v, depth) ?? v);
      out = out.replace(`{${n}}`, inner);
    });
    return isolate(lang, out);
  }
  return null;
}

/** "a, b, c" or "a; b" lists of words, each translated. */
function listOf(lang: Lang, v: string, depth: number): string | null {
  const sep = v.includes('; ') ? '; ' : v.includes(', ') ? ', ' : null;
  if (!sep) return null;
  const parts = v.split(sep).map((p) => sentence(lang, p, depth + 1));
  if (parts.some((p) => p === null)) return null;
  return parts.join(lang === 'ur' ? (sep === '; ' ? '؛ ' : '، ') : sep);
}

/** A message from the app in `lang`. Unknown messages keep their English. */
export function message(lang: Lang, s: string): string {
  if (lang === 'en' || !s) return s;
  const text = plain(s).replace(/^Error: /, '').replace(/’/g, "'");
  const out = sentence(lang, text);
  if (out !== null) return out;
  if (!missing.has(text)) {
    missing.add(text);
    console.warn(`no ${lang} pattern for "${text}"`);
  }
  return text + MISSING_MARK;
}
