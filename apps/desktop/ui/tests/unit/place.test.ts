// Unit tests for where a following panel goes: `npm run test:unit`.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { GAP, MARGIN, TOP, place } from '../../src/glass/place.ts';

const v = { width: 1280, height: 720, rtl: false };

test('sits after the point in the reading direction', () => {
  assert.equal(place([400, 300], 240, 120, v).x, 400 + GAP);
  assert.equal(place([800, 300], 240, 120, { ...v, rtl: true }).x, 800 - GAP - 240);
});

test('flips when there is no room', () => {
  assert.equal(place([1200, 300], 240, 120, v).x, 1200 - GAP - 240);
  assert.equal(place([60, 300], 240, 120, { ...v, rtl: true }).x, 60 + GAP);
});

test('always stays on screen and below the toolbar row', () => {
  for (const x of [-500, 0, 640, 1279, 2000]) {
    for (const y of [-100, 0, 360, 719, 1000]) {
      for (const rtl of [false, true]) {
        const p = place([x, y], 240, 120, { ...v, rtl });
        assert.ok(p.x >= MARGIN && p.x + 240 <= 1280 - MARGIN, `x at ${x},${y}`);
        assert.ok(p.y >= TOP && p.y + 120 <= 720 - MARGIN, `y at ${x},${y}`);
      }
    }
  }
});
