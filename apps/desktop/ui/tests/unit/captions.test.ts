import { test } from 'node:test';
import assert from 'node:assert/strict';
import { captionsBetween, type Moment } from '../../src/class/captions.ts';

const base: Moment = { phase: 'flying', throttle: 1, stages_left: 2, failed: false, goal_met: false, scrubbing: false };

test('nothing changed, nothing heard', () => {
  assert.deepEqual(captionsBetween(base, base), []);
  assert.deepEqual(captionsBetween(null, base), []);
});

test('staging, cut-off, a break and orbit are each captioned once', () => {
  assert.deepEqual(captionsBetween(base, { ...base, stages_left: 1 }), ['[Clunk: a stage separates]']);
  assert.deepEqual(captionsBetween(base, { ...base, throttle: 0 }), ['[The engines go quiet]']);
  assert.deepEqual(captionsBetween({ ...base, throttle: 0 }, base), ['[Roar: the engines light]']);
  assert.deepEqual(captionsBetween(base, { ...base, failed: true }), ['[Crack: a part breaks]']);
  assert.deepEqual(captionsBetween(base, { ...base, phase: 'orbit', goal_met: true }), [
    '[Chime: in orbit]',
    '[Chime: mission goal reached]',
  ]);
});

test('scrubbing the recorder is silent', () => {
  assert.deepEqual(captionsBetween(base, { ...base, stages_left: 0, scrubbing: true }), []);
});
