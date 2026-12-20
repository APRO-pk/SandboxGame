// Unit tests for where a following panel goes: `npm run test:unit`.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { GAP, MARGIN, TOP, place } from '../../src/glass/place.ts';

const v = { width: 1280, height: 720 };

test('sits to the right of the point', () => {
  assert.equal(place([400, 300], 240, 120, v).x, 400 + GAP);
});

test('flips when there is no room', () => {
  assert.equal(place([1200, 300], 240, 120, v).x, 1200 - GAP - 240);
});

test('always stays on screen and below the toolbar row', () => {
  for (const x of [-500, 0, 640, 1279, 2000]) {
    for (const y of [-100, 0, 360, 719, 1000]) {
      const p = place([x, y], 240, 120, v);
      assert.ok(p.x >= MARGIN && p.x + 240 <= 1280 - MARGIN, `x at ${x},${y}`);
      assert.ok(p.y >= TOP && p.y + 120 <= 720 - MARGIN, `y at ${x},${y}`);
    }
  }
});
