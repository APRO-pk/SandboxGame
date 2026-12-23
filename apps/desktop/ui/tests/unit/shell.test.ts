// The app frame's pure parts: saved choices and the command search.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parse, LIMITS } from '../../src/shell/prefs-core.ts';
import { matches, type Command } from '../../src/shell/commands.ts';

const none = () => null;

test('saved choices survive broken or old data', () => {
  assert.equal(parse('not json', none).sideWidth, 300);
  assert.equal(parse('null', none).depth, 'explorer');
  const p = parse(JSON.stringify({ sideWidth: 9999, leftWidth: -5, depth: 'wrong', blur: 'yes', folded: [1], navCollapsed: true }), none);
  assert.equal(p.sideWidth, LIMITS.sideWidth[1]);
  assert.equal(p.leftWidth, LIMITS.leftWidth[0]);
  assert.equal(p.depth, 'explorer');
  assert.equal(p.blur, true, 'a value of the wrong kind is ignored');
  assert.deepEqual(p.folded, {});
  assert.equal(p.navCollapsed, true);
});

test('the older single keys are read once', () => {
  const old: Record<string, string> = { depth: 'standard', mode: 'sandbox', labMode: 'work' };
  const p = parse(null, (k) => old[k] ?? null);
  assert.equal(p.depth, 'standard');
  assert.equal(p.mode, 'sandbox');
  assert.equal(p.labMode, 'work');
});

test('the palette finds commands by any of their words', () => {
  const c: Command = { id: 'x', label: 'Save the rocket', group: 'File', run: () => {}, hint: 'Saves into Documents/Sandbox.' };
  assert.equal(matches(c, ''), 1);
  assert.equal(matches(c, 'save'), 3);
  assert.equal(matches(c, 'rocket save'), 2);
  assert.equal(matches(c, 'file documents'), 1);
  assert.equal(matches(c, 'launch'), 0);
});
