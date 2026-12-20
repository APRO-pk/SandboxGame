// Unit tests for Discovery mode's coach: `npm run test:unit`.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { buildSituation, flightSituation, hintsFor, type BuildFacts, type FlightFacts } from '../../src/learn/coach.ts';
import { GLOSSARY } from '../../src/learn/glossary.ts';

const good: BuildFacts = { thrust_to_weight: 1.6, stability_calibers: 2, delta_v_m_s: 9900, stages: 2, error: null };
const flying: FlightFacts = {
  phase: 'flying', altitude_m: 50_000, vertical_speed_m_s: 800, apsides_km: null,
  failure: null, peak_m: 50_000, throttle: 1, stages_left: 1,
};

test('a good design has nothing to say', () => {
  assert.equal(buildSituation(good), 'none');
});

test('the most important design problem comes first', () => {
  assert.equal(buildSituation({ ...good, error: 'empty' }), 'stack_error');
  assert.equal(buildSituation({ ...good, thrust_to_weight: 0.9, stability_calibers: -0.2 }), 'wont_lift');
  assert.equal(buildSituation({ ...good, stability_calibers: -0.4, delta_v_m_s: 3000 }), 'unstable');
  assert.equal(buildSituation({ ...good, delta_v_m_s: 3000 }), 'short_of_dv');
});

test('flights are read for what went wrong', () => {
  assert.equal(flightSituation(flying), 'none');
  assert.equal(flightSituation({ ...flying, phase: 'orbit' }), 'in_orbit');
  assert.equal(flightSituation({ ...flying, phase: 'broke_up', failure: { kind: 'bending', part: 'Tank' } }), 'broke_up');
  assert.equal(flightSituation({ ...flying, phase: 'crashed', peak_m: 40_000 }), 'straight_up');
  assert.equal(
    flightSituation({ ...flying, vertical_speed_m_s: -300, throttle: 0, stages_left: 0, peak_m: 250_000, apsides_km: [-900, 260] }),
    'not_sideways',
  );
});

test('every problem has three hints, nudge to answer', () => {
  for (const s of ['stack_error', 'wont_lift', 'unstable', 'short_of_dv', 'broke_up', 'straight_up', 'not_sideways'] as const) {
    const h = hintsFor(s);
    assert.ok(h, s);
    assert.equal(h.hints.length, 3);
    assert.ok(h.hints[0].endsWith('?'), `${s}: the first hint is a question`);
  }
  assert.equal(hintsFor('in_orbit'), null);
});

test('every glossary word is listed once, with a meaning', () => {
  for (const t of GLOSSARY) assert.ok(t.meaning.length > 0, t.en);
  assert.equal(new Set(GLOSSARY.map((t) => t.en)).size, GLOSSARY.length);
});

test('a steered rocket with a small margin is fine', () => {
  assert.equal(buildSituation({ ...good, stability_calibers: 0.2 }), 'none');
});
