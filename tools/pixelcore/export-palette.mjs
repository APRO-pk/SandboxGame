#!/usr/bin/env node
// Exports the shared colour tokens in the form pixelcore plans use: colours as
// numbers (0xRRGGBB), ramps dark to light. Pixel art must use these ramps, so the
// bench, title screen and posters match the 3D materials and the glass HUD.
//
//   node tools/pixelcore/export-palette.mjs > palette.json
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const t = JSON.parse(readFileSync(resolve(here, '../../assets/tokens/colors.json'), 'utf8'));
const num = (h) => parseInt(h.slice(1), 16);

const out = {
  source: 'assets/tokens/colors.json',
  version: t.version,
  ramps: Object.fromEntries(Object.entries(t.ramps).map(([k, r]) => [k, r.map(num)])),
  accents: Object.fromEntries(Object.entries(t.accents).filter(([, v]) => v.startsWith('#')).map(([k, v]) => [k, num(v)])),
};
const count = Object.values(out.ramps).flat().length + Object.keys(out.accents).length;
if (count > 256) {
  console.error(`palette has ${count} colours; pixelcore allows 256 per page`);
  process.exit(1);
}
process.stdout.write(JSON.stringify(out, null, 2) + '\n');
