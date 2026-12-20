// The panels' words: `npm run test:unit`.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { en } from '../../src/i18n/en.ts';
import { bodyName, plural, translate } from '../../src/i18n/core.ts';
import { hintsFor, missionIn } from '../../src/learn/coach.ts';
import { captionsBetween } from '../../src/class/captions.ts';

test('holes are filled and counts pick their form', () => {
  assert.equal(translate('build.saved', { name: 'Kestrel' }), 'Saved “Kestrel”.');
  assert.equal(plural('class.waiting', 1), '1 run waiting on this computer: sent when the school server can be reached.');
  assert.match(plural('class.waiting', 3), /^3 runs/);
  assert.equal(translate('flight.throttle', { n: 12345 }), 'Throttle 12,345 %');
  assert.equal(translate('flight.new_orbit', { low: '290', high: '296' }), 'New orbit: 290 × 296 km.');
});

test('every count has both forms', () => {
  for (const k of Object.keys(en)) {
    if (k.endsWith('_one')) assert.ok(k.replace(/_one$/, '_other') in en, `${k} has no _other`);
    if (k.endsWith('_other')) assert.ok(k.replace(/_other$/, '_one') in en, `${k} has no _one`);
  }
});

test('no text is left empty or in another script', () => {
  for (const [k, v] of Object.entries(en)) {
    assert.ok(v.trim().length > 0, `${k} is empty`);
    assert.doesNotMatch(v, /[\u0600-\u06FF]/, `${k} is not in English`);
  }
});

test('flight body names read as words', () => {
  assert.equal(bodyName('Engine (lox_kerosene)'), `${en['body.engine']} (${en['prop.lox_kerosene'].toLowerCase()})`);
  assert.equal(bodyName('Fin'), en['body.fin']);
  assert.equal(bodyName('something else'), null);
});

test('the coach and captions have their words', () => {
  const h = hintsFor('unstable')!;
  assert.ok(h.title.length > 0);
  assert.ok(h.hints[0].endsWith('?'), 'the first hint is a question');
  assert.match(missionIn().goal, /300 km/);
  assert.deepEqual(
    captionsBetween(
      { phase: 'flying', throttle: 1, stages_left: 2, failed: false, goal_met: false, scrubbing: false },
      { phase: 'flying', throttle: 1, stages_left: 1, failed: false, goal_met: false, scrubbing: false },
    ),
    [en['caption.stage']],
  );
});
