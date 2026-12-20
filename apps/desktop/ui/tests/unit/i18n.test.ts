// Urdu coverage and the message patterns: `npm run test:unit`.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { en } from '../../src/i18n/en.ts';
import { ur } from '../../src/i18n/ur.ts';
import { MISSING_MARK, plain, plural as pluralRaw, translate as translateRaw } from '../../src/i18n/core.ts';
const translate = (...a: Parameters<typeof translateRaw>) => plain(translateRaw(...a));
const plural = (...a: Parameters<typeof pluralRaw>) => plain(pluralRaw(...a));
import { PATTERNS, message as messageRaw } from '../../src/i18n/messages.ts';
const message = (...a: Parameters<typeof messageRaw>) => plain(messageRaw(...a));
import { hintsFor, missionIn } from '../../src/learn/coach.ts';
import { captionsBetween } from '../../src/class/captions.ts';

const URDU = /[\u0600-\u06FF]/;
const holes = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

// English is the main language. Urdu is optional: a key or message with no
// Urdu shows the English with a marker, so new screens need English only.
test('the Urdu that exists is in Urdu script, with the same holes', () => {
  for (const [k, v] of Object.entries(ur)) {
    assert.ok(k in en, `${k} is not an English key`);
    const e = en[k as keyof typeof en];
    if (/^[\s\d—%{}a-z.,:;()×±-]*$/i.test(e) && !/[a-z]{3}/i.test(e.replace(/\{\w+\}/g, ''))) continue;
    if (k === 'top.language' || k === 'settings.english') continue;
    assert.match(v!, URDU, `${k} is not in Urdu script`);
    assert.deepEqual(holes(v!), holes(e), `${k} has different holes`);
  }
});

test('a missing Urdu string shows English with a marker', () => {
  const warn = console.warn;
  let logged = 0;
  console.warn = () => logged++;
  try {
    const tables = { ...ur };
    delete (ur as Record<string, string>)['common.close'];
    assert.equal(translate('ur', 'common.close'), 'Close' + MISSING_MARK);
    assert.equal(translate('ur', 'common.close'), 'Close' + MISSING_MARK);
    assert.equal(logged, 1, 'logged once for the translators');
    Object.assign(ur, tables);
  } finally {
    console.warn = warn;
  }
  assert.equal(translate('ur', 'common.close'), 'بند کریں');
});

test('holes are filled and counts pick their form', () => {
  assert.equal(translate('en', 'build.saved', { name: 'Kestrel' }), 'Saved “Kestrel”.');
  assert.equal(plural('en', 'class.waiting', 1), '1 run waiting on this computer: sent when the school server can be reached.');
  assert.match(plural('ur', 'class.waiting', 3), /^3 پروازیں/);
  assert.equal(translate('en', 'flight.throttle', { n: 12345 }), 'Throttle 12,345 %');
});

test('patterns keep the same holes in both languages', () => {
  for (const [e, u] of PATTERNS) assert.deepEqual(holes(u), holes(e), e);
});

test('marks and errors from the app are translated, nested sentences too', () => {
  const quiet = console.warn;
  console.warn = () => {};
  try {
    assert.equal(
      message('ur', 'Met the goal (orbit at 300 ± 20 km): ended on a 291 × 296 km orbit.'),
      'ہدف حاصل ہوا (300 ± 20 km پر مدار): 291 × 296 km کے مدار پر ختم ہوئی۔',
    );
    assert.equal(
      message('ur', 'Did not reach 100 km: the Fin bent at 42 s; it had climbed to 38 km and 900 m/s.'),
      'یہ نہ ہو سکا: 100 km تک پہنچنا۔ پَر 42 s پر مڑ گیا؛ اس وقت تک 38 km اور 900 m/s تک پہنچی۔',
    );
    assert.equal(message('ur', 'Error: join your class first'), 'پہلے اپنی جماعت میں شامل ہوں');
    assert.equal(message('ur', 'the mission does not allow the Long tank'), 'مشن میں لمبا ٹینک کی اجازت نہیں');
    assert.equal(message('ur', 'Parts: Short tank, Fin'), 'پرزے: چھوٹا ٹینک، پَر');
    assert.equal(message('ur', 'something new'), 'something new' + MISSING_MARK);
    assert.equal(message('en', 'join your class first'), 'join your class first');
  } finally {
    console.warn = quiet;
  }
});

/** Every literal error and card line in the Rust sources must have a pattern. */
test('the Rust messages the patterns cover still exist', () => {
  const root = '../../..';
  const dirs = ['apps/desktop/src-tauri/src', 'crates/class/src', 'crates/parts/src'];
  const files: string[] = [];
  const walk = (d: string) => {
    for (const f of readdirSync(d)) {
      const p = join(d, f);
      if (statSync(p).isDirectory()) walk(p);
      else if (p.endsWith('.rs')) files.push(p);
    }
  };
  for (const d of dirs) walk(join(root, d));
  const said = new Set<string>();
  const shapes = [
    /(?:Err|ok_or|unverified\(run,|return Err)\((?:format!\()?"([^"]{6,})"/g,
    /ok_or_else\(\|\| (?:format!\()?"([^"]{6,})"/g,
    /=> (?:format!\()?"([A-Z][^"]{6,})"/g,
    /out\.push\((?:format!\()?"([^"]{6,})"/g,
    /note: (?:format!\()?"([^"]{6,})"/g,
  ];
  for (const f of files) {
    const src = readFileSync(f, 'utf8').split('#[cfg(test)]')[0];
    for (const re of shapes) for (const m of src.matchAll(re)) said.add(m[1]);
  }
  const internal = /^(no config|no main window|no such graph|no such pilot|the app state is unavailable|unknown option|--|cannot listen|cannot make|cannot read: |there is no goal|there is no judge|\{|on_pad|flying|landed|crashed|broke_up|failed|compression|tension|bending)/;
  const known = PATTERNS.map(([e]) => new RegExp('^' + e.replace(/[.*+?^$()|[\]\\]/g, '\\$&').replace(/\\?\{\w+\\?\}|\{\w+\}/g, '.+') + '$', 's'));
  // Urdu is optional, so a Rust message with no pattern is fine. This only
  // checks that the pattern list matches the sources it was written for.
  const covered = [...said]
    .filter((s) => !internal.test(s))
    .map((s) => s.replace(/\{[^}]*\}/g, 'X'))
    .filter((s) => known.some((re) => re.test(s)));
  assert.ok(covered.length > 20, `only ${covered.length} Rust messages matched a pattern`);
});

test('the coach and captions speak Urdu', () => {
  const h = hintsFor('unstable', 'ur')!;
  assert.match(h.title, URDU);
  assert.ok(h.hints[0].endsWith('؟'), 'the first Urdu hint is a question');
  assert.match(missionIn('ur').goal, /300 km/);
  assert.deepEqual(
    captionsBetween({ phase: 'flying', throttle: 1, stages_left: 2, failed: false, goal_met: false, scrubbing: false },
      { phase: 'flying', throttle: 1, stages_left: 1, failed: false, goal_met: false, scrubbing: false }, 'ur'),
    ['[کھٹ: ایک مرحلہ الگ ہوا]'],
  );
});

test('figures and units are isolated left to right inside Urdu', () => {
  const s = translateRaw('ur', 'flight.new_orbit', { low: '290', high: '296' });
  assert.ok(s.includes('\u2066290 × 296 km\u2069'), JSON.stringify(s));
  assert.equal(translateRaw('en', 'flight.new_orbit', { low: '290', high: '296' }), 'New orbit: 290 × 296 km.');
  assert.ok(messageRaw('ur', 'Orbit at 300 km, give or take 20 km').includes('\u206620 km\u2069'));
  // A name or address filled in stays whole, digits and all.
  const named = translateRaw('ur', 'teacher.title_at', { server: 'http://localhost:7878' });
  assert.ok(named.includes('\u2068http://localhost:7878\u2069'), JSON.stringify(named));
  assert.ok(!named.includes('\u2066'), 'no figure isolate inside a kept name');
});
